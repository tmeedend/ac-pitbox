//! Pipeline d'import (L1) : extraction d'archive, descente récursive,
//! résolution d'identité (§4.2/§4.3), rangement dans la bibliothèque,
//! écriture overlay + historique. Le fichier du mod n'est jamais modifié.

use std::path::{Path, PathBuf};
use std::time::Instant;

use chrono::Local;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::archive;
use crate::config::AppConfig;
use crate::extras::OwnerKind;
use crate::import_bench::{Bucket, ITEM_OVERHEAD_SECS};
use crate::import_progress::{ImportCtx, ItemPlan, PHASE_EXTRACT, PHASE_FILING, PHASE_SCAN};
use crate::modscan::{self, ModKind};
use crate::rules::Rules;

mod bulk;
mod filing;
mod guide;
mod leftovers;
pub use bulk::{execute_bulk, plan_bulk, BulkEntry, BulkExecItem};
use filing::process_found;
use guide::Scan;
use leftovers::{consumed_paths, mod_dirs_of, owners_of, rescue_nested_archives, sweep_leftovers};

#[derive(Debug, Clone, Serialize)]
pub struct FuzzyConflict {
    pub existing_id: String,
    pub existing_name: Option<String>,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ImportedMod {
    pub id_interne: String,
    pub kind: String,
    pub display_name: Option<String>,
    /// "IMPORT" | "UPDATE_REPLACE" | "DUPLICATE" | "EXTENSION" | "AMBIGUOUS" (§4.4)
    /// | "PARKED" | "HOST_MISSING" | "HOST_UNKNOWN" (§4.3bis)
    /// | "REHYDRATED" (ESPACE§7.3): the files of a version in the showcase are back
    /// | "LAYER_REHYDRATED" (ESPACE§7.5): those of a layer
    /// | "LAYER_REPLACE" (§4.3): the user said it is an update of that layer.
    /// | "LAYER_DUPLICATE" (§4.3): that layer is already there, file for file.
    /// | "LAYER_TWIN" (§4.3): nothing written, it looks like a layer already
    /// there (`twin`) and only the user knows whether it is the same.
    /// - EXTENSION : rangé comme couche à part, la base n'est jamais touchée.
    /// - AMBIGUOUS : rien écrit, on attend le choix de l'utilisateur.
    /// - PARKED : fragment rangé en couche d'un hôte absent, en attente de lui.
    /// - HOST_MISSING / HOST_UNKNOWN : rien écrit, on attend le choix.
    pub outcome: String,
    pub version_label: Option<String>,
    /// Renseigné si un mod existant ressemble fortement à celui-ci (§4.2).
    pub conflict: Option<FuzzyConflict>,
    /// Décompte de comparaison (§4.4), pour la modale et le rapport. Renseigné
    /// pour EXTENSION et AMBIGUOUS.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overwritten_count: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub existing_total: Option<usize>,
    /// Fichiers annexes redirigés vers le dossier ressources du mod (§4.5.2),
    /// selon le réglage global. 0 si rien n'a été filé (doublon, ambigu bloqué).
    pub resources_extracted: usize,
    /// REHYDRATED only: files the showcase manifest expected and the archive
    /// did not bring back (ESPACE§7.4), for the report to say so.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub missing_files: usize,
    /// Dossier entrant dépourvu de géométrie (§4.3bis) : une couche déguisée en
    /// mod, jamais jouable seule. Ce que l'app en a fait se lit dans `outcome`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fragment: bool,
    /// Nom du dossier entrant, quand il diffère de `id_interne` — c'est le cas
    /// d'un fragment rattaché : `id_interne` désigne alors l'hôte. Sans lui, le
    /// rapport ne dit pas *ce qui* a été rangé, seulement où.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_name: Option<String>,
    /// Hôte visé par un fragment, quand il a pu être nommé (§4.3bis).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub host_id: Option<String>,
    /// UPDATE_REPLACE of a car whose sound mod was on (§8.3): the mod came off
    /// the version left, and the new one plays its own sound. The report says
    /// so and offers to lay it again.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_off: Option<crate::submods::SoundOff>,
    /// What an [`ImportDecision`] about this one is keyed by: `id_interne`
    /// names the host once a layer is attached, not what came in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decision_key: Option<String>,
    /// LAYER_TWIN: the layer it may be an update of, to ask about (§4.3).
    /// EXTENSION: the one it was laid beside, nobody being there to ask.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub twin: Option<crate::layers::LikelyTwin>,
    /// EXTENSION, PARKED: the new layer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layer_id: Option<String>,
    /// That layer is an option of its archive (PITBOX§6.2): filed, left off,
    /// and the report offers to turn it on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
}

/// Décision explicite de l'utilisateur pour un mod resté ambigu (§4.4),
/// renvoyée par le front pour reprendre l'import.
#[derive(Debug, Clone, Deserialize)]
pub struct ImportDecision {
    pub id: String,
    /// "update" | "extension" | "park" | "standalone" | "layer_add" |
    /// "layer_replace:<layer id>"
    pub decision: String,
}

/// Classement d'un import ciblant un contenu existant (§4.4).
#[derive(Debug, Clone, Copy, PartialEq)]
enum ImportClass {
    /// Vraie mise à jour : remplace la version active.
    Update,
    /// Couche/extension : surtout des chemins nouveaux → rangée à part.
    Extension,
    /// Indécidable automatiquement → demander à l'utilisateur.
    Ambiguous,
    /// An update that may be a rebuild: asked when someone can answer, an
    /// update otherwise — a bulk import keeps doing what it always did.
    Rebuild,
}

/// Classe une comparaison de contenu (§4.4). `coverage` = part de la base qui
/// serait écrasée. Peu d'écrasements + surtout du neuf = extension ; recouvrement
/// large = mise à jour ; entre les deux = ambigu (on demande).
///
/// A wide overwrite that also brings more new files than the mod had may be a
/// rebuild: asked, because the user may want to keep the original under it as
/// a layer. Real case: a 2020 Interlagos rewriting the 15 files of the 2015
/// one and adding 54 — silently replaced. The file count cannot tell a rebuild
/// from an update that adds many skins, hence `Rebuild` and not `Ambiguous`:
/// in a bulk import, where nobody is asked, it stays an update.
fn classify_diff(d: &crate::identity::DiffStats) -> ImportClass {
    if d.existing_total == 0 {
        return ImportClass::Update; // rien à comparer : comportement historique
    }
    if d.overwritten == 0 {
        return ImportClass::Extension; // addition pure (ex. nouveau layout)
    }
    let coverage = d.overwritten as f64 / d.existing_total as f64;
    if coverage >= 0.6 && d.added > d.existing_total {
        ImportClass::Rebuild
    } else if coverage >= 0.6 {
        ImportClass::Update
    } else if coverage <= 0.15 && d.added >= d.overwritten {
        ImportClass::Extension
    } else {
        ImportClass::Ambiguous
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ArchiveResult {
    pub archive: String,
    pub mods: Vec<ImportedMod>,
    pub error: Option<String>,
    /// Sous-éléments rattachés (skins/sons) routés vers la bibliothèque (§8.3).
    #[serde(default)]
    pub subs: Vec<crate::submods::SubImported>,
    /// Apps Python importées (§8.4).
    #[serde(default)]
    pub apps: Vec<crate::apps::AppImported>,
    /// Mods « autres » importés — type non reconnu, jamais perdus (§7.3).
    #[serde(default)]
    pub others: Vec<crate::others::OtherImported>,
    /// Nombre de **fichiers** rattachés à un mod de l'archive et stockés comme
    /// ses ajouts au jeu (§4.5.3) — configs CSP, shaders, pilote… Des fichiers
    /// et non des entrées : un reste est le plus souvent un dossier entier, et
    /// compter les dossiers donnait un chiffre sans rapport avec ce que
    /// l'utilisateur voit dans l'archive comme sur la fiche du mod.
    #[serde(default)]
    pub extras: usize,
    /// Dossiers que l'auteur propose et dont le sort revient à l'utilisateur
    /// (§4.6ter) : rangés en attente, jamais posés. La liste elle-même se lit
    /// en base (`pending::list`) — le compte est ici pour que le résumé de fin
    /// de lot puisse annoncer qu'il y a une question à trancher.
    #[serde(default)]
    pub pending: usize,
    /// Proposed folders given the answer the user gave them at a previous
    /// import (§4.6ter) instead of being asked again. Not counted in `pending`.
    #[serde(default)]
    pub reapplied: Vec<crate::pending::Reapplied>,
    /// Couches posées sur une app (§8.4). À part des ajouts au jeu : ce
    /// n'est pas la même chose, et les compter avec eux faisait annoncer au
    /// rapport « N fichiers ajoutés au jeu » pour des fichiers qui vont en
    /// réalité **dans** une app.
    #[serde(default)]
    pub app_layers: Vec<AppLayerImported>,
}

/// Une couche rangée sur une app pendant cet import (§8.4).
#[derive(Debug, Clone, Serialize)]
pub struct AppLayerImported {
    /// App visée — présente en bibliothèque ou non.
    pub app_id: String,
    /// Nom de la couche : le mod qui la livre, sinon l'archive.
    pub name: String,
    pub files: usize,
    /// L'app n'est pas (encore) en bibliothèque : la couche attend (§4.3bis).
    pub host_known: bool,
    /// La couche remplace le **script principal** de l'app (`<id>.py` /
    /// `<id>.lua`). Autorisé, mais signalé : ça change ce que l'app *est*.
    /// Rien à sauvegarder pour autant, contrairement à un fichier du jeu de
    /// base — la base reste intacte dessous et retirer la couche la restitue.
    pub replaces_main_script: bool,
}

/// Marge appliquée à la taille d'un lot pour le contrôle d'espace disque
/// (§4.2bis) : une archive rend plus d'octets qu'elle n'en pèse, et le contenu
/// extrait vit en temporaire **et** en bibliothèque le temps du rangement.
const DISK_HEADROOM: f64 = 1.5;

/// Part du rangement d'un item consommée par le scan, avant le premier mod.
const SCAN_SHARE: f64 = 0.05;

/// Part réservée à ce qui suit les mods (skins/sons, apps, balayage des restes,
/// §7.3) : la barre de l'item n'atteint sa fin qu'une fois l'item consommé,
/// jamais au dernier mod rangé — il reste du travail après lui.
const TAIL_SHARE: f64 = 0.10;

/// Fin du rangement des mods, début de la queue.
const TAIL_START: f64 = 1.0 - TAIL_SHARE;

/// Découpage de la queue (§4.2bis). Les skins/sons en prennent la moitié : un
/// pack de deux cents livrées y passe bien plus de temps que les apps, et
/// c'était l'endroit où la barre semblait bloquée.
const TAIL_SUBS_END: f64 = 0.95;
const TAIL_APPS_END: f64 = 0.96;

/// Avancement du rangement d'un item après `done` mods sur `total`.
fn filing_ratio(done: usize, total: usize) -> f64 {
    if total == 0 {
        return TAIL_START;
    }
    SCAN_SHARE + (TAIL_START - SCAN_SHARE) * (done as f64 / total as f64)
}

/// Rapporteur d'avancement pour le mod `i` sur `n` d'un item : projette sa
/// progression interne (§4.2bis) sur la seule part de la barre qui lui revient.
/// Sans lui, la barre saute d'un mod à l'autre et reste immobile pendant la
/// copie d'un mod de plusieurs Go — le cas type d'un import de dossier unique.
fn mod_progress(ctx: &ImportCtx, index: usize, i: usize, n: usize) -> impl Fn(f64) + '_ {
    let from = filing_ratio(i, n);
    let to = filing_ratio(i + 1, n);
    move |r: f64| ctx.file_ratio(index, from + (to - from) * r.clamp(0.0, 1.0))
}

/// Avancement dans une bande de la queue, `done` sur `total`.
fn tail_ratio(from: f64, to: f64, done: usize, total: usize) -> f64 {
    if total == 0 {
        return to;
    }
    from + (to - from) * (done as f64 / total as f64).min(1.0)
}

/// Nom affichable d'une source d'import (archive ou dossier).
fn source_label(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

/// Taille d'une source, pour la pondération du lot et le contrôle d'espace.
/// 0 si illisible : mieux vaut une estimation absente qu'un import refusé.
fn source_size(path: &Path) -> u64 {
    match std::fs::metadata(path) {
        Ok(m) if m.is_file() => m.len(),
        Ok(m) if m.is_dir() => walkdir::WalkDir::new(path)
            .into_iter()
            .flatten()
            .filter_map(|e| e.metadata().ok())
            .filter(|m| m.is_file())
            .map(|m| m.len())
            .sum(),
        _ => 0,
    }
}

/// Pèse le lot avant de commencer. La phase `sizing` est émise au fil du
/// parcours : sans elle, désigner un dossier de quarante mods laisse l'app
/// muette le temps de la mesure, ce qui ressemble exactement à un blocage.
fn size_batch(ctx: &ImportCtx, paths: &[String]) -> Vec<u64> {
    paths
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let path = Path::new(p);
            ctx.sizing(i + 1, paths.len(), source_label(path));
            source_size(path)
        })
        .collect()
}

/// Refuse un lot qui ne peut pas tenir sur le volume de la bibliothèque
/// (§4.2bis). Un import mort à mi-parcours, disque plein, coûte bien plus cher
/// à nettoyer qu'à prévenir. Ne bloque jamais sur une information manquante
/// (bibliothèque non configurée, volume non interrogeable).
fn check_disk_space(cfg: &AppConfig, sizes: &[u64], headroom: f64) -> Result<(), String> {
    let Some(library) = &cfg.library_path else {
        return Ok(());
    };
    let Some(free) = crate::libpath::free_space(library) else {
        return Ok(());
    };
    let needed = (sizes.iter().sum::<u64>() as f64 * headroom) as u64;
    if needed > free {
        log::warn!(
            "import refused: needs ~{needed} bytes, only {free} free on {}",
            library.display()
        );
        return Err(crate::errors::NOT_ENOUGH_DISK_SPACE.to_string());
    }
    Ok(())
}

/// Une archive extraite, prête à être rangée. Produite hors verrou base.
struct Extracted {
    index: usize,
    label: String,
    /// Dossier temporaire d'extraction, supprimé après rangement.
    workdir: PathBuf,
    /// Taille de l'archive d'origine, pour alimenter le benchmark.
    size: u64,
    /// Copie de l'archive source (§10/§11), faite hors verrou elle aussi.
    kept: Option<String>,
    /// Where Windows says the archive was downloaded from (ESPACE§8).
    origin: Option<archive::Origin>,
}

/// Ce que le producteur remet au rangeur : une archive prête, ou l'échec de
/// son extraction — jamais rien, sinon l'index du lot se décalerait.
enum Staged {
    Ready(Box<Extracted>),
    Failed { label: String, error: String },
}

/// Every import refuses to start without 7-Zip (§4.2): it is a prerequisite,
/// not an option. A folder import only calls it for the archives nested in the
/// folder, and used to drop those without a word when it was missing — a
/// partial import that looked complete.
fn require_sevenzip(cfg: &AppConfig) -> Result<(), String> {
    match cfg.sevenzip_exe {
        Some(_) => Ok(()),
        None => Err(crate::errors::SEVENZIP_NOT_CONFIGURED.into()),
    }
}

/// Importe une liste d'archives. Chaque archive est traitée indépendamment ;
/// une erreur sur l'une n'interrompt pas les autres.
pub fn import_archives(
    ctx: &ImportCtx,
    db: &crate::overlay::Db,
    cfg: &AppConfig,
    rules: &Rules,
    paths: &[String],
    decisions: &[ImportDecision],
) -> Result<Vec<ArchiveResult>, String> {
    require_sevenzip(cfg)?;
    let sizes = size_batch(ctx, paths);
    check_disk_space(cfg, &sizes, DISK_HEADROOM)?;
    ctx.plan(
        paths
            .iter()
            .zip(&sizes)
            .map(|(p, &size)| ItemPlan {
                label: source_label(Path::new(p)),
                extract_w: ctx.estimate(Bucket::ArchiveExtract, size),
                file_w: ITEM_OVERHEAD_SECS + ctx.estimate(Bucket::ArchiveFile, size),
            })
            .collect(),
    );
    Ok(run_import(ctx, db, cfg, rules, paths, &sizes, decisions))
}

/// Extraction et rangement en pipeline (§4.2bis) : l'archive N+1 se décompresse
/// pendant que la N se range. Les deux étapes saturent des ressources
/// différentes (7-Zip est limité par le CPU, le rangement par le disque), donc
/// les mener de front raccourcit nettement un gros lot.
///
/// Le canal est un rendez-vous (capacité 0) et pas un tampon : il borne
/// l'avance à **une** archive, donc à deux dossiers temporaires vivants au
/// plus. Avec un tampon, un lot de quarante archives pourrait en extraire
/// autant d'avance qu'il en tient — et remplir le disque avant d'en avoir
/// rangé trois.
fn run_import(
    ctx: &ImportCtx,
    db: &crate::overlay::Db,
    cfg: &AppConfig,
    rules: &Rules,
    paths: &[String],
    sizes: &[u64],
    decisions: &[ImportDecision],
) -> Vec<ArchiveResult> {
    let (tx, rx) = std::sync::mpsc::sync_channel::<Staged>(0);
    std::thread::scope(|scope| {
        scope.spawn(move || {
            for (i, p) in paths.iter().enumerate() {
                if ctx.cancelled() {
                    break;
                }
                let staged = extract_stage(ctx, cfg, i, Path::new(p), sizes[i]);
                if let Err(returned) = tx.send(staged) {
                    // Rangeur parti (annulation) : le temporaire qu'on vient
                    // d'extraire n'ira nulle part, il faut le retirer nous-mêmes.
                    if let Staged::Ready(ex) = returned.0 {
                        let _ = std::fs::remove_dir_all(&ex.workdir);
                    }
                    break;
                }
            }
        });

        let mut results = Vec::with_capacity(paths.len());
        for (i, p) in paths.iter().enumerate() {
            if ctx.cancelled() {
                break;
            }
            // Affiché AVANT l'attente : quand l'extraction n'a pas encore été
            // prise d'avance (première archive du lot, ou pipeline en retard),
            // c'est elle qu'on attend — et c'est sa progression que le
            // producteur alimente pendant ce temps.
            ctx.set_current(i, PHASE_EXTRACT, source_label(Path::new(p)));
            let Ok(staged) = rx.recv() else { break };
            match staged {
                Staged::Failed { label, error } => {
                    results.push(failed_result(&label, error));
                }
                Staged::Ready(ex) => {
                    ctx.phase(PHASE_SCAN, ex.label.clone());
                    let started = Instant::now();
                    // Verrou pris seulement pour le rangement : l'extraction et
                    // la copie de l'archive source, qui ne touchent pas la base,
                    // se sont faites en dehors. Avant, tout écran lisant
                    // l'overlay attendait aussi la décompression — plusieurs
                    // minutes sur un gros circuit.
                    let result = match db.0.lock() {
                        Ok(conn) => file_extracted(ctx, &conn, cfg, rules, &ex, decisions),
                        Err(e) => failed_result(&ex.label, e.to_string()),
                    };
                    ctx.record(Bucket::ArchiveFile, ex.size, started.elapsed().as_secs_f64());
                    let _ = std::fs::remove_dir_all(&ex.workdir);
                    results.push(result);
                }
            }
            ctx.finish_item(i);
        }
        // Libère le producteur s'il attend encore un rendez-vous : sans ça, une
        // annulation laisserait le fil d'extraction bloqué sur `send` et la
        // portée ne se refermerait jamais.
        drop(rx);
        results
    })
}

/// Phase hors verrou : décompression de l'archive et copie de la source.
fn extract_stage(ctx: &ImportCtx, cfg: &AppConfig, index: usize, archive_path: &Path, size: u64) -> Staged {
    let label = source_label(archive_path);
    let (Some(sevenzip), Some(_)) = (&cfg.sevenzip_exe, &cfg.library_path) else {
        return Staged::Failed {
            label,
            error: crate::errors::SEVENZIP_NOT_CONFIGURED.to_string(),
        };
    };
    let workdir = match make_temp_dir() {
        Ok(d) => d,
        Err(e) => {
            log::warn!("import {label}: temp dir: {e}");
            return Staged::Failed {
                label,
                error: crate::errors::TEMP_DIR_UNAVAILABLE.to_string(),
            };
        }
    };

    let started = Instant::now();
    let extracted = archive::extract_with_progress(
        sevenzip,
        archive_path,
        &workdir,
        &|pct| ctx.extract_ratio(index, pct as f64 / 100.0),
        &|| ctx.cancelled(),
    );
    if let Err(e) = extracted {
        let _ = std::fs::remove_dir_all(&workdir);
        return Staged::Failed { label, error: e };
    }
    ctx.record(Bucket::ArchiveExtract, size, started.elapsed().as_secs_f64());
    ctx.extract_ratio(index, 1.0);

    Staged::Ready(Box::new(Extracted {
        index,
        // Conservation de l'archive source (§10/§11) : une seule copie partagée
        // entre tous les mods trouvés dedans, faite ici parce qu'elle peut
        // peser plusieurs Go et n'a rien à faire sous le verrou base.
        kept: keep_source(cfg, archive_path, &label),
        origin: archive::read_origin(archive_path),
        label,
        workdir,
        size,
    }))
}

/// Résultat d'archive en échec — verrou base empoisonné, extraction ratée,
/// espace manquant. `error` est soit une clé i18n, soit un diagnostic brut
/// (7-Zip, E/S), les deux traversant `errorText()` sans dommage.
fn failed_result(label: &str, error: String) -> ArchiveResult {
    ArchiveResult {
        archive: label.to_string(),
        mods: Vec::new(),
        error: Some(error),
        subs: Vec::new(),
        apps: Vec::new(),
        others: Vec::new(),
        extras: 0,
        pending: 0,
        reapplied: Vec::new(),
        app_layers: Vec::new(),
    }
}

/// Décision utilisateur mémorisée pour cet id, s'il y en a une (§4.4).
fn decision_for<'a>(decisions: &'a [ImportDecision], id: &str) -> Option<&'a str> {
    decisions.iter().find(|d| d.id == id).map(|d| d.decision.as_str())
}

/// Vrai si cet import est une **reprise** après arbitrage (§4.4). `decisions`
/// est toujours vide au premier passage : sa présence signifie que
/// l'utilisateur vient de trancher un cas ambigu.
fn is_resume(decisions: &[ImportDecision]) -> bool {
    !decisions.is_empty()
}

/// The skins and sounds the user chose to keep although their host is missing
/// (§4.3bis). Their key holds a `/`, which a mod's id never does.
fn parked_subs(decisions: &[ImportDecision]) -> Vec<String> {
    decisions
        .iter()
        .filter(|d| d.id.contains('/') && d.decision == "park")
        .map(|d| d.id.clone())
        .collect()
}

/// Mods à ranger dans cette passe. Au premier import, tous. Sur reprise, **le
/// seul mod tranché** : rejouer les trente-neuf autres d'un pack les faisait
/// revenir en « doublon » — donc sans dégât, mais au prix du lot entier, et la
/// barre annonçait un travail qui n'en était pas un.
fn targets_of<'a>(scan: &'a Scan, decisions: &[ImportDecision], archive_name: &str) -> Vec<&'a modscan::FoundMod> {
    if is_resume(decisions) {
        scan.found
            .iter()
            .filter(|fm| decision_for(decisions, &scan.key(fm, archive_name)).is_some())
            .collect()
    } else {
        scan.found.iter().collect()
    }
}

/// Copie l'archive/dossier source dans un espace dédié de la bibliothèque
/// (§10/§11), pour permettre plus tard « Réinstaller depuis l'archive source ».
/// Uniquement si le réglage `keep_source_archive` est actif — sinon jamais
/// reposé à chaque import. Best-effort : une copie échouée (disque plein…)
/// ne doit jamais interrompre l'import (`None` en ce cas).
fn keep_source(cfg: &AppConfig, source: &Path, label: &str) -> Option<String> {
    if !cfg.prefs.keep_source_archive {
        return None;
    }
    let library = cfg.library_path.as_ref()?;
    let dest_dir = library.join("_source_archives").join(Uuid::new_v4().to_string());
    if source.is_dir() {
        let dest = dest_dir.join(label);
        archive::copy_dir(source, &dest).ok()?;
        Some(crate::libpath::to_relative(Some(library), &dest))
    } else {
        std::fs::create_dir_all(&dest_dir).ok()?;
        let dest = dest_dir.join(label);
        std::fs::copy(source, &dest).ok()?;
        Some(crate::libpath::to_relative(Some(library), &dest))
    }
}

/// Retire la copie de source qu'aucune version ne réclame (§10/§11).
///
/// `keep_source` copie **avant** de savoir si la copie servira : c'est
/// obligatoire, puisqu'un import de dossier en mode déplacement consomme sa
/// source pendant le rangement. Mais tous les classements ne stockent pas une
/// version — un doublon sort avant d'écrire quoi que ce soit (§4.4), une couche
/// passe par `layers::store_layer`, une archive au contenu non reconnu devient
/// un « autre mod » (§7.3). Dans ces cas-là, la copie restait dans
/// `_source_archives/` sans que rien ne la référence ni ne la nettoie : sur une
/// archive de 2 Go réimportée par erreur, 2 Go perdus à chaque fois.
///
/// L'overlay fait autorité plutôt que l'issue affichée : une issue ajoutée plus
/// tard n'a pas à être reportée ici pour que le nettoyage reste juste.
pub(crate) fn drop_unused_kept_source(conn: &Connection, cfg: &AppConfig, kept: Option<&str>) {
    let Some(kept) = kept else { return };
    match crate::overlay::kept_archive_in_use(conn, kept) {
        Ok(true) => return,
        Ok(false) => {}
        Err(e) => {
            // Base illisible : ne rien supprimer. Une copie orpheline coûte du
            // disque, une copie retirée à tort casse « Réinstaller depuis
            // l'archive source ».
            log::warn!("kept_archive_in_use {kept}: {e}");
            return;
        }
    }
    let Some(path) = crate::libpath::resolve(cfg.library_path.as_deref(), kept) else {
        return;
    };
    // Le dossier à retirer est celui à l'uuid, pas le fichier dedans : c'est lui
    // que `keep_source` a créé. Garde-fou sur le nom du parent — on ne supprime
    // récursivement que ce qu'on a soi-même posé sous `_source_archives/`.
    let Some(uuid_dir) = path.parent() else { return };
    let under_source_archives = uuid_dir
        .parent()
        .and_then(|p| p.file_name())
        .is_some_and(|n| n == "_source_archives");
    if !under_source_archives {
        log::warn!("kept source outside _source_archives, left alone: {}", path.display());
        return;
    }
    if let Err(e) = std::fs::remove_dir_all(uuid_dir) {
        log::warn!("drop_unused_kept_source {}: {e}", uuid_dir.display());
    }
}

/// Id interne dérivé du dossier d'un mod trouvé (nom du dossier `content/<type>s/<id>`).
/// **Nom brut**, sans le repli de [`incoming_name`] : sert à reconnaître un id
/// écrit dans le **chemin** d'un reste (`owners_of`), où c'est bien ce nom-là
/// qui apparaît, et lui seul.
fn fm_id(fm: &modscan::FoundMod) -> String {
    fm.dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Préfixe des dossiers de travail d'extraction ([`make_temp_dir`]).
///
/// Nommé plutôt qu'écrit deux fois, parce que ce nom **ressort** : 7-Zip extrait
/// à plat dedans, donc une archive dont le contenu est à la racine fait de ce
/// dossier de travail le dossier du mod — et son nom devient son identité.
/// Cas réel : une couche rangée sous « pitbox-import-4df3c112-8c51-… » dans
/// « Couches & extensions ». C'est la forme habituelle d'un fragment (§4.3bis),
/// un vrai mod devant porter son dossier d'id puisque AC le lit dans
/// `content/<type>s/<id>`.
const STAGING_PREFIX: &str = "pitbox-import-";

/// Nom porteur d'identité d'un dossier de mod entrant : celui du dossier, sauf
/// quand ce dossier est celui de l'extraction — alors celui de l'archive, privé
/// de son extension.
///
/// Un uuid de dossier temporaire ne désigne rien et **change à chaque
/// extraction** : s'en servir comme clé cassait aussi la reprise après
/// arbitrage (§4.4), qui retrouve son mod par ce nom dans une seconde
/// extraction, donc sous un autre uuid.
fn incoming_name(dir: &Path, archive_name: &str) -> String {
    let raw = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if !raw.starts_with(STAGING_PREFIX) {
        return raw;
    }
    let archive = Path::new(archive_name);
    let stem = match archive.extension().and_then(|e| e.to_str()) {
        Some(ext) if NESTED_ARCHIVE_EXTS.iter().any(|k| ext.eq_ignore_ascii_case(k)) => archive
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| archive_name.to_string()),
        _ => archive_name.to_string(),
    };
    let cleaned = sanitize(&stem);
    if cleaned.is_empty() {
        raw
    } else {
        cleaned
    }
}

/// Extensions d'archives reconnues pour une extraction imbriquée (§7.3).
/// Partagé avec `others::other_id`, qui ne doit retirer *que* ces extensions-là
/// en dérivant l'id d'un mod « autre ».
pub(crate) const NESTED_ARCHIVE_EXTS: &[&str] = &["zip", "7z", "rar"];

fn is_archive_file(p: &Path) -> bool {
    p.is_file()
        && p.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| NESTED_ARCHIVE_EXTS.iter().any(|a| a.eq_ignore_ascii_case(e)))
}

/// Le propriétaire est-il posé dans le jeu ? Chaque type a son mécanisme —
/// hardlinks/junction dans `content/` pour un mod, junction dans `apps/` pour
/// une app — mais la question posée avant de déployer des ajouts au jeu est la
/// même : ne rien mettre dans AC au nom de quelque chose qui n'y est pas.
pub(crate) fn is_owner_active(conn: &Connection, cfg: &AppConfig, owner: OwnerKind, id: &str) -> bool {
    match owner {
        OwnerKind::Car => crate::activation::is_mod_active(cfg, ModKind::Car, id),
        OwnerKind::Track => crate::activation::is_mod_active(cfg, ModKind::Track, id),
        OwnerKind::App => crate::apps::is_app_active(cfg, id),
        // Un pack n'est pas déployable : ses ajouts suivent ses membres
        // (§4.4). `sync_pack` fait les deux sens, pose comme retrait.
        OwnerKind::Pack => {
            crate::extras::sync_pack(conn, cfg, id);
            false
        }
    }
}

/// Active par défaut les mods fraîchement importés/mis à jour (§4.2) : on veut
/// pouvoir conduire tout de suite. Best-effort (l'échec — ex. vrai dossier Kunos
/// homonyme, dossier AC non configuré — n'interrompt pas l'import).
fn auto_activate(conn: &Connection, cfg: &AppConfig, mods: &[ImportedMod]) {
    for m in mods {
        if m.outcome == "IMPORT" || m.outcome == "UPDATE_REPLACE" {
            if let Err(e) = crate::activation::activate(conn, cfg, &m.id_interne, None) {
                log::warn!("auto_activate {}: {e}", m.id_interne);
            }
        }
    }
}

/// Active par défaut les apps fraîchement importées (§4.2, §8.4) — même
/// logique que les mods voiture/circuit et les mods « autres » : best-effort,
/// une app déjà active ou dont l'AC install n'est pas configurée ne bloque pas
/// le reste de l'import.
fn auto_activate_apps(conn: &Connection, cfg: &AppConfig, apps: &[crate::apps::AppImported]) {
    for a in apps {
        if let Err(e) = crate::apps::activate_app(conn, cfg, &a.name) {
            log::warn!("auto_activate_apps {}: {e}", a.name);
        }
    }
}

/// The track ids a patch without `ui/` may be named after: the library's,
/// stock included (`modscan::scan_with`, §4.3bis).
fn known_track_ids(conn: &Connection) -> Vec<String> {
    match crate::overlay::list_mods(conn) {
        Ok(mods) => mods
            .into_iter()
            .filter(|m| ModKind::from_column(&m.kind) == ModKind::Track)
            .map(|m| m.id_interne)
            .collect(),
        Err(e) => {
            log::warn!("known_track_ids: {e}");
            Vec::new()
        }
    }
}

/// Range une archive déjà extraite (§4.2). Seule cette moitié du pipeline tient
/// le verrou base — voir `run_import`.
fn file_extracted(
    ctx: &ImportCtx,
    conn: &Connection,
    cfg: &AppConfig,
    rules: &Rules,
    ex: &Extracted,
    decisions: &[ImportDecision],
) -> ArchiveResult {
    let archive_name = ex.label.clone();
    let workdir = ex.workdir.as_path();

    let mut result = ArchiveResult {
        archive: archive_name.clone(),
        mods: Vec::new(),
        error: None,
        subs: Vec::new(),
        apps: Vec::new(),
        others: Vec::new(),
        extras: 0,
        pending: 0,
        reapplied: Vec::new(),
        app_layers: Vec::new(),
    };

    let Some(library) = &cfg.library_path else {
        result.error = Some(crate::errors::LIBRARY_NOT_CONFIGURED.into());
        return result;
    };
    // Extraction des fichiers annexes (§4.5.2) : réglage global, jamais reposé
    // à chaque import.
    let res_mode = crate::resources::ExtractionMode::parse(&cfg.prefs.resource_extraction_mode);

    // Mods, attached sub-elements (skins, sounds) and apps, which may be an
    // archive on their own.
    let scan = match Scan::of(workdir, &known_track_ids(conn)) {
        Ok(scan) => scan,
        Err(e) => {
            drop_unused_kept_source(conn, cfg, ex.kept.as_deref());
            result.error = Some(e);
            return result;
        }
    };
    if scan.is_empty() {
        // Rien à la racine ne veut pas dire rien du tout : le contenu peut être
        // enfermé dans une archive imbriquée (§7.3).
        let rescued = rescue_nested_archives(
            ctx,
            ex.index,
            conn,
            cfg,
            rules,
            library,
            &archive_name,
            workdir,
            false,
            res_mode,
            &mut result,
        );
        // Type non reconnu : jamais perdu, rangé comme « autre mod » (§7.3).
        if !rescued {
            if let Some(other) = crate::others::import_other(conn, library, &archive_name, workdir, false, res_mode) {
                if let Err(e) = crate::others::activate_other(conn, cfg, &other.id) {
                    log::warn!("auto_activate_other {}: {e}", other.id);
                }
                result.others.push(other);
            } else {
                result.error = Some(crate::errors::NOTHING_TO_IMPORT_IN_ARCHIVE.into());
            }
        }
        drop_unused_kept_source(conn, cfg, ex.kept.as_deref());
        return result;
    }
    let targets = targets_of(&scan, decisions, &archive_name);
    ctx.sub(0, targets.len(), archive_name.clone());
    ctx.file_ratio(ex.index, SCAN_SHARE);

    let kept_archive = ex.kept.clone();

    // Pack (§4.4) : une archive multi-voitures regroupe ses mods sous sa source.
    // Compté sur `found`, jamais sur `targets` : une reprise ne doit pas
    // changer l'identité du pack sous prétexte qu'elle ne rejoue qu'un mod.
    let pack = (scan.mods().len() > 1).then_some(archive_name.as_str());
    for (i, fm) in targets.iter().enumerate() {
        let label = fm
            .dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        ctx.phase(PHASE_FILING, label);
        let item = scan.key(fm, &archive_name);
        ctx.sub(i + 1, targets.len(), item.clone());
        // Archive : le contenu vient d'un dossier temp → toujours déplacé.
        let decision = decision_for(decisions, &item);
        match process_found(
            conn,
            cfg,
            rules,
            library,
            &archive_name,
            fm,
            false,
            pack,
            decision,
            true,
            ArchiveSource {
                kept: kept_archive.as_deref(),
                origin: ex.origin.as_ref(),
                declared: scan.declared(&fm.dir),
            },
            &mod_progress(ctx, ex.index, i, targets.len()),
        ) {
            Ok(imported) => result.mods.push(imported),
            Err(e) => {
                // On consigne l'erreur sur l'archive mais on continue les autres mods.
                result.error.get_or_insert_with(String::new).push_str(&format!("{e}; "));
            }
        }
        ctx.file_ratio(ex.index, filing_ratio(i + 1, targets.len()));
    }

    // Activation par défaut des mods importés (§4.2).
    auto_activate(conn, cfg, &result.mods);

    // A resumed import stops at the answered item: apps and leftovers were filed
    // the first time round, playing them again would only pay twice.
    if !is_resume(decisions) || !parked_subs(decisions).is_empty() {
        file_tail(
            ctx,
            ex.index,
            conn,
            cfg,
            rules,
            library,
            &archive_name,
            workdir,
            &scan,
            pack,
            false,
            res_mode,
            // Import unitaire des deux côtés : c'est aussi ce que `process_found`
            // reçoit juste au-dessus. L'import de masse passe ailleurs.
            true,
            decisions,
            &mut result,
        );
    }

    drop_unused_kept_source(conn, cfg, kept_archive.as_deref());
    result
}

/// Import depuis des **dossiers déjà décompressés** (§4.2). Même pipeline que
/// les archives, sans décompression — donc sans rien à mettre en pipeline non
/// plus, c'est une simple boucle. `copy=true` préserve la source (copie),
/// sinon déplacement adaptatif (rename même disque, copie+suppression sinon).
pub fn import_folders(
    ctx: &ImportCtx,
    db: &crate::overlay::Db,
    cfg: &AppConfig,
    rules: &Rules,
    paths: &[String],
    copy: bool,
    decisions: &[ImportDecision],
) -> Result<Vec<ArchiveResult>, String> {
    require_sevenzip(cfg)?;
    let sizes = size_batch(ctx, paths);
    let bucket = if copy { Bucket::FolderCopy } else { Bucket::FolderMove };
    // Un déplacement ne consomme pas d'espace supplémentaire (même volume :
    // simple `rename`) — seule une copie doit tenir à côté de sa source.
    check_disk_space(cfg, &sizes, if copy { 1.0 } else { 0.0 })?;
    ctx.plan(
        paths
            .iter()
            .zip(&sizes)
            .map(|(p, &size)| ItemPlan {
                label: source_label(Path::new(p)),
                extract_w: 0.0,
                file_w: ITEM_OVERHEAD_SECS + ctx.estimate(bucket, size),
            })
            .collect(),
    );

    let mut results = Vec::with_capacity(paths.len());
    for (i, p) in paths.iter().enumerate() {
        if ctx.cancelled() {
            break;
        }
        let source = Path::new(p);
        // Mannequin livré nu (§7.3) : mis en boîte avant tout le reste, pour
        // que la suite ne voie qu'un dossier ordinaire.
        let staged = match stage_loose_model(source) {
            Ok(staged) => staged,
            Err(e) => {
                results.push(failed_result(&source_label(source), e));
                ctx.finish_item(i);
                continue;
            }
        };
        let dir = staged.as_deref().unwrap_or(source);
        let label = source_label(dir);
        ctx.set_current(i, PHASE_SCAN, label.clone());
        // Conservation du dossier source (§10/§11) : hors verrou, comme pour
        // les archives — c'est une copie complète, parfois de plusieurs Go.
        let kept = keep_source(cfg, dir, &label);
        let started = Instant::now();
        let result = match db.0.lock() {
            Ok(conn) => import_one_folder(ctx, &conn, cfg, rules, i, dir, copy, decisions, kept.as_deref()),
            Err(e) => failed_result(&label, e.to_string()),
        };
        if let Some(staged) = staged {
            // La boîte a fait son office ; le `.kn5` d'origine, lui, n'a jamais
            // été touché (voir `stage_loose_model`).
            if let Some(parent) = staged.parent() {
                let _ = std::fs::remove_dir_all(parent);
            }
        }
        ctx.record(bucket, sizes[i], started.elapsed().as_secs_f64());
        results.push(result);
        ctx.finish_item(i);
    }
    Ok(results)
}

/// Met un `.kn5` livré nu dans une boîte que le reste de l'import sait ouvrir.
///
/// **Pourquoi** : beaucoup de mods de pilote se téléchargent comme un fichier
/// unique, sans archive ni dossier autour — l'utilisateur en a huit sur dix.
/// Jusqu'ici un tel fichier déposé sur l'app ne déclenchait *rien*, pas même un
/// message : `split_dropped_paths` ne connaissait que les dossiers et les trois
/// extensions d'archive.
///
/// **Ce que ça ne fait pas** : deviner. Un `.kn5` qui n'est pas un mannequin
/// ([`crate::driver::is_driver_model`]) est **refusé**, et non rangé « quelque
/// part » — une carrosserie de voiture arrachée à son dossier n'a pas de
/// destination qui ait un sens, et l'inventer poserait un fichier inerte dans
/// le jeu. Le coût du parsing (une quinzaine de millisecondes) n'est payé que
/// sur un fichier isolé, jamais pendant un import ordinaire.
///
/// `Ok(None)` pour tout ce qui n'est pas un fichier `.kn5` : le chemin passe
/// alors tel quel, un dossier reste un dossier.
///
/// **Le fichier de l'utilisateur n'est jamais déplacé** — il est copié dans la
/// boîte, même en mode « déplacer ». C'est la seule différence assumée avec
/// l'import d'un dossier : consommer un fichier isolé posé sur l'app, dont
/// l'utilisateur n'a souvent pas d'autre exemplaire, ne vaut pas l'espace
/// disque économisé.
fn stage_loose_model(source: &Path) -> Result<Option<PathBuf>, String> {
    if !source.is_file() || !source.extension().is_some_and(|e| e.eq_ignore_ascii_case("kn5")) {
        return Ok(None);
    }
    if !crate::driver::is_driver_model(source) {
        return Err(crate::errors::NOT_A_DRIVER_MODEL.into());
    }
    let stem = source
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .ok_or(crate::errors::NOT_A_DIRECTORY)?;
    let name = source.file_name().ok_or(crate::errors::NOT_A_DIRECTORY)?;
    let temp = make_temp_dir().map_err(|e| e.to_string())?;
    // `<temp>/<nom du fichier>/content/driver/<fichier>.kn5` : le dossier
    // intermédiaire porte le nom du mod (c'est lui que `source_label` lira),
    // et le chemin sous lui est déjà celui que l'activation rejouera depuis la
    // racine d'AC (§4.5.3).
    let boxed = temp.join(&stem);
    let dest = boxed.join("content").join("driver");
    std::fs::create_dir_all(&dest).map_err(|e| e.to_string())?;
    std::fs::copy(source, dest.join(name)).map_err(|e| e.to_string())?;
    log::info!("import: {stem} mis en boîte comme mannequin de pilote");
    Ok(Some(boxed))
}

#[allow(clippy::too_many_arguments)]
fn import_one_folder(
    ctx: &ImportCtx,
    conn: &Connection,
    cfg: &AppConfig,
    rules: &Rules,
    index: usize,
    dir: &Path,
    copy: bool,
    decisions: &[ImportDecision],
    kept_archive: Option<&str>,
) -> ArchiveResult {
    let name = source_label(dir);
    let mut result = ArchiveResult {
        archive: name.clone(),
        mods: Vec::new(),
        error: None,
        subs: Vec::new(),
        apps: Vec::new(),
        others: Vec::new(),
        extras: 0,
        pending: 0,
        reapplied: Vec::new(),
        app_layers: Vec::new(),
    };

    let Some(library) = &cfg.library_path else {
        result.error = Some(crate::errors::LIBRARY_NOT_CONFIGURED.into());
        return result;
    };
    if !dir.is_dir() {
        result.error = Some(crate::errors::NOT_A_DIRECTORY.into());
        return result;
    }
    let res_mode = crate::resources::ExtractionMode::parse(&cfg.prefs.resource_extraction_mode);

    // Mods, attached sub-elements (skins, sounds) and apps, which may be an
    // archive on their own.
    let scan = match Scan::of(dir, &known_track_ids(conn)) {
        Ok(scan) => scan,
        Err(e) => {
            drop_unused_kept_source(conn, cfg, kept_archive);
            result.error = Some(e);
            return result;
        }
    };
    if scan.is_empty() {
        // Même sauvetage que pour une archive : le contenu peut être enfermé
        // dans un zip posé dans le dossier (§7.3).
        let rescued = rescue_nested_archives(
            ctx,
            index,
            conn,
            cfg,
            rules,
            library,
            &name,
            dir,
            copy,
            res_mode,
            &mut result,
        );
        // Type non reconnu : jamais perdu, rangé comme « autre mod » (§7.3).
        if !rescued {
            if let Some(other) = crate::others::import_other(conn, library, &name, dir, copy, res_mode) {
                if let Err(e) = crate::others::activate_other(conn, cfg, &other.id) {
                    log::warn!("auto_activate_other {}: {e}", other.id);
                }
                result.others.push(other);
            } else {
                result.error = Some(crate::errors::NOTHING_TO_IMPORT_IN_FOLDER.into());
            }
        }
        drop_unused_kept_source(conn, cfg, kept_archive);
        return result;
    }
    let targets = targets_of(&scan, decisions, &name);
    ctx.sub(0, targets.len(), name.clone());
    ctx.file_ratio(index, SCAN_SHARE);

    // Pack (§4.4) : un dossier multi-voitures regroupe ses mods sous sa source.
    let pack = (scan.mods().len() > 1).then_some(name.as_str());
    for (i, fm) in targets.iter().enumerate() {
        ctx.phase(
            PHASE_FILING,
            fm.dir
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
        );
        let item = scan.key(fm, &name);
        ctx.sub(i + 1, targets.len(), item.clone());
        let decision = decision_for(decisions, &item);
        match process_found(
            conn,
            cfg,
            rules,
            library,
            &name,
            fm,
            copy,
            pack,
            decision,
            true,
            ArchiveSource {
                kept: kept_archive,
                origin: None,
                declared: scan.declared(&fm.dir),
            },
            &mod_progress(ctx, index, i, targets.len()),
        ) {
            Ok(imported) => result.mods.push(imported),
            Err(e) => {
                result.error.get_or_insert_with(String::new).push_str(&format!("{e}; "));
            }
        }
        ctx.file_ratio(index, filing_ratio(i + 1, targets.len()));
    }

    // Activation par défaut des mods importés (§4.2).
    auto_activate(conn, cfg, &result.mods);

    // Resumed: see `file_extracted`, same reason.
    if !is_resume(decisions) || !parked_subs(decisions).is_empty() {
        file_tail(
            ctx,
            index,
            conn,
            cfg,
            rules,
            library,
            &name,
            dir,
            &scan,
            pack,
            copy,
            res_mode,
            true,
            decisions,
            &mut result,
        );
    }

    drop_unused_kept_source(conn, cfg, kept_archive);
    result
}

/// Range ce qui suit les mods d'un item : sous-éléments rattachés (§8.3),
/// apps Python (§8.4) et balayage des restes (§7.3).
///
/// Extrait en commun des deux chemins d'import (archive et dossier) au moment
/// d'y ajouter la progression : les trois étapes occupent la queue de la barre,
/// et deux copies du découpage en bandes auraient divergé à la première
/// retouche.
#[allow(clippy::too_many_arguments)]
fn file_tail(
    ctx: &ImportCtx,
    index: usize,
    conn: &Connection,
    cfg: &AppConfig,
    rules: &Rules,
    library: &Path,
    name: &str,
    root: &Path,
    scan: &Scan,
    pack: Option<&str>,
    copy: bool,
    res_mode: crate::resources::ExtractionMode,
    // Arbitrage des sous-éléments dont la voiture manque (§4.3bis) : on ne
    // demande qu'en import unitaire, et `decisions` porte ce qui est déjà
    // tranché — même mécanique de reprise que pour les mods.
    block_ambiguous: bool,
    decisions: &[ImportDecision],
    result: &mut ArchiveResult,
) {
    // Une variante de livrées n'est pas un pack de skins (§4.6ter). Cas réel,
    // la Ferrari F2002 : `2K Skins/skins/<skin>` porte exactement les noms des
    // livrées de la voiture livrée à côté — l'auteur propose de les remplacer,
    // pas d'en ajouter. Importée comme pack, elle se rattachait à une voiture
    // nommée « 2K Skins » qui n'existe pas, ne se projetait jamais, et dormait
    // en bibliothèque pour toujours. Non consommée, elle redevient un dossier
    // que le balayage ramasse et met en attente.
    let mods = scan.mods();
    let apps = scan.apps.as_slice();
    let owners = owners_of(&mods, apps);
    let (subs, offered): (Vec<_>, Vec<_>) = scan
        .subs
        .iter()
        .cloned()
        .partition(|s| crate::pending::offered_liveries_target(conn, cfg, s, &owners).is_none());
    if !offered.is_empty() {
        log::info!("{} livery variant(s) left to the user to decide", offered.len());
    }
    let subs = subs.as_slice();

    if !subs.is_empty() {
        // Host missing (§4.3bis): asked, except in a bulk import.
        let approved = parked_subs(decisions);
        let gate = crate::submods::SubGate {
            ask: block_ambiguous,
            approved: &approved,
        };
        result.subs = crate::submods::import_subs_reported(
            conn,
            cfg,
            library,
            name,
            subs,
            copy,
            res_mode,
            &gate,
            &|done, total, sub_name: &str| {
                ctx.sub(done, total, sub_name.to_string());
                ctx.file_ratio(index, tail_ratio(TAIL_START, TAIL_SUBS_END, done, total));
            },
        );
    }
    // Resumed for the skin or sound just filed: the rest already was.
    if is_resume(decisions) {
        return;
    }
    scan.file_attached(conn, cfg, library, name, copy, res_mode, result);
    ctx.file_ratio(index, TAIL_SUBS_END);

    if !apps.is_empty() {
        // An app the library holds in a newer or unknown edition is parked
        // and asked, never replaced unasked (§8.4).
        let filed = crate::apps::import_apps(conn, cfg, library, name, root, apps, copy, res_mode);
        result.pending += filed.parked.len();
        result.apps = filed.imported;
        auto_activate_apps(conn, cfg, &result.apps);
    }
    ctx.file_ratio(index, TAIL_APPS_END);

    // Ce qui reste à côté des mods reconnus (§7.3) : jamais perdu, y compris le
    // contenu de zips imbriqués (ex. mods CMRT-style qui livrent une app ET un
    // zip séparé visant `content/gui/...`).
    let mut consumed = consumed_paths(&mods, subs, apps);
    consumed.extend(scan.consumed());
    let filer = leftovers::Filer {
        ctx,
        conn,
        cfg,
        rules,
        library,
        archive_name: name,
        copy,
        res_mode,
    };
    sweep_leftovers(
        &filer,
        Some(index),
        0,
        root,
        &consumed,
        &owners,
        &mod_dirs_of(&mods),
        pack,
        result,
    );
}

/// Résout un conflit flou (§4.2) selon le choix utilisateur.
/// `keep_both` : conserve les deux mods séparément.
/// `replace`   : supprime l'ancien mod (fichiers + overlay) au profit du nouveau.
/// `layer`     : the new one was meant to go into the old one (§4.3bis).
pub fn resolve_conflict(
    conn: &Connection,
    cfg: &AppConfig,
    new_id: &str,
    old_id: &str,
    action: &str,
) -> Result<(), String> {
    let now = Local::now().to_rfc3339();
    match action {
        "keep_both" => {
            crate::overlay::add_history(
                conn,
                new_id,
                &now,
                "UPDATE_KEPT_BOTH",
                &serde_json::json!({ "key": "keptBoth", "old": old_id }).to_string(),
            )
            .map_err(|e| e.to_string())?;
        }
        "replace" => {
            if let Some(old) = crate::overlay::get_mod(conn, old_id).map_err(|e| e.to_string())? {
                if old.is_stock {
                    return Err(format!("{old_id} is base content: it is never replaced (§4.4)"));
                }
                let kind = ModKind::from_column(&old.kind);
                // Supprime les fichiers bibliothèque de l'ancien mod.
                if let Some(lib) = &cfg.library_path {
                    let dir = lib.join(kind.content_folder()).join(old_id);
                    let _ = std::fs::remove_dir_all(&dir);
                }
                // Retire un déploiement orphelin dans content/ (garde-fou : symlink
                // hérité ou déploiement hardlinks marqué, jamais un vrai dossier).
                if let Some(ac) = &cfg.ac_install_path {
                    let cpath = ac.join("content").join(kind.content_folder()).join(old_id);
                    if let Ok(meta) = std::fs::symlink_metadata(&cpath) {
                        if meta.file_type().is_symlink() {
                            let _ = std::fs::remove_dir(&cpath);
                        } else if crate::deploy::is_deployed(&cpath) {
                            let _ = crate::deploy::remove_deployment(&cpath);
                        }
                    }
                }
                crate::overlay::delete_mod(conn, old_id).map_err(|e| e.to_string())?;
            }
            crate::overlay::add_history(
                conn,
                new_id,
                &now,
                "UPDATE_REPLACE",
                &serde_json::json!({ "key": "replaced", "old": old_id }).to_string(),
            )
            .map_err(|e| e.to_string())?;
        }
        "layer" => {
            crate::layers::mod_into_layer(conn, cfg, new_id, old_id)?;
        }
        _ => return Err(format!("action inconnue : {action}")),
    }
    Ok(())
}

/// Where the content being filed comes from, as the version it creates
/// records it. Shared by every mod of one archive or folder.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct ArchiveSource<'a> {
    /// Archive/dossier source déjà conservé pour cet import (§10/§11). `None`
    /// si le réglage est désactivé ou la copie a échoué.
    pub kept: Option<&'a str>,
    /// Where the archive was downloaded from (ESPACE§8): read on the archive
    /// file itself, so `None` for a folder or an archive inside another.
    pub origin: Option<&'a archive::Origin>,
    /// The line of the archive's `pitbox.json` on this folder (PITBOX§6.2).
    pub declared: Option<&'a crate::share::Item>,
}

/// Nom de couche lisible : id du dossier entrant s'il diffère de l'archive,
/// sinon nom de l'archive (assaini). Évite d'écraser une couche existante.
fn layer_name(fm: &modscan::FoundMod, archive_name: &str) -> String {
    let dir = incoming_name(&fm.dir, archive_name);
    let base = if dir.is_empty() { archive_name.to_string() } else { dir };
    sanitize(&base)
}

/// Nom de dossier de version lisible hors de l'app : label assaini, sinon date.
fn version_folder_name(version: Option<&str>, now_rfc3339: &str) -> String {
    match version.map(sanitize).filter(|s| !s.is_empty()) {
        Some(v) => format!("v{v}"),
        None => {
            // "2026-06-26T22:40:13+02:00" -> "2026-06-26_2240"
            let compact: String = now_rfc3339
                .chars()
                .take(16)
                .map(|c| if c == 'T' { '_' } else { c })
                .filter(|c| *c != ':')
                .collect();
            format!("import-{compact}")
        }
    }
}

fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| if r#"\/:*?"<>|"#.contains(c) { '_' } else { c })
        .collect::<String>()
        .trim()
        .to_string()
}

/// Garantit un chemin libre : ajoute un suffixe court si déjà pris.
pub(crate) fn unique_dir(base: &Path) -> PathBuf {
    if !base.exists() {
        return base.to_path_buf();
    }
    let suffix = &Uuid::new_v4().to_string()[..8];
    let mut p = base.as_os_str().to_owned();
    p.push("-");
    p.push(suffix);
    PathBuf::from(p)
}

pub(crate) fn make_temp_dir() -> std::io::Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!("pitbox-import-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[cfg(test)]
mod test_library;

#[cfg(test)]
mod duplicate_tests;

#[cfg(test)]
mod guide_tests;

#[cfg(test)]
mod sound_version_tests;

#[cfg(test)]
mod skin_version_tests;

#[cfg(test)]
mod leftover_tests;

#[cfg(test)]
mod tests;
