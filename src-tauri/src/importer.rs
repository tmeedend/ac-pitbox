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
mod leftovers;
pub use bulk::{execute_bulk, plan_bulk, BulkEntry, BulkExecItem};
use filing::process_found;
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
    /// | "LAYER_REPLACE" (§4.4): the archive replaced the layer it had laid.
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
}

/// Décision explicite de l'utilisateur pour un mod resté ambigu (§4.4),
/// renvoyée par le front pour reprendre l'import.
#[derive(Debug, Clone, Deserialize)]
pub struct ImportDecision {
    pub id: String,
    /// "update" | "extension"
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

/// Mods à ranger dans cette passe. Au premier import, tous. Sur reprise, **le
/// seul mod tranché** : rejouer les trente-neuf autres d'un pack les faisait
/// revenir en « doublon » — donc sans dégât, mais au prix du lot entier, et la
/// barre annonçait un travail qui n'en était pas un.
fn targets_of<'a>(
    found: &'a [modscan::FoundMod],
    decisions: &[ImportDecision],
    archive_name: &str,
) -> Vec<&'a modscan::FoundMod> {
    if is_resume(decisions) {
        found
            .iter()
            .filter(|fm| decision_for(decisions, &incoming_name(&fm.dir, archive_name)).is_some())
            .collect()
    } else {
        found.iter().collect()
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

/// `modscan::scan`, patches without `ui/` named after a known track included.
fn scan_mods(conn: &Connection, root: &Path) -> Vec<modscan::FoundMod> {
    modscan::scan_with(root, &known_track_ids(conn))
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

    let found = scan_mods(conn, workdir);
    // Sous-éléments rattachés (skins/sons) et apps — peuvent constituer une archive seuls.
    let subs = modscan::scan_subs(workdir);
    let apps = modscan::scan_apps(workdir);
    if found.is_empty() && subs.is_empty() && apps.is_empty() {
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
    let targets = targets_of(&found, decisions, &archive_name);
    ctx.sub(0, targets.len(), archive_name.clone());
    ctx.file_ratio(ex.index, SCAN_SHARE);

    let kept_archive = ex.kept.clone();

    // Pack (§4.4) : une archive multi-voitures regroupe ses mods sous sa source.
    // Compté sur `found`, jamais sur `targets` : une reprise ne doit pas
    // changer l'identité du pack sous prétexte qu'elle ne rejoue qu'un mod.
    let pack = (found.len() > 1).then_some(archive_name.as_str());
    for (i, fm) in targets.iter().enumerate() {
        let label = fm
            .dir
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        ctx.phase(PHASE_FILING, label);
        let item = incoming_name(&fm.dir, &archive_name);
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

    // Une reprise s'arrête au mod tranché : skins, apps et restes ont déjà été
    // rangés au premier passage, les rejouer ne ferait que payer deux fois.
    if !is_resume(decisions) {
        file_tail(
            ctx,
            ex.index,
            conn,
            cfg,
            rules,
            library,
            &archive_name,
            workdir,
            &found,
            &subs,
            &apps,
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

    let found = scan_mods(conn, dir);
    let subs = modscan::scan_subs(dir);
    let apps = modscan::scan_apps(dir);
    if found.is_empty() && subs.is_empty() && apps.is_empty() {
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
    let targets = targets_of(&found, decisions, &name);
    ctx.sub(0, targets.len(), name.clone());
    ctx.file_ratio(index, SCAN_SHARE);

    // Pack (§4.4) : un dossier multi-voitures regroupe ses mods sous sa source.
    let pack = (found.len() > 1).then_some(name.as_str());
    for (i, fm) in targets.iter().enumerate() {
        ctx.phase(
            PHASE_FILING,
            fm.dir
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default(),
        );
        let item = incoming_name(&fm.dir, &name);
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

    // Reprise : voir `file_extracted`, même raison.
    if !is_resume(decisions) {
        file_tail(
            ctx,
            index,
            conn,
            cfg,
            rules,
            library,
            &name,
            dir,
            &found,
            &subs,
            &apps,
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
    found: &[modscan::FoundMod],
    subs: &[modscan::FoundSub],
    apps: &[modscan::FoundApp],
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
    let owners = owners_of(found, apps);
    let (subs, offered): (Vec<_>, Vec<_>) = subs
        .iter()
        .cloned()
        .partition(|s| crate::pending::offered_liveries_target(conn, cfg, s, &owners).is_none());
    if !offered.is_empty() {
        log::info!("{} livery variant(s) left to the user to decide", offered.len());
    }
    let subs = subs.as_slice();

    if !subs.is_empty() {
        // Sous-éléments dont la voiture manque (§4.3bis) : on demande, sauf en
        // import de masse. Les clés déjà tranchées portent un `/`, qu'un id de
        // mod ne contient jamais — les deux cohabitent dans `decisions`.
        let approved: Vec<String> = decisions
            .iter()
            .filter(|d| d.id.contains('/') && d.decision == "park")
            .map(|d| d.id.clone())
            .collect();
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
    let consumed = consumed_paths(found, subs, apps);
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
        &mod_dirs_of(found),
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
mod sound_version_tests;

#[cfg(test)]
mod skin_version_tests;

#[cfg(test)]
mod leftover_tests;

#[cfg(test)]
mod tests {
    use super::leftovers::leftover_rel;
    use super::*;

    /// Sonde : ce que `leftover_rel` répond sur un vrai mod de pilote.
    ///
    /// ```text
    /// PITBOX_DRIVER_KN5="C:\...\jp_police_man.kn5" cargo test --lib importer -- --ignored --nocapture probe_leftover
    /// ```
    #[test]
    #[ignore = "needs a real driver mod on disk; probe, not a check"]
    fn probe_leftover_on_a_real_driver() {
        let Ok(file) = std::env::var("PITBOX_DRIVER_KN5") else {
            eprintln!("PITBOX_DRIVER_KN5 unset, skipping");
            return;
        };
        let src = PathBuf::from(&file);
        let name = src.file_name().unwrap();
        let raw = Path::new(name);
        eprintln!("fichier      : {}", src.display());
        eprintln!("raw          : {}", raw.display());
        eprintln!("extension    : {:?}", src.extension());
        eprintln!("leads_into_game : {}", crate::acpath::leads_into_game(raw));
        eprintln!("is_driver_model : {}", crate::driver::is_driver_model(&src));
        eprintln!("leftover_rel    : {:?}", leftover_rel(raw, &src));
    }

    /// Règle : un `.kn5` déposé seul qui n'est pas un mannequin est **refusé**,
    /// pas rangé au hasard — et un dossier passe sans être touché.
    ///
    /// Le cas positif se mesure sur de vrais mods (voir
    /// `driver::bodies::tests::what_the_detector_says_about_real_mods`) : un mannequin
    /// synthétique n'existe pas, `is_driver_model` lit un vrai KN5.
    #[test]
    fn a_loose_model_is_boxed_only_when_it_is_a_driver() {
        let base = crate::testutil::temp_dir("import-loose-model");
        let junk = base.join("body.kn5");
        std::fs::write(&junk, b"not a kn5").expect("écriture");
        assert_eq!(
            stage_loose_model(&junk),
            Err(crate::errors::NOT_A_DRIVER_MODEL.to_string()),
            "un .kn5 qui n'est pas un mannequin n'a pas de destination"
        );

        let folder = base.join("un_dossier");
        std::fs::create_dir_all(&folder).expect("dossier");
        assert_eq!(
            stage_loose_model(&folder),
            Ok(None),
            "un dossier n'est pas mis en boîte, il est déjà une boîte"
        );

        let text = base.join("notice.txt");
        std::fs::write(&text, b"hi").expect("écriture");
        assert_eq!(stage_loose_model(&text), Ok(None), "et un fichier quelconque passe");
    }

    /// Règle : un `.kn5` isolé qui n'est pas un mannequin garde son chemin.
    ///
    /// C'est la moitié qui protège — sans elle, tout `.kn5` traînant à la
    /// racine d'une archive partirait dans `content/driver/`. Le pendant
    /// positif se mesure sur de vrais mods, hors tests unitaires : voir
    /// `driver::bodies::tests::what_the_detector_says_about_real_mods`.
    #[test]
    fn a_loose_kn5_that_is_not_a_driver_keeps_its_path() {
        let base = crate::testutil::temp_dir("import-loose-kn5");
        let src = base.join("something.kn5");
        std::fs::write(&src, b"not a kn5 at all").expect("écriture");
        assert_eq!(
            leftover_rel(Path::new("something.kn5"), &src),
            None,
            "illisible, donc pas un mannequin, donc on ne le déplace pas"
        );
    }

    /// Règle : un `.kn5` qui a déjà une destination dans le jeu n'est même pas
    /// ouvert — c'est ce qui empêche le détecteur de coûter un parsing par
    /// modèle de voiture.
    #[test]
    fn a_kn5_already_bound_for_the_game_is_left_alone() {
        let base = crate::testutil::temp_dir("import-bound-kn5");
        let src = base.join("model.kn5");
        std::fs::write(&src, b"x").expect("écriture");
        assert_eq!(
            leftover_rel(Path::new("content/cars/x/model.kn5"), &src),
            None,
            "son chemin mène déjà dans le jeu"
        );
    }

    use crate::config::AppConfig;
    use std::process::Command;

    /// Import d'un dossier hors du lot qui l'encadre en production : contexte
    /// de progression silencieux, item unique. Reproduit ce que fait
    /// `import_folders` autour de lui, copie de la source comprise — sans quoi
    /// les tests qui vérifient `kept_archive_path` passeraient à côté.
    /// Règle (§4.2bis) : la progression d'un mod reste dans la part qui lui
    /// revient et va d'un bout à l'autre. Sans cette projection, la copie d'un
    /// mod de plusieurs Go laisserait la barre immobile — puis un mod ferait
    /// avancer la barre au-delà de sa propre part.
    #[test]
    fn a_mods_own_progress_stays_inside_its_share_of_the_bar() {
        let ctx = ImportCtx::silent();
        ctx.plan(vec![crate::import_progress::ItemPlan {
            label: "item".into(),
            extract_w: 0.0,
            file_w: 10.0,
        }]);
        // Deuxième mod sur trois : sa part va de filing_ratio(1,3) à (2,3).
        let report = mod_progress(&ctx, 0, 1, 3);
        report(0.0);
        assert_eq!(ctx.item_ratio_for_test(), filing_ratio(1, 3), "début de la part");
        report(0.5);
        let mid = ctx.item_ratio_for_test();
        assert!(
            mid > filing_ratio(1, 3) && mid < filing_ratio(2, 3),
            "mi-copie, dans la part : {mid}"
        );
        report(1.0);
        assert_eq!(
            ctx.item_ratio_for_test(),
            filing_ratio(2, 3),
            "fin de la part, pas au-delà"
        );
    }

    pub(super) fn import_folder_for_test(
        conn: &Connection,
        cfg: &AppConfig,
        rules: &Rules,
        dir: &Path,
        copy: bool,
        decisions: &[ImportDecision],
    ) -> ArchiveResult {
        let ctx = ImportCtx::silent();
        let kept = keep_source(cfg, dir, &source_label(dir));
        import_one_folder(&ctx, conn, cfg, rules, 0, dir, copy, decisions, kept.as_deref())
    }

    /// Crée un dossier voiture synthétique <root>/<id>/ui/ui_car.json + un .kn5.
    pub(super) fn make_fake_car(root: &Path, id: &str) {
        let ui = root.join(id).join("ui");
        std::fs::create_dir_all(&ui).unwrap();
        std::fs::write(
            ui.join("ui_car.json"),
            r#"{"name":"My Test Car","brand":"TestBrand","tags":["gt3","turbo","italy"],"class":"race","year":2020,"version":"1.0","author":"Tester"}"#,
        )
        .unwrap();
        std::fs::write(root.join(id).join("model.kn5"), b"FAKE_KN5_DATA").unwrap();
    }

    /// Circuit synthétique <root>/<id>/ui/ui_track.json + un .kn5.
    pub(super) fn make_fake_track(root: &Path, id: &str) {
        let ui = root.join(id).join("ui");
        std::fs::create_dir_all(&ui).unwrap();
        std::fs::write(
            ui.join("ui_track.json"),
            r#"{"name":"My Test Track","country":"Italy","tags":["road"],"version":"1.0","author":"Tester"}"#,
        )
        .unwrap();
        std::fs::write(root.join(id).join("model.kn5"), b"FAKE_KN5_DATA").unwrap();
    }

    /// Voiture synthétique <root>/<id> avec `ui/ui_car.json` + les fichiers
    /// relatifs listés (contenu = leur nom, pour varier les tailles/signatures).
    fn make_car_with_files(root: &Path, id: &str, files: &[&str]) {
        let base = root.join(id);
        std::fs::create_dir_all(base.join("ui")).unwrap();
        std::fs::write(
            base.join("ui").join("ui_car.json"),
            br#"{"name":"Spa Test","brand":"B","tags":[]}"#,
        )
        .unwrap();
        for f in files {
            let p = base.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, f.as_bytes()).unwrap();
        }
    }

    /// Zippe <src>/* dans <zip> via 7-Zip.
    pub(super) fn zip_dir(sevenzip: &Path, src: &Path, zip: &Path) {
        let status = Command::new(sevenzip)
            .current_dir(src)
            .arg("a")
            .arg(zip)
            .arg("*")
            .status()
            .unwrap();
        assert!(status.success(), "7z a a échoué");
    }

    /// Règle (§7.3/§4.5.2) : une voiture enfermée dans un zip imbriqué, avec sa
    /// notice posée à côté, est importée comme une voiture — et la notice lui
    /// est rattachée.
    ///
    /// Bug réel : rien n'étant reconnu à la racine, l'archive entière partait en
    /// « autre mod ». La voiture n'entrait jamais en bibliothèque, et le `.zip`
    /// brut se retrouvait lié à la racine du dossier du jeu. Packaging courant
    /// (notice + archive), pas un cas tordu.
    #[test]
    fn car_locked_inside_a_nested_zip_is_imported_with_its_readme() {
        let Some(sevenzip) = crate::detect::find_7zip() else {
            eprintln!("7-Zip introuvable — test ignoré");
            return;
        };
        let base = crate::testutil::temp_dir("nested-zip");

        // inner.zip contient le dossier de la voiture, rien d'autre.
        let car_src = base.join("carsrc");
        make_fake_car(&car_src, "nested_car");
        let inner = base.join("inner.zip");
        zip_dir(&sevenzip, &car_src, &inner);

        // outer.zip = notice + inner.zip. Rien de reconnaissable à la racine.
        let outer_src = base.join("outersrc");
        std::fs::create_dir_all(&outer_src).unwrap();
        std::fs::write(outer_src.join("readme.txt"), b"notice du mod").unwrap();
        std::fs::copy(&inner, outer_src.join("inner.zip")).unwrap();
        let outer = base.join("outer.zip");
        zip_dir(&sevenzip, &outer_src, &outer);

        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let db = crate::overlay::Db(std::sync::Mutex::new(
            crate::overlay::open(&base.join("overlay.sqlite")).unwrap(),
        ));
        let cfg = AppConfig {
            sevenzip_exe: Some(sevenzip.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let res = import_archives(
            &ImportCtx::silent(),
            &db,
            &cfg,
            &rules,
            &[outer.to_string_lossy().into_owned()],
            &[],
        )
        .unwrap();

        assert_eq!(res[0].mods.len(), 1, "la voiture est reconnue, pas rangée en vrac");
        assert_eq!(res[0].mods[0].id_interne, "nested_car");
        assert_eq!(res[0].mods[0].outcome, "IMPORT");
        assert!(
            res[0].others.is_empty(),
            "plus de zip brut en « autre mod » : {:?}",
            res[0].others
        );
        // La notice suit la voiture, dans ses ressources (§4.5.2) — c'est un
        // document à lire, pas un ajout au jeu. Vérifié sur le disque : le
        // rangement d'une annexe à côté du mod n'incrémente aucun compteur du
        // rapport, seul l'emplacement fait foi.
        let res_dir = crate::resources::resources_dir(&library, ModKind::Car, "nested_car");
        assert!(
            res_dir.join("readme.txt").is_file(),
            "notice rangée dans les ressources de la voiture, pas laissée seule ({})",
            res_dir.display()
        );
    }

    /// Règle (§7.3) : une archive imbriquée qu'on ne sait pas ouvrir n'est pas
    /// perdue. Elle disparaissait au nettoyage du dossier temporaire, sans trace
    /// ni recours. Conservée en « autre mod » — mais **inactive** : déployer une
    /// archive la poserait telle quelle dans le dossier du jeu.
    #[test]
    fn unreadable_nested_archive_is_kept_but_never_deployed() {
        let Some(sevenzip) = crate::detect::find_7zip() else {
            eprintln!("7-Zip introuvable — test ignoré");
            return;
        };
        let base = crate::testutil::temp_dir("broken-nested");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&ac).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            sevenzip_exe: Some(sevenzip),
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        // Une voiture reconnue, plus un « zip » qui n'en est pas un.
        let src = base.join("WithBrokenZip");
        make_fake_car(&src, "ok_car");
        std::fs::write(src.join("broken.zip"), b"ceci n'est pas une archive").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(r.mods.len(), 1, "la voiture passe malgré l'archive illisible");
        assert_eq!(r.others.len(), 1, "l'archive illisible est conservée : {:?}", r.others);

        // Conservée en bibliothèque, mais rien de posé dans le jeu.
        let others = crate::overlay::list_other_mods(&conn).unwrap();
        assert_eq!(others.len(), 1);
        assert!(!others[0].is_active, "jamais déployée : c'est une archive");
        assert!(
            !ac.join("broken.zip").exists(),
            "aucune archive posée à la racine du jeu"
        );
    }

    #[test]
    fn mod_folder_contents_are_never_extracted_whatever_the_mode() {
        // Règle d'or (§4.5.1) : rien ne sort du dossier du mod, quel que soit le
        // réglage d'extraction. Bug réel — `logo.png`, `body_shadow.png` et
        // `tyre_*_shadow.png`, de vrais assets AC vivant à la racine du dossier
        // voiture, ont été sortis de 23 mods par un tri fondé sur l'extension.
        for mode in ["info_only", "all"] {
            let base = crate::testutil::temp_dir("import-golden");
            let library = base.join("library");
            std::fs::create_dir_all(&library).unwrap();
            let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
            let mut cfg = AppConfig {
                library_path: Some(library.clone()),
                ..Default::default()
            };
            cfg.prefs.resource_extraction_mode = mode.into();
            let rules = crate::rules::default_rules();

            let src = base.join("src");
            let files = [
                "model.kn5",
                "logo.png",
                "body_shadow.png",
                "tyre_0_shadow.png",
                "changelog.txt",
                "presentation.pdf",
                "livery_template.psd",
            ];
            make_car_with_files(&src, "annex_car", &files);
            let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
            assert_eq!(r.mods[0].outcome, "IMPORT");
            assert_eq!(r.mods[0].resources_extracted, 0, "rien extrait du mod ({mode})");

            let versions = crate::overlay::get_versions(&conn, "annex_car").unwrap();
            let content_dir = library.join(&versions[0].library_path);
            for f in files {
                assert!(content_dir.join(f).is_file(), "{f} conservé dans le mod ({mode})");
            }
            assert!(
                !library.join("resources").join("cars").join("annex_car").exists(),
                "aucun dossier ressources créé ({mode})"
            );
        }
    }

    #[test]
    fn a_rebuild_that_adds_more_than_the_mod_had_is_asked_not_replaced() {
        // §4.3. Real case: Interlagos 2020 overwrites the 15 files of the 2015
        // track and adds 54. A routine update (same files, a few new) still
        // replaces without a word.
        let diff = |overwritten, added, existing_total| crate::identity::DiffStats {
            added,
            overwritten,
            existing_total,
        };
        assert_eq!(classify_diff(&diff(15, 54, 15)), ImportClass::Rebuild, "rebuild: asked");
        assert_eq!(classify_diff(&diff(15, 3, 15)), ImportClass::Update, "routine update");
        assert_eq!(
            classify_diff(&diff(15, 15, 15)),
            ImportClass::Update,
            "doubling is still an update"
        );
    }

    #[test]
    fn a_pack_wrapped_in_one_folder_still_delivers_what_sits_beside_its_cars() {
        // Bug réel (NFS Tournament A/B, A3DR Porsche 993) : l'archive emballe
        // tout dans un dossier à son nom. `modscan` descend l'emballage et
        // trouve les voitures — elles s'installaient bien — mais le balayage
        // calculait ses restes depuis la racine d'extraction, donc
        // `content/texture` devenait `NFS_…/content/texture`, refusé comme
        // chemin hors jeu et jamais posé. Symptôme vu par l'utilisateur : pas de
        // `content/texture/crew_brand` dans AC alors que les voitures roulaient.
        let base = crate::testutil::temp_dir("import-wrapped");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        // Deux voitures : rien ne rattache `content/texture` à l'une d'elles
        // en particulier, il appartient donc au **pack** (§4.4).
        let src = base.join("src");
        let wrapper = src.join("NFS_TOURNAMENT_CLASS_A_2026-02-15");
        make_fake_car(&wrapper.join("content").join("cars"), "a3dr_ferrari_512tr");
        make_fake_car(&wrapper.join("content").join("cars"), "a3dr_lambo_diablo_vt");
        let tex = wrapper.join("content").join("texture").join("crew_brand");
        std::fs::create_dir_all(&tex).unwrap();
        std::fs::write(tex.join("logo.dds"), b"DDS").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(r.extras, 1, "rattaché au pack, pas laissé orphelin");
        assert!(r.others.is_empty(), "plus d'entrée anonyme : {:?}", r.others);

        let pack = crate::overlay::get_mod(&conn, "a3dr_ferrari_512tr")
            .unwrap()
            .unwrap()
            .source_pack
            .expect("les deux voitures partagent un pack");
        assert!(
            crate::extras::dir(&library, OwnerKind::Pack, &pack)
                .join("content")
                .join("texture")
                .join("crew_brand")
                .join("logo.dds")
                .is_file(),
            "rangé sous son vrai chemin de jeu — l'emballage n'en fait plus partie — \
             et sous le pack, donc il partira avec sa dernière voiture"
        );
    }

    #[test]
    fn documents_beside_the_mod_folder_are_extracted_to_resources() {
        // L'autre moitié de la règle (§4.5.1) : un PDF de présentation livré à la
        // racine de l'archive, à côté du dossier du mod, n'est pas du contenu
        // de jeu — il est rangé en ressources et jamais déployé dans AC.
        let base = crate::testutil::temp_dir("import-beside");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        // Archive « à la RSS » : la voiture sous content/cars/, un PDF à côté.
        let src = base.join("RSS_Pack");
        make_fake_car(&src.join("content").join("cars"), "beside_car");
        std::fs::write(src.join("Read Me - Beside.pdf"), b"%PDF").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert_eq!(r.mods.len(), 1, "la voiture est reconnue");
        assert!(r.others.is_empty(), "une annexe ne devient pas un « autre mod »");
        assert_eq!(r.extras, 0, "ni un ajout au jeu : elle n'a rien à faire dans AC");
        assert!(
            library
                .join("resources")
                .join("cars")
                .join("beside_car")
                .join("Read Me - Beside.pdf")
                .is_file(),
            "PDF rangé dans les ressources de la voiture qu'''il accompagne"
        );
    }

    #[test]
    fn ancillary_extraction_mode_none_drops_files_beside_the_mod() {
        // §4.5.2, mode « Aucun » : rien n'est extrait vers la bibliothèque, mais
        // l'annexe ne finit pas non plus dans le contenu de jeu (règle absolue,
        // indépendante du réglage). Ne vaut que pour ce qui est livré à côté du
        // mod — dans le mod, l'annexe reste simplement en place.
        let base = crate::testutil::temp_dir("import-none");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let mut cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        cfg.prefs.resource_extraction_mode = "none".into();
        let rules = crate::rules::default_rules();

        let src = base.join("NonePack");
        make_fake_car(&src.join("content").join("cars"), "annex_car2");
        std::fs::write(src.join("changelog.txt"), b"notes").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert!(
            r.others.iter().all(|o| o.resources_extracted == 0),
            "rien extrait en mode Aucun"
        );
        assert!(
            !library.join("resources").exists(),
            "aucun dossier ressources en mode Aucun"
        );
        // Copie (pas déplacement) : la source garde son annexe intacte.
        assert!(src.join("changelog.txt").is_file());
    }

    #[test]
    fn extension_detected_not_replaced() {
        // Bug Spa (§4.4) : un import qui ajoute surtout des chemins nouveaux et
        // n'écrase que peu de fichiers est une COUCHE, pas une mise à jour — la
        // base ne doit jamais être remplacée/perdue.
        let base = crate::testutil::temp_dir("import");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        // Base : 10 fichiers (dont model.kn5 pour la signature).
        let src1 = base.join("src1");
        make_car_with_files(
            &src1,
            "spa",
            &[
                "model.kn5",
                "data/a.ini",
                "data/b.ini",
                "data/c.ini",
                "data/d.ini",
                "data/e.ini",
                "data/f.ini",
                "data/g.ini",
                "data/h.ini",
            ],
        );
        let r1 = import_folder_for_test(&conn, &cfg, &rules, &src1, true, &[]);
        assert_eq!(r1.mods[0].outcome, "IMPORT");
        let base_version = crate::overlay::get_versions(&conn, "spa").unwrap();
        assert_eq!(base_version.len(), 1);
        let base_path = base_version[0].library_path.clone();

        // Extension : réécrit seulement ui_car.json (1/10) et ajoute 3 chemins
        // nouveaux (dont 2 .kn5 → signature différente, pas un doublon).
        let src2 = base.join("src2");
        make_car_with_files(&src2, "spa", &["new/layout1.kn5", "new/layout2.kn5", "new/extra.ini"]);
        let r2 = import_folder_for_test(&conn, &cfg, &rules, &src2, true, &[]);
        assert_eq!(r2.mods[0].outcome, "EXTENSION", "couche, pas mise à jour");
        assert_eq!(r2.mods[0].overwritten_count, Some(1));
        assert_eq!(r2.mods[0].added_count, Some(3));

        // La base est intacte : toujours une seule version, dossier + model.kn5 présents.
        assert_eq!(
            crate::overlay::get_versions(&conn, "spa").unwrap().len(),
            1,
            "aucune version ajoutée"
        );
        assert!(
            library.join(&base_path).join("model.kn5").is_file(),
            "contenu de base préservé"
        );
        // La couche est rangée à part.
        let layers = crate::overlay::list_layers(&conn, "spa", crate::layers::HostKind::Track).unwrap();
        assert_eq!(layers.len(), 1);
        assert!(library
            .join(&layers[0].library_path)
            .join("new")
            .join("layout1.kn5")
            .is_file());
    }

    #[test]
    fn stock_never_replaced() {
        // Règle absolue (§4.4) : un contenu de base Kunos ne reçoit jamais de
        // remplacement — tout import dessus est une couche, quelle que soit la
        // proportion de fichiers écrasés.
        let base = crate::testutil::temp_dir("import");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        // Contenu de base indexé (is_stock=1), sans version bibliothèque.
        let now = chrono::Local::now().to_rfc3339();
        crate::overlay::upsert_stock_mod(&conn, "ks_spa", "Car", Some("Kunos"), Some("Spa"), &now, false).unwrap();

        // Import « version complète améliorée » par-dessus : recouvrement total.
        let src = base.join("src");
        make_car_with_files(&src, "ks_spa", &["model.kn5", "data/surfaces.ini"]);
        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(r.mods[0].outcome, "EXTENSION", "le stock ne peut jamais être remplacé");
        assert_eq!(
            crate::overlay::get_versions(&conn, "ks_spa").unwrap().len(),
            0,
            "aucune version : base intacte"
        );
        assert_eq!(
            crate::overlay::list_layers(&conn, "ks_spa", crate::layers::HostKind::Track)
                .unwrap()
                .len(),
            1
        );
        assert!(
            crate::overlay::get_mod(&conn, "ks_spa").unwrap().unwrap().is_stock,
            "reste contenu de base"
        );
    }

    #[test]
    fn a_car_named_like_base_content_under_another_id_is_a_separate_mod() {
        // §4.4 / §4.2: only the same id makes a layer of the base content. A mod
        // that merely carries a Kunos car's brand and name (`bg_la_ferrari` vs
        // `ks_spa`) was offered as its replacement by the fuzzy match, and
        // "replace" would have deleted the base entry from the overlay.
        let base = crate::testutil::temp_dir("import");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let now = chrono::Local::now().to_rfc3339();
        crate::overlay::upsert_stock_mod(&conn, "ks_spa", "Car", Some("B"), Some("Spa Test"), &now, false).unwrap();

        let src = base.join("src");
        make_car_with_files(&src, "bg_spa", &["model.kn5"]);
        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(r.mods[0].outcome, "IMPORT", "a different id is a mod of its own");
        assert!(
            r.mods[0].conflict.is_none(),
            "no replacement is offered for base content"
        );

        assert!(
            resolve_conflict(&conn, &cfg, "bg_spa", "ks_spa", "replace").is_err(),
            "replace refuses base content even when asked directly"
        );
        assert!(
            crate::overlay::get_mod(&conn, "ks_spa").unwrap().is_some(),
            "the base entry is still there"
        );
    }

    #[test]
    fn import_over_an_unmanaged_mod_writes_nothing() {
        // Rule (§8.2): a mod the user installed outside Pit Box is
        // never written over, not even as a layer. Before the distinction it
        // was filed as Kunos content, so this very import turned into an
        // "extension" — which copies the real folder to `stock_base/` and then
        // **deletes** it to build a composed tree in its place. On someone's
        // already-modded install, that moved their mod without telling them.
        let base = crate::testutil::temp_dir("import-unmanaged");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let now = chrono::Local::now().to_rfc3339();
        crate::overlay::upsert_stock_mod(&conn, "rss_formula_hybrid", "Car", None, Some("RSS"), &now, true).unwrap();

        let src = base.join("src");
        make_car_with_files(&src, "rss_formula_hybrid", &["model.kn5", "data/surfaces.ini"]);
        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);

        assert_eq!(r.mods[0].outcome, "UNMANAGED", "nothing decided, nothing written");
        assert_eq!(
            crate::overlay::get_versions(&conn, "rss_formula_hybrid").unwrap().len(),
            0,
            "no version stored"
        );
        assert_eq!(
            crate::overlay::list_layers(&conn, "rss_formula_hybrid", crate::layers::HostKind::Track)
                .unwrap()
                .len(),
            0,
            "no layer either — that is the whole point"
        );
    }

    #[test]
    fn reimporting_the_same_archive_replaces_its_layer_instead_of_stacking_one() {
        // Bug réel signalé sur `spa2022-release_V1-03.rar`, un layout posé sur
        // le circuit Kunos. Deux imports de la même archive donnaient deux
        // couches, et le décompte affiché trahissait la mécanique : « 109
        // ajoutés · 0 écrasés » pour la première (comparée au circuit Kunos nu)
        // et « 0 ajouté · 109 écrasés » pour la seconde (comparée au circuit
        // **déjà composé** avec la première).
        //
        // Une couche a une identité — son parent et l'archive dont elle vient.
        // Réimporter remplace la sienne, comme un mod réimporté remplace sa
        // version (§4.3).
        let base = crate::testutil::temp_dir("import-layer-reimport");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content").join("tracks")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        // Circuit de base Kunos : jamais remplacé, tout import dessus est une
        // couche (§4.4).
        let now = chrono::Local::now().to_rfc3339();
        crate::overlay::upsert_stock_mod(&conn, "spa", "Track", None, Some("Spa"), &now, false).unwrap();
        let stock = ac.join("content").join("tracks").join("spa");
        std::fs::create_dir_all(&stock).unwrap();
        std::fs::write(stock.join("spa.kn5"), b"KUNOS").unwrap();

        let src = base.join("spa2022-release_V1-03.rar");
        make_fake_track(&src.join("content").join("tracks"), "spa");

        let first = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(first.mods[0].outcome, "EXTENSION", "premier import : une extension");
        assert_eq!(
            crate::overlay::list_layers(&conn, "spa", crate::layers::HostKind::Track)
                .unwrap()
                .len(),
            1
        );

        let second = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(
            second.mods[0].outcome, "LAYER_REPLACE",
            "reimport: the layer is replaced, and the report says it is the layer, not the track"
        );
        let layers = crate::overlay::list_layers(&conn, "spa", crate::layers::HostKind::Track).unwrap();
        assert_eq!(layers.len(), 1, "une seule couche, pas deux : {layers:?}");
        assert!(
            library.join(&layers[0].library_path).join("ui").is_dir(),
            "et c'est bien la nouvelle qui est en place"
        );

        // Une archive **différente** posée sur le même circuit reste une
        // seconde couche : c'est l'identité de l'archive qui compte, pas le
        // parent.
        let other = base.join("spa-lights.rar");
        make_fake_track(&other.join("content").join("tracks"), "spa");
        import_folder_for_test(&conn, &cfg, &rules, &other, true, &[]);
        assert_eq!(
            crate::overlay::list_layers(&conn, "spa", crate::layers::HostKind::Track)
                .unwrap()
                .len(),
            2,
            "deux archives distinctes, deux couches"
        );
    }

    #[test]
    fn ambiguous_blocks_then_resolves() {
        // Cas ambigu (§4.4) : import unitaire → rien écrit, on attend le choix ;
        // reprise avec la décision "update" → vraie mise à jour.
        let base = crate::testutil::temp_dir("import");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        // Base : 5 fichiers.
        let src1 = base.join("src1");
        make_car_with_files(&src1, "amb", &["model.kn5", "data/a.ini", "data/b.ini", "data/c.ini"]);
        import_folder_for_test(&conn, &cfg, &rules, &src1, true, &[]);

        // Entrant : écrase 2/5 (ui_car.json + data/a.ini), signature changée
        // (model2.kn5), 1 chemin nouveau → coverage 0.4 = bande ambiguë.
        let src2 = base.join("src2");
        make_car_with_files(&src2, "amb", &["model2.kn5", "data/a.ini", "new/y.ini"]);
        let r = import_folder_for_test(&conn, &cfg, &rules, &src2, true, &[]);
        assert_eq!(r.mods[0].outcome, "AMBIGUOUS");
        assert_eq!(r.mods[0].overwritten_count, Some(2));
        assert_eq!(r.mods[0].existing_total, Some(5));
        assert_eq!(
            crate::overlay::get_versions(&conn, "amb").unwrap().len(),
            1,
            "rien écrit tant qu'on n'a pas décidé"
        );
        assert_eq!(
            crate::overlay::list_layers(&conn, "amb", crate::layers::HostKind::Track)
                .unwrap()
                .len(),
            0
        );

        // Reprise avec la décision "update".
        let decisions = vec![ImportDecision {
            id: "amb".into(),
            decision: "update".into(),
        }];
        let r2 = import_folder_for_test(&conn, &cfg, &rules, &src2, true, &decisions);
        assert_eq!(r2.mods[0].outcome, "UPDATE_REPLACE");
        assert_eq!(
            crate::overlay::get_versions(&conn, "amb").unwrap().len(),
            2,
            "nouvelle version après décision"
        );
    }

    /// Règle (§4.4) : une reprise après arbitrage ne rejoue que le mod tranché.
    /// Rejouer ses voisins les faisait revenir en « doublon » — donc sans dégât,
    /// mais au prix du lot entier, et la barre annonçait un travail qui n'en
    /// était pas un.
    #[test]
    fn resuming_an_ambiguous_decision_touches_only_the_decided_mod() {
        let base = crate::testutil::temp_dir("import-resume");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        // Un pack de deux voitures : une qui deviendra ambiguë, une voisine.
        let src1 = base.join("src1");
        make_car_with_files(&src1, "amb", &["model.kn5", "data/a.ini", "data/b.ini", "data/c.ini"]);
        make_fake_car(&src1, "neighbour");
        import_folder_for_test(&conn, &cfg, &rules, &src1, true, &[]);

        // Second import du même pack : « amb » change assez pour être ambiguë,
        // la voisine est à l'identique.
        let src2 = base.join("src2");
        make_car_with_files(&src2, "amb", &["model2.kn5", "data/a.ini", "new/y.ini"]);
        make_fake_car(&src2, "neighbour");
        let r = import_folder_for_test(&conn, &cfg, &rules, &src2, true, &[]);
        assert_eq!(r.mods.len(), 2, "les deux voitures sont vues au premier passage");

        // Reprise : seule « amb » est tranchée.
        let decisions = vec![ImportDecision {
            id: "amb".into(),
            decision: "update".into(),
        }];
        let r2 = import_folder_for_test(&conn, &cfg, &rules, &src2, true, &decisions);
        assert_eq!(r2.mods.len(), 1, "la voisine n'est pas rejouée : {:?}", r2.mods);
        assert_eq!(r2.mods[0].id_interne, "amb");
        assert_eq!(r2.mods[0].outcome, "UPDATE_REPLACE");
        assert_eq!(
            crate::overlay::get_versions(&conn, "amb").unwrap().len(),
            2,
            "nouvelle version après décision"
        );
        assert_eq!(
            crate::overlay::get_versions(&conn, "neighbour").unwrap().len(),
            1,
            "la voisine n'a pas bougé"
        );
    }

    /// Règle : l'avancement du rangement d'un item est croissant et reste dans
    /// [0,1] — c'est ce qui garantit que la barre globale, qui l'agrège, ne
    /// recule jamais (§4.2bis).
    #[test]
    fn filing_ratio_grows_monotonically_within_bounds() {
        assert!(filing_ratio(0, 0) > 0.0 && filing_ratio(0, 0) < 1.0, "item sans mod");
        let mut previous = SCAN_SHARE;
        for done in 1..=5 {
            let r = filing_ratio(done, 5);
            assert!(r > previous, "croissant à {done}/5 : {r} <= {previous}");
            assert!(r <= 1.0, "borné à 1 : {r}");
            previous = r;
        }
        assert!(
            filing_ratio(5, 5) < 1.0,
            "le dernier mod ne finit pas l'item : skins, apps et restes viennent après"
        );
    }

    /// Règle : la queue d'un item (§4.2bis) reprend exactement là où le dernier
    /// mod s'est arrêté et va jusqu'au bout, bande après bande. Un trou entre
    /// deux bandes ferait sauter la barre ; un chevauchement la ferait reculer.
    #[test]
    fn tail_bands_chain_from_the_last_mod_to_the_end_of_the_item() {
        // La séquence qu'un item parcourt réellement : dernier mod rangé, puis
        // 4 livrées, une app, 3 restes.
        let steps = [
            filing_ratio(3, 3),
            tail_ratio(TAIL_START, TAIL_SUBS_END, 0, 4),
            tail_ratio(TAIL_START, TAIL_SUBS_END, 4, 4),
            tail_ratio(TAIL_SUBS_END, TAIL_APPS_END, 1, 1),
            tail_ratio(TAIL_APPS_END, 1.0, 0, 3),
            tail_ratio(TAIL_APPS_END, 1.0, 3, 3),
        ];
        for pair in steps.windows(2) {
            assert!(pair[1] >= pair[0], "la barre ne recule jamais : {steps:?}");
        }
        assert_eq!(steps[0], TAIL_START, "la queue reprend là où le dernier mod s'arrête");
        assert_eq!(steps[steps.len() - 1], 1.0, "le balayage des restes ferme l'item");
        // Rien à traiter dans une bande : elle est derrière nous, pas devant.
        assert_eq!(tail_ratio(TAIL_APPS_END, 1.0, 0, 0), 1.0, "aucun reste = bande finie");
    }

    /// Règle : un lot qui ne peut pas tenir sur le volume de la bibliothèque est
    /// refusé AVANT d'écrire quoi que ce soit (§4.2bis) — un import mort à
    /// mi-parcours laisse un temporaire et une bibliothèque à nettoyer à la main.
    #[test]
    fn disk_space_check_refuses_a_batch_that_cannot_fit() {
        let base = crate::testutil::temp_dir("diskspace");
        let cfg = AppConfig {
            library_path: Some(base.to_path_buf()),
            ..Default::default()
        };
        assert!(check_disk_space(&cfg, &[1024], 1.5).is_ok(), "1 Ko tient toujours");
        let huge = u64::MAX / 4;
        assert_eq!(
            check_disk_space(&cfg, &[huge], 1.5),
            Err(crate::errors::NOT_ENOUGH_DISK_SPACE.to_string()),
            "4 exaoctets ne tiennent nulle part"
        );
    }

    /// Règle : une bibliothèque non configurée ne doit pas faire échouer le
    /// contrôle d'espace — il n'y a alors aucun volume à interroger, et refuser
    /// sur une information absente bloquerait un import parfaitement valide.
    #[test]
    fn disk_space_check_stays_silent_without_a_library() {
        let cfg = AppConfig::default();
        assert!(check_disk_space(&cfg, &[u64::MAX / 4], 1.5).is_ok(), "rien à vérifier");
    }

    /// Règle : une annulation demandée avant le lancement n'importe rien
    /// (§4.2bis). L'arrêt est constaté entre deux items, jamais au milieu du
    /// rangement d'un mod — donc ici, aucun item n'est entamé.
    #[test]
    fn cancelled_batch_imports_nothing() {
        let base = crate::testutil::temp_dir("import-cancel");
        let src = base.join("src");
        make_fake_car(&src, "never_imported");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let db_path = base.join("overlay.sqlite");
        let db = crate::overlay::Db(std::sync::Mutex::new(crate::overlay::open(&db_path).unwrap()));
        let cfg = AppConfig {
            sevenzip_exe: Some(crate::testutil::sevenzip()),
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let out = import_folders(
            &ImportCtx::silent_cancelled(),
            &db,
            &cfg,
            &rules,
            &[src.to_string_lossy().into_owned()],
            true,
            &[],
        )
        .unwrap();
        assert!(out.is_empty(), "aucun item traité");
        assert!(
            crate::overlay::list_mods(&db.0.lock().unwrap()).unwrap().is_empty(),
            "rien n'a été écrit en overlay"
        );
    }

    #[test]
    fn full_import_pipeline() {
        // Nécessite 7-Zip ; sinon le test est ignoré silencieusement.
        let Some(sevenzip) = crate::detect::find_7zip() else {
            eprintln!("7-Zip introuvable — test ignoré");
            return;
        };

        let base = crate::testutil::temp_dir("import");
        let src = base.join("src");
        std::fs::create_dir_all(&src).unwrap();
        make_fake_car(&src, "test_car");
        let zip = base.join("test_car.zip");
        zip_dir(&sevenzip, &src, &zip);

        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let db_path = base.join("overlay.sqlite");
        let db = crate::overlay::Db(std::sync::Mutex::new(crate::overlay::open(&db_path).unwrap()));

        let cfg = AppConfig {
            sevenzip_exe: Some(sevenzip.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };

        let rules = crate::rules::default_rules();

        // --- 1er import : NOUVEAU ---
        let zip_str = zip.to_string_lossy().into_owned();
        let res = import_archives(
            &ImportCtx::silent(),
            &db,
            &cfg,
            &rules,
            std::slice::from_ref(&zip_str),
            &[],
        )
        .unwrap();
        assert_eq!(res.len(), 1);
        assert!(res[0].error.is_none(), "erreur: {:?}", res[0].error);
        assert_eq!(res[0].mods.len(), 1);
        assert_eq!(res[0].mods[0].outcome, "IMPORT");
        assert_eq!(res[0].mods[0].id_interne, "test_car");

        // Fichier rangé dans la bibliothèque + ui_car.json préservé.
        let conn = db.0.lock().unwrap();
        let mods = crate::overlay::list_mods(&conn).unwrap();
        assert_eq!(mods.len(), 1);
        assert_eq!(mods[0].display_name.as_deref(), Some("My Test Car"));
        assert_eq!(mods[0].version_count, 1);
        assert_eq!(mods[0].tags_from_mod, vec!["gt3", "turbo", "italy"]);

        // Harmonisation (§5) : gt3 -> #gt3 (catégorie), turbo -> aspiration,
        // italy -> pays ; les tags techniques/pays sont retirés du vocabulaire.
        assert_eq!(mods[0].category.as_deref(), Some("#gt3"));
        assert!(mods[0].tags_from_rule.contains(&"#gt3".to_string()));
        assert_eq!(mods[0].aspiration.as_deref(), Some("TURBO"));
        assert_eq!(mods[0].country.as_deref(), Some("Italy"));
        assert!(!mods[0].tags_from_rule.contains(&"turbo".to_string()));
        assert!(!mods[0].tags_from_rule.contains(&"italy".to_string()));
        let versions = crate::overlay::get_versions(&conn, "test_car").unwrap();
        let lib_ui = library.join(&versions[0].library_path).join("ui").join("ui_car.json");
        assert!(lib_ui.is_file(), "ui_car.json doit exister dans la bibliothèque");
        drop(conn); // libéré avant le prochain run_import, qui reprend le verrou lui-même.

        // --- 2e import de la MÊME archive : DOUBLON (pas de réimport) ---
        let res_dup = import_archives(
            &ImportCtx::silent(),
            &db,
            &cfg,
            &rules,
            std::slice::from_ref(&zip_str),
            &[],
        )
        .unwrap();
        assert_eq!(res_dup[0].mods[0].outcome, "DUPLICATE");
        assert_eq!(
            crate::overlay::list_mods(&db.0.lock().unwrap()).unwrap()[0].version_count,
            1,
            "réimport à l'identique → toujours une seule version"
        );

        // --- 3e import avec contenu modifié : MISE À JOUR (nouvelle version) ---
        std::fs::write(src.join("test_car").join("model.kn5"), b"DIFFERENT_KN5_CONTENT_XXL").unwrap();
        let zip2 = base.join("test_car_v2.zip");
        zip_dir(&sevenzip, &src, &zip2);
        let res2 = import_archives(
            &ImportCtx::silent(),
            &db,
            &cfg,
            &rules,
            &[zip2.to_string_lossy().into_owned()],
            &[],
        )
        .unwrap();
        assert_eq!(res2[0].mods[0].outcome, "UPDATE_REPLACE");
        let mods2 = crate::overlay::list_mods(&db.0.lock().unwrap()).unwrap();
        assert_eq!(mods2.len(), 1, "toujours un seul mod logique");
        assert_eq!(mods2[0].version_count, 2, "deux versions coexistent");
    }

    #[test]
    fn app_activated_by_default_on_import() {
        // Bug réel : une app importée restait inactive tant qu'on n'allait pas
        // cliquer « Activer » sur l'écran Apps — contrairement aux mods
        // voiture/circuit (`auto_activate`) et aux mods « autres »
        // (`activate_other` appelé juste après l'import), §4.2/§8.4.
        let base = crate::testutil::temp_dir("import-app-autoactivate");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&ac).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("MyApp");
        let app = src.join("apps").join("lua").join("MyApp");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(app.join("MyApp.lua"), b"-- app").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert_eq!(r.apps.len(), 1);
        assert!(
            crate::activation::is_junction(&ac.join("apps").join("lua").join("MyApp")),
            "app activée dès l'import, sans action manuelle"
        );
    }

    /// Rule (§8.4): a car archive that embeds an older edition of an app the
    /// library holds imports the car, and leaves the app as it is — the older
    /// copy waits as a question that the import report announces.
    #[test]
    fn a_car_archive_embedding_an_older_app_keeps_the_newer_one() {
        let base = crate::testutil::temp_dir("import-older-app");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&ac).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();
        let write_app = |root: &Path, version: &str| {
            let app = root.join("apps").join("lua").join("RSS_Settings");
            std::fs::create_dir_all(&app).unwrap();
            std::fs::write(app.join("RSS_Settings.lua"), format!("-- {version}")).unwrap();
            std::fs::write(app.join("manifest.ini"), format!("[ABOUT]\nVERSION = {version}\n")).unwrap();
        };

        let app_src = base.join("RSS_Settings_3.1");
        write_app(&app_src, "3.1");
        import_folder_for_test(&conn, &cfg, &rules, &app_src, true, &[]);

        let car_src = base.join("rss_car");
        make_fake_car(&car_src.join("content").join("cars"), "rss_gtm_lanzo_v8");
        write_app(&car_src, "3.0");
        let r = import_folder_for_test(&conn, &cfg, &rules, &car_src, true, &[]);

        assert!(r.error.is_none(), "unexpected error: {:?}", r.error);
        assert_eq!(r.mods.len(), 1, "the car is imported");
        assert!(r.apps.is_empty(), "the app is not reimported");
        assert_eq!(r.pending, 1, "the report announces a question");
        let live = ac
            .join("apps")
            .join("lua")
            .join("RSS_Settings")
            .join("RSS_Settings.lua");
        assert_eq!(
            std::fs::read_to_string(live).unwrap(),
            "-- 3.1",
            "the game still runs 3.1"
        );
    }

    #[test]
    fn unrecognized_folder_becomes_other_mod() {
        // Type non reconnu (ni voiture, circuit, skin, son, app) : jamais
        // perdu, rangé comme « autre mod » et activé par défaut (§7.3).
        let base = crate::testutil::temp_dir("import");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("extension").join("config")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("MyShaderPack");
        let leaf = src.join("extension").join("config").join("new_thing");
        std::fs::create_dir_all(&leaf).unwrap();
        std::fs::write(leaf.join("settings.ini"), b"x").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert_eq!(r.mods.len(), 0);
        assert_eq!(r.others.len(), 1);
        assert_eq!(r.others[0].id, "MyShaderPack");
        assert!(library.join("others").join("MyShaderPack").exists());
        assert!(
            crate::activation::is_junction(&ac.join("extension").join("config").join("new_thing")),
            "activé par défaut comme les autres types (§4.2)"
        );
    }

    #[test]
    fn what_is_delivered_beside_an_app_belongs_to_that_app() {
        // Deux bugs successifs, et c'est le second qui est corrigé ici.
        //
        // 1. Mods style CMRT : une app livrée avec, à côté, un dossier visant
        //    `extension/…` — dès que l'app était reconnue, tout le reste
        //    disparaissait silencieusement au tri (tout-ou-rien §7.3).
        // 2. Le reste survivait, mais **sans propriétaire** : le balayage ne
        //    connaissait que voitures et circuits, donc il devenait un « autre
        //    mod » anonyme. Rien ne le reliait plus à l'app — il survivait donc
        //    à sa suppression, exactement le défaut que les ajouts au jeu
        //    (§4.5.3) existent pour éviter.
        //
        // Une app est désormais propriétaire au même titre qu'une voiture : le
        // dossier devient un de ses ajouts au jeu, posé fichier par fichier
        // (hardlink) et non par jonction, et il vit et meurt avec elle.
        let base = crate::testutil::temp_dir("import-leftover-dir");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("extension").join("config")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("MyApp_Pack");
        let app = src.join("apps").join("lua").join("MyApp");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(app.join("MyApp.lua"), b"-- app").unwrap();

        let leaf = src.join("extension").join("config").join("new_thing");
        std::fs::create_dir_all(&leaf).unwrap();
        std::fs::write(leaf.join("settings.ini"), b"x").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert_eq!(r.apps.len(), 1, "l'app est bien reconnue");
        assert_eq!(r.extras, 1, "le dossier voisin est un ajout au jeu de l'app");
        assert!(
            r.others.is_empty(),
            "plus d'entrée anonyme : il a un propriétaire, donc il n'est plus orphelin"
        );
        assert!(library.join("apps").join("MyApp").join("MyApp.lua").is_file());
        assert!(
            crate::extras::dir(&library, OwnerKind::App, "MyApp")
                .join("extension")
                .join("config")
                .join("new_thing")
                .join("settings.ini")
                .is_file(),
            "rangé sous les ajouts au jeu de l'app, chemin d'AC préservé"
        );
        assert!(
            ac.join("extension")
                .join("config")
                .join("new_thing")
                .join("settings.ini")
                .is_file(),
            "posé dans AC dès l'import, l'app étant activée par défaut (§4.2)"
        );

        // Et il repart avec elle : c'est tout l'intérêt d'avoir un propriétaire.
        crate::apps::remove_app(&conn, &cfg, "MyApp").unwrap();
        assert!(
            !ac.join("extension").join("config").join("new_thing").exists(),
            "l'ajout au jeu meurt avec l'app qui l'a apporté (§4.5.3)"
        );
    }

    #[test]
    fn an_accompanied_wrapper_still_reaches_the_game() {
        // Bug reel (VRC Pageau 9T8) : l'auteur emballe le jeu dans `AC Files/`
        // mais pose a cote un manuel et des fonds d'ecran. Sept entrees a la
        // racine, donc aucun emballage traversable par la forme — et
        // `AC Files/content/fonts` etait refuse comme non-chemin de jeu. La
        // voiture s'installait, sa font non, en silence.
        //
        // La racine de jeu se deduit desormais de l'endroit ou la voiture a ete
        // trouvee (`acpath::game_root`), et les deux racines cohabitent : la
        // notice posee **hors** de l'emballage reste une annexe.
        let base = crate::testutil::temp_dir("import-wrapped-beside");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("VRC_Pageau");
        let game = src.join("AC Files");
        make_fake_car(&game.join("content").join("cars"), "vrc_pageau");
        let fonts = game.join("content").join("fonts");
        std::fs::create_dir_all(&fonts).unwrap();
        std::fs::write(fonts.join("vrc.txt"), b"FONT").unwrap();
        std::fs::write(src.join("MANUAL.pdf"), b"PDF").unwrap();
        std::fs::create_dir_all(src.join("Wallpapers")).unwrap();
        std::fs::write(src.join("Wallpapers").join("01.jpg"), b"JPG").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert_eq!(r.mods.len(), 1, "la voiture est trouvee sous l'emballage");
        assert!(
            ac.join("content").join("fonts").join("vrc.txt").is_file(),
            "la font atteint le jeu : l'emballage ne fait plus partie du chemin"
        );
        assert!(
            crate::resources::resources_dir(&library, ModKind::Car, "vrc_pageau")
                .join("MANUAL.pdf")
                .is_file(),
            "la notice posee hors de l'emballage reste une annexe (§4.5.2)"
        );
        // Les fonds d'ecran ne sont ni un chemin de jeu ni un document isole :
        // gardes, listes « hors chemin de jeu », jamais poses. C'est ce que le
        // lot suivant transformera en question a l'utilisateur.
        assert!(
            !ac.join("Wallpapers").exists(),
            "un dossier d'archive ne se deverse pas a la racine de l'install"
        );
    }

    #[test]
    fn a_jsgme_mods_folder_is_never_laid_into_the_game() {
        // Bug reel (LA Canyons) : l'archive livre `MODS/<variante>/content/…`,
        // la convention JSGME. `mods/` figurait dans les dossiers de jeu, donc
        // les variantes etaient posees dans `<AC>\MODS\` — ou AC ne regarde
        // jamais. Le patch « Hide Pit Crew » s'installait avec l'apparence du
        // succes et ne faisait rien.
        let base = crate::testutil::temp_dir("import-jsgme");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content").join("tracks")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        // Arborescence de l'archive reelle : trois variantes sous `MODS/`,
        // chacune decrite par son `description.jsgme`, et deux notices a la
        // racine. Le circuit est dans l'une d'elles, les deux autres sont des
        // options que l'auteur propose.
        let src = base.join("LA_Canyons");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("Install Guide.pdf"), b"PDF").unwrap();
        let mods = src.join("MODS");

        let main = mods.join("LA Canyons - Main");
        make_fake_track(&main.join("content").join("tracks"), "la_canyons");
        std::fs::write(main.join("description.jsgme"), b"LA Canyons - Main").unwrap();

        let patch = mods.join("LA Canyons - Hide Pit Crew");
        std::fs::create_dir_all(patch.join("content").join("objects3D")).unwrap();
        std::fs::write(patch.join("content").join("objects3D").join("pitcrew.kn5"), b"PATCH").unwrap();
        std::fs::write(patch.join("description.jsgme"), b"Hide Pit Crew").unwrap();

        let chp = mods.join("LA Canyons - Highway Patrol Skins");
        std::fs::create_dir_all(
            chp.join("content")
                .join("cars")
                .join("ks_alfa_giulia_qv")
                .join("skins")
                .join("chp_118"),
        )
        .unwrap();
        std::fs::write(
            chp.join("content")
                .join("cars")
                .join("ks_alfa_giulia_qv")
                .join("skins")
                .join("chp_118")
                .join("skin.dds"),
            b"SKIN",
        )
        .unwrap();
        std::fs::write(chp.join("description.jsgme"), b"CHP Skins").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert_eq!(r.mods.len(), 1, "le circuit est trouve sous sa variante");
        assert!(
            !ac.join("MODS").exists(),
            "rien n'est pose dans le dossier de stockage de JSGME"
        );
        assert!(
            !ac.join("content").join("objects3D").exists(),
            "et le patch n'est pas pose non plus : c'est une variante que l'auteur propose, \
             pas un ajout du circuit — l'utilisateur tranchera"
        );

        // Il ne disparait pas pour autant : il attend une decision (§4.6ter),
        // avec le titre et l'explication que l'auteur a ecrits dans son
        // `description.jsgme`.
        //
        // **Une seule** variante attend, et c'est juste : la troisieme du lot
        // livre `content/cars/<voiture>/skins/<livree>`, une forme que l'app
        // sait lire sans rien demander — elle s'importe comme pack de skins,
        // comme n'importe quel pack. Ne mettre en attente que ce qu'on ne sait
        // pas classer est tout l'interet de la regle.
        assert_eq!(
            r.subs.len(),
            1,
            "les livrees CHP s'importent normalement : {:?}",
            r.subs
        );
        let waiting = crate::pending::list(&conn, &cfg).unwrap();
        assert_eq!(waiting.len(), 1, "seule l'option non classable attend : {waiting:?}");
        let patch = waiting
            .iter()
            .find(|w| w.rel_path.ends_with("Hide Pit Crew"))
            .expect("le patch attend");
        assert_eq!(patch.shape, crate::pending::SHAPE_JSGME);
        assert_eq!(patch.title.as_deref(), Some("Hide Pit Crew"));
        assert_eq!(patch.owner_id.as_deref(), Some("la_canyons"), "rattache au circuit");
        assert_eq!(
            patch.suggestion,
            crate::pending::ACTION_GAME,
            "il porte un arbre de jeu : la proposition est de l'installer"
        );

        // Installe sur demande : c'est la reponse de l'utilisateur qui autorise
        // a chercher la racine de jeu dans le dossier.
        crate::pending::resolve(&conn, &cfg, &patch.id, crate::pending::ACTION_GAME).unwrap();
        assert!(
            ac.join("content").join("objects3D").join("pitcrew.kn5").is_file(),
            "pose la ou l'auteur le voulait, une fois seulement que l'utilisateur l'a dit"
        );
        assert!(!ac.join("MODS").exists(), "et toujours rien dans le dossier JSGME");
        // Le descripteur de la variante accompagne le dossier sans en faire
        // partie : il ne mene nulle part dans le jeu, donc il n'est pas un ajout
        // au jeu — meme quand on vient de repondre « ajouter au jeu ».
        assert!(
            !crate::extras::dir(&library, OwnerKind::Track, "la_canyons")
                .join("description.jsgme")
                .exists(),
            "le description.jsgme n'atterrit pas dans les ajouts au jeu"
        );
        assert!(
            crate::resources::resources_dir(&library, ModKind::Track, "la_canyons")
                .join("description.jsgme")
                .is_file(),
            "il est range en ressources, ou son texte se lit"
        );
        assert!(
            crate::resources::resources_dir(&library, ModKind::Track, "la_canyons")
                .join("Install Guide.pdf")
                .is_file(),
            "la notice de racine reste une annexe du circuit"
        );

        // Bug reel : le dossier des livrees CHP **contient** des skins reconnus,
        // donc le balayage y descend au lieu de le ramasser en bloc, et son
        // `description.jsgme` en ressort seul. Il finissait liste comme ajout au
        // jeu du circuit, dans `MODS/` — un fichier annonce pose alors qu'il ne
        // l'est jamais. Un fichier qui n'ira pas dans le jeu n'est pas un ajout
        // au jeu : il part en ressources, avec son chemin d'archive.
        let stray = Path::new("MODS")
            .join("LA Canyons - Highway Patrol Skins")
            .join("description.jsgme");
        assert!(
            crate::resources::resources_dir(&library, ModKind::Track, "la_canyons")
                .join(&stray)
                .is_file(),
            "range en ressources, avec le chemin qui dit d'ou il vient"
        );
        assert!(
            !crate::extras::dir(&library, OwnerKind::Track, "la_canyons")
                .join(&stray)
                .exists(),
            "et plus dans les ajouts au jeu, ou il n'avait rien a faire"
        );
    }

    #[test]
    fn a_document_delivered_beside_an_app_becomes_its_resource() {
        // Bug reel (`_RSS_Settings`) : l'archive livre `apps/lua/RSS_Settings/`
        // et, a cote, son mode d'emploi. Les apps ne comptaient pas parmi les
        // proprietaires possibles d'un reste, donc le PDF devenait un « autre
        // mod » nomme `…rar__READ ME - RSS Settings Application.pdf` — dont le
        // contenu partait en ressources, laissant une entree sans dossier, et
        // « ouvrir le dossier » repondait « mod introuvable ».
        let base = crate::testutil::temp_dir("import-app-doc");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("apps").join("lua")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("_RSS_Settings");
        let app = src.join("apps").join("lua").join("RSS_Settings");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(app.join("RSS_Settings.lua"), b"-- app").unwrap();
        std::fs::write(src.join("READ ME - RSS Settings.pdf"), b"PDF").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert_eq!(r.apps.len(), 1, "l'app est reconnue");
        assert!(
            r.others.is_empty(),
            "plus d'entree « autre mod » nommee d'apres une notice"
        );
        assert!(
            crate::resources::resources_dir_for(&library, "apps", &["RSS_Settings"])
                .join("READ ME - RSS Settings.pdf")
                .is_file(),
            "la notice est rangee dans les ressources de l'app, la ou on ira la lire"
        );
    }

    #[test]
    fn offered_liveries_wait_for_the_user_then_land_as_a_layer() {
        // Cas reel (Ferrari F2002) : l'archive livre la voiture et, a cote,
        // `2K Skins/` et `No Dust Skins/` — des livrees de meilleure qualite
        // portant EXACTEMENT les noms de celles de la voiture. Importees comme
        // packs de skins, elles se rattachaient a des voitures nommees
        // « 2K Skins » et « No Dust Skins », qui n'existent pas : jamais
        // projetees, elles dormaient en bibliotheque pour toujours.
        //
        // Elles attendent desormais une decision, et « poser comme couche »
        // (§4.3) est la seule reponse non destructive : compose par-dessus la
        // version, qui n'est jamais touchee. Retirer la couche rend la voiture
        // d'origine.
        let base = crate::testutil::temp_dir("import-liveries");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("Ferrari F2002 V1.4");
        let car = src.join("content").join("cars");
        make_fake_car(&car, "ferrari_f2002");
        let livery = car.join("ferrari_f2002").join("skins").join("a_2002_michael");
        std::fs::create_dir_all(&livery).unwrap();
        std::fs::write(livery.join("skin.dds"), b"BASE").unwrap();

        let offered = src.join("2K Skins").join("skins").join("a_2002_michael");
        std::fs::create_dir_all(&offered).unwrap();
        std::fs::write(offered.join("skin.dds"), b"HD").unwrap();
        std::fs::write(src.join("2K Skins").join("READ ME.txt"), b"2K liveries").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert!(
            r.subs.is_empty(),
            "plus importe comme pack de skins d'une voiture qui n'existe pas : {:?}",
            r.subs
        );
        assert_eq!(r.pending, 1);

        let waiting = crate::pending::list(&conn, &cfg).unwrap();
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].shape, crate::pending::SHAPE_SKIN_VARIANT);
        assert_eq!(
            waiting[0].skin_target.as_deref(),
            Some("ferrari_f2002"),
            "reconnu par les noms de livrees qu'il recouvre, jamais par le nom du dossier"
        );
        assert_eq!(
            waiting[0].readme.as_deref(),
            Some("READ ME.txt"),
            "la notice est montree"
        );
        assert_eq!(waiting[0].suggestion, crate::pending::ACTION_LAYER);
        assert_eq!(
            std::fs::read(
                ac.join("content")
                    .join("cars")
                    .join("ferrari_f2002")
                    .join("skins")
                    .join("a_2002_michael")
                    .join("skin.dds")
            )
            .unwrap(),
            b"BASE",
            "rien n'a bouge tant que personne n'a tranche"
        );

        crate::pending::resolve(&conn, &cfg, &waiting[0].id, crate::pending::ACTION_LAYER).unwrap();
        assert_eq!(
            std::fs::read(
                ac.join("content")
                    .join("cars")
                    .join("ferrari_f2002")
                    .join("skins")
                    .join("a_2002_michael")
                    .join("skin.dds")
            )
            .unwrap(),
            b"HD",
            "la livree proposee recouvre celle du mod, par composition"
        );
        assert!(
            crate::resources::resources_dir(&library, ModKind::Car, "ferrari_f2002")
                .join("READ ME.txt")
                .is_file(),
            "la notice est rangee en ressources, pas composee dans la voiture"
        );
        assert!(
            crate::pending::list(&conn, &cfg).unwrap().is_empty(),
            "la question ne se repose pas"
        );
    }

    /// Rule (§4.6ter): a proposed folder answered once gets the same answer
    /// at the next import of the mod, even with different content, and the
    /// question is not asked again. Changing one's mind happens on the mod's
    /// page, and removing what the answer produced becomes the new answer.
    /// Real case: a car reimported asked again about its `Wallpapers/`, and
    /// "do not import" left the copy kept the first time in place.
    #[test]
    fn a_kept_folder_is_not_asked_about_twice() {
        let base = crate::testutil::temp_dir("import-kept-twice");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();
        let edition = |name: &str, wallpaper: &str| {
            let src = base.join(name);
            make_fake_car(&src.join("content").join("cars"), "vrc_car");
            let w = src.join("Wallpapers");
            std::fs::create_dir_all(&w).unwrap();
            std::fs::write(w.join(wallpaper), b"img").unwrap();
            src
        };
        let kept = crate::resources::resources_dir(&library, ModKind::Car, "vrc_car").join("Wallpapers");

        let r = import_folder_for_test(&conn, &cfg, &rules, &edition("VRC Car v1.0", "01.jpg"), true, &[]);
        assert_eq!(r.pending, 1, "asked the first time");
        let waiting = crate::pending::list(&conn, &cfg).unwrap();
        crate::pending::resolve(&conn, &cfg, &waiting[0].id, crate::pending::ACTION_RESOURCES).unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &edition("VRC Car v1.1", "02.jpg"), true, &[]);
        assert_eq!(r.pending, 0, "not asked again");
        assert_eq!(
            r.reapplied,
            vec![crate::pending::Reapplied {
                owner_id: "vrc_car".into(),
                name: "Wallpapers".into(),
                action: crate::pending::ACTION_RESOURCES.into(),
            }],
            "and the report says what was done"
        );
        assert!(crate::pending::list(&conn, &cfg).unwrap().is_empty());
        assert!(kept.join("02.jpg").is_file(), "the new edition is kept");
        assert!(!kept.join("01.jpg").exists(), "in place of the previous one");

        crate::pending::remove_kept_folder(&conn, &library, "cars", "vrc_car", "Wallpapers").unwrap();
        assert!(!kept.exists(), "removed from the mod's page");

        let r = import_folder_for_test(&conn, &cfg, &rules, &edition("VRC Car v1.2", "03.jpg"), true, &[]);
        assert_eq!(r.pending, 0, "still not asked");
        assert_eq!(
            r.reapplied[0].action,
            crate::pending::ACTION_DISCARD,
            "removing it was the answer"
        );
        assert!(!kept.exists(), "and it does not come back");
    }

    /// Rule (§4.6ter): a folder answered "add to the mod's folder" refills its
    /// layer at the next import instead of stacking a second one, and the
    /// layer keeps its on/off state. Removing the layer is the new answer.
    #[test]
    fn an_offered_variant_refills_its_layer_at_the_next_import() {
        let base = crate::testutil::temp_dir("import-variant-twice");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();
        let edition = |name: &str, hd: &[u8]| {
            let src = base.join(name);
            let car = src.join("content").join("cars");
            make_fake_car(&car, "ferrari_f2002");
            let livery = car.join("ferrari_f2002").join("skins").join("a_2002_michael");
            std::fs::create_dir_all(&livery).unwrap();
            std::fs::write(livery.join("skin.dds"), b"BASE").unwrap();
            let offered = src.join("2K Skins").join("skins").join("a_2002_michael");
            std::fs::create_dir_all(&offered).unwrap();
            std::fs::write(offered.join("skin.dds"), hd).unwrap();
            src
        };
        let layers = || crate::overlay::list_layers(&conn, "ferrari_f2002", crate::layers::HostKind::Car).unwrap();

        import_folder_for_test(&conn, &cfg, &rules, &edition("F2002 V1.4", b"HD1"), true, &[]);
        let waiting = crate::pending::list(&conn, &cfg).unwrap();
        crate::pending::resolve(&conn, &cfg, &waiting[0].id, crate::pending::ACTION_LAYER).unwrap();
        let first = layers();
        assert_eq!(first.len(), 1);
        crate::compose::set_layer_active(&conn, &cfg, &first[0].id, false).unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &edition("F2002 V1.5", b"HD2"), true, &[]);
        assert_eq!(r.pending, 0, "not asked again");
        let now = layers();
        assert_eq!(now.len(), 1, "one layer, not two");
        assert_eq!(now[0].id, first[0].id, "the same layer");
        assert!(!now[0].is_active, "still switched off, as the user left it");
        let dir = crate::libpath::resolve(Some(&library), &now[0].library_path).unwrap();
        assert_eq!(
            std::fs::read(dir.join("skins").join("a_2002_michael").join("skin.dds")).unwrap(),
            b"HD2",
            "with the new edition's content"
        );

        crate::compose::remove_layer(&conn, &cfg, &now[0].id).unwrap();
        let r = import_folder_for_test(&conn, &cfg, &rules, &edition("F2002 V1.6", b"HD3"), true, &[]);
        assert_eq!(
            r.reapplied[0].action,
            crate::pending::ACTION_DISCARD,
            "removing it was the answer"
        );
        assert!(layers().is_empty(), "and it does not come back");
    }

    #[test]
    fn the_vrc_archive_leaves_nothing_anonymous() {
        // L'archive VRC Pageau 9T8, dans sa forme réelle : deux voitures (la
        // standard et sa variante CSP) sous un emballage `AC Files/`, une font
        // partagée, deux notices et quatre dossiers proposés à la racine.
        //
        // Elle a révélé que le rattachement ne connaissait que deux règles —
        // l'id dans le chemin, ou la source ne livre qu'un mod — et qu'avec
        // deux voitures **plus rien** n'était rattaché. Tout partait en entrées
        // anonymes, y compris la font, qui aurait survécu à la suppression des
        // deux voitures.
        let base = crate::testutil::temp_dir("import-vrc");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("VRC_Pageau_9T8_V1.5");
        let game = src.join("AC Files");
        make_fake_car(&game.join("content").join("cars"), "vrc_pageau_98");
        make_fake_car(&game.join("content").join("cars"), "vrc_pageau_98_csp");
        let fonts = game.join("content").join("fonts");
        std::fs::create_dir_all(&fonts).unwrap();
        std::fs::write(fonts.join("vrc.txt"), b"FONT").unwrap();
        std::fs::write(src.join("MANUAL.pdf"), b"PDF").unwrap();
        std::fs::write(src.join("README.pdf"), b"PDF").unwrap();
        for (dir, file) in [
            ("Wallpapers", "01.jpg"),
            ("Templates", "body.psd"),
            ("Optional Textures", "GEN_MATES.dds"),
        ] {
            std::fs::create_dir_all(src.join(dir)).unwrap();
            std::fs::write(src.join(dir).join(file), b"x").unwrap();
        }

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert_eq!(r.mods.len(), 2, "les deux voitures sont reconnues");
        assert!(r.others.is_empty(), "plus aucune entrée anonyme : {:?}", r.others);

        let pack = crate::overlay::get_mod(&conn, "vrc_pageau_98")
            .unwrap()
            .unwrap()
            .source_pack
            .expect("les deux voitures partagent un pack");

        // La font atteint le jeu, et elle appartient au pack — donc elle en
        // partira avec sa dernière voiture, au lieu de rester orpheline.
        assert!(
            ac.join("content").join("fonts").join("vrc.txt").is_file(),
            "la font est posée"
        );
        assert!(
            crate::extras::dir(&library, OwnerKind::Pack, &pack)
                .join("content")
                .join("fonts")
                .join("vrc.txt")
                .is_file(),
            "et elle est rangée sous le pack"
        );

        // Les deux notices sont des ressources du pack, donc lisibles depuis la
        // fiche des **deux** voitures.
        let res = crate::resources::resources_dir_for(&library, "packs", &[pack.as_str()]);
        assert!(res.join("MANUAL.pdf").is_file() && res.join("README.pdf").is_file());

        // Les trois dossiers attendent une décision, avec un propriétaire —
        // c'est lui qui rend « Garder sans installer » possible, là où il n'y
        // avait que « Garder à part », qui ne servait à rien.
        let waiting = crate::pending::list(&conn, &cfg).unwrap();
        assert_eq!(waiting.len(), 3, "trois dossiers proposés : {waiting:?}");
        for w in &waiting {
            assert_eq!(
                w.owner_id.as_deref(),
                Some(pack.as_str()),
                "{} rattaché au pack",
                w.rel_path
            );
            assert!(
                w.actions.contains(&crate::pending::ACTION_RESOURCES.to_string()),
                "{} peut être gardé sans installer",
                w.rel_path
            );
            assert!(
                !w.actions.contains(&crate::pending::ACTION_LAYER.to_string()),
                "{} : on ne sait pas où ces fichiers vont dans le mod, on ne le propose pas",
                w.rel_path
            );
        }

        // Rangé en ressources du pack, un dossier proposé se lit lui aussi
        // depuis les deux fiches.
        let textures = waiting
            .iter()
            .find(|w| w.rel_path == "Optional Textures")
            .expect("les textures optionnelles attendent");
        crate::pending::resolve(&conn, &cfg, &textures.id, crate::pending::ACTION_RESOURCES).unwrap();
        assert!(res.join("Optional Textures").join("GEN_MATES.dds").is_file());
    }

    #[test]
    fn fonts_and_drivers_are_extras_like_the_rest() {
        // §4.5.3 : `content/fonts` et `content/driver` avaient leur propre
        // mécanisme — copie globale dans AC, jamais désactivée, écrasement par
        // défaut. Il était déjà court-circuité par le balayage des restes, et
        // contredisait la règle d'or n°5. Ils suivent désormais le sort commun :
        // suivis, et retirés avec le mod qui les a apportés.
        let base = crate::testutil::temp_dir("import-fonts");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        // Font déjà présente, que personne ne réclamera : ni touchée, ni retirée.
        let foreign = ac.join("content").join("fonts").join("kunos.txt");
        std::fs::create_dir_all(foreign.parent().unwrap()).unwrap();
        std::fs::write(&foreign, b"KUNOS").unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("FontPack");
        make_fake_car(&src.join("content").join("cars"), "font_car");
        for (rel, name, body) in [
            ("content/fonts", "rss-arial.txt", &b"MOD"[..]),
            ("content/driver", "rss_driver.kn5", &b"MOD"[..]),
            // Même nom que la font déjà là, et plus récente : la remplace,
            // après sauvegarde de l'originale (§4.5.4).
            ("content/fonts", "kunos.txt", &b"MOD"[..]),
        ] {
            let d = src.join(rel);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join(name), body).unwrap();
        }

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        // Le décompte est en **fichiers**, pas en dossiers : deux polices
        // (dont l'homonyme) plus le pilote. Compter les dossiers annonçait
        // « 2 » là où l'utilisateur en voyait trois dans son archive.
        assert_eq!(
            r.extras, 3,
            "les trois fichiers de fonts/ et driver/ rattachés à la voiture"
        );

        assert!(ac.join("content").join("fonts").join("rss-arial.txt").is_file());
        assert!(ac.join("content").join("driver").join("rss_driver.kn5").is_file());
        // La font homonyme est plus récente côté mod : elle prend la place,
        // mais l'originale est sauvegardée (§4.5.4), pas perdue.
        assert_eq!(std::fs::read(&foreign).unwrap(), b"MOD");
        assert!(
            crate::gamebackup::is_replaced(&conn, &foreign),
            "le remplacement est tracé, pas silencieux"
        );

        crate::maintenance::delete_broken(&conn, &cfg, "font_car").unwrap();
        assert!(
            !ac.join("content").join("fonts").join("rss-arial.txt").exists(),
            "l'ajout pur est retiré avec le mod qui l'a apporté"
        );
        assert!(!ac.join("content").join("driver").join("rss_driver.kn5").exists());
        assert_eq!(
            std::fs::read(&foreign).unwrap(),
            b"KUNOS",
            "et la font d'origine revient à la suppression du mod"
        );
    }

    #[test]
    fn leftovers_become_extras_of_the_mod_they_came_with() {
        // §4.5.3 : ce qu'une archive livre à côté du dossier du mod lui
        // appartient — configs CSP, shaders, pilote, textures d'équipe. Stocké
        // brut avec son chemin relatif à AC, posé à l'activation, et retiré
        // avec le mod. Avant, tout ça devenait des « autres mods » anonymes qui
        // survivaient à la suppression de la voiture.
        let base = crate::testutil::temp_dir("import-sat");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("RSS_Pack");
        make_fake_car(&src.join("content").join("cars"), "rss_test_v8");
        for (rel, name) in [
            ("extension/config/cars/rss/rss_test_v8", "car.ini"),
            ("system/shaders", "shader.fxo"),
            ("content/driver", "driver.kn5"),
        ] {
            let d = src.join(rel);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join(name), name.as_bytes()).unwrap();
        }

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert_eq!(r.mods.len(), 1, "la voiture est reconnue");
        assert_eq!(r.extras, 3, "les trois restes lui sont rattachés");
        assert!(r.others.is_empty(), "aucun « autre mod » anonyme créé");

        // Stockés bruts, chemin relatif à AC conservé.
        let sat = crate::extras::dir(&library, OwnerKind::Car, "rss_test_v8");
        for rel in [
            "extension/config/cars/rss/rss_test_v8/car.ini",
            "system/shaders/shader.fxo",
            "content/driver/driver.kn5",
        ] {
            let mut p = sat.clone();
            for seg in rel.split('/') {
                p = p.join(seg);
            }
            assert!(p.is_file(), "{rel} stocké en ajout au jeu");
        }

        // Posés dans AC dès l'import (activation par défaut, §4.2).
        assert!(ac.join("system").join("shaders").join("shader.fxo").is_file());
        assert!(ac.join("content").join("driver").join("driver.kn5").is_file());

        // Et retirés avec le mod — c'est tout l'intérêt du rattachement.
        crate::maintenance::delete_broken(&conn, &cfg, "rss_test_v8").unwrap();
        assert!(
            !ac.join("system").join("shaders").join("shader.fxo").exists(),
            "ajout retiré d'AC à la suppression du mod"
        );
        assert!(!ac.join("content").join("driver").join("driver.kn5").exists());
        assert!(!sat.exists(), "arbre des ajouts supprimé avec le mod");
        assert!(
            ac.join("content").is_dir(),
            "un dossier AC préexistant n'est jamais emporté"
        );
    }

    #[test]
    fn what_surrounds_several_cars_belongs_to_their_pack() {
        // Bug réel signalé sur l'archive VRC Pageau : elle livre **deux**
        // voitures (une variante CSP à côté de la standard), et le rattachement
        // ne connaissait que deux règles — l'id dans le chemin, ou l'archive
        // ne livre qu'un mod. Ni l'une ni l'autre ne s'applique ici, donc
        // **plus rien** n'était rattaché : les notices devenaient des « autres
        // mods » inertes, et `content/fonts` une entrée anonyme qui aurait
        // survécu à la suppression des deux voitures.
        //
        // C'était écrit comme un compromis (« le rattacher à tous dupliquerait
        // des arbres lourds »), c'était un trou : une voiture livrée avec sa
        // variante est la forme la plus banale qui soit. Le propriétaire de
        // dernier recours est le **pack** (§4.4) — ce qui ne duplique rien et
        // qui est de toute façon plus juste, le manuel d'un pack de vingt
        // voitures n'appartenant à aucune d'elles.
        let base = crate::testutil::temp_dir("import-leftover-ids");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("RSS_Pack.rar");
        make_fake_car(&src.join("content").join("cars"), "rss_test_a");
        make_fake_car(&src.join("content").join("cars"), "rss_test_b");
        for (rel, name) in [
            ("extension/config/shared", "shared.ini"),
            ("system/shaders", "shader.fxo"),
            ("content/texture/crew", "brand.dds"),
            ("content/driver", "driver.kn5"),
        ] {
            let d = src.join(rel);
            std::fs::create_dir_all(&d).unwrap();
            std::fs::write(d.join(name), name.as_bytes()).unwrap();
        }

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert_eq!(r.mods.len(), 2, "les deux voitures sont reconnues");
        assert_eq!(r.extras, 4, "les quatre restes appartiennent au pack");
        assert!(r.others.is_empty(), "plus aucune entrée anonyme : {:?}", r.others);

        let pack = crate::overlay::get_mod(&conn, "rss_test_a")
            .unwrap()
            .unwrap()
            .source_pack
            .expect("les deux voitures partagent un pack");
        let sat = crate::extras::dir(&library, OwnerKind::Pack, &pack);
        for rel in [
            "extension/config/shared/shared.ini",
            "system/shaders/shader.fxo",
            "content/texture/crew/brand.dds",
            "content/driver/driver.kn5",
        ] {
            let mut stored = sat.clone();
            let mut posed = ac.clone();
            for seg in rel.split('/') {
                stored = stored.join(seg);
                posed = posed.join(seg);
            }
            assert!(stored.is_file(), "{rel} rangé sous le pack");
            assert!(posed.is_file(), "{rel} posé dans le jeu, les voitures étant actives");
        }

        // Et ça vit et meurt avec le pack : tant qu'une voiture reste, les
        // ajouts restent ; la dernière partie, ils partent avec elle.
        crate::maintenance::delete_broken(&conn, &cfg, "rss_test_a").unwrap();
        assert!(
            ac.join("system").join("shaders").join("shader.fxo").is_file(),
            "une voiture supprimée n'emporte pas ce dont l'autre dépend encore"
        );
        crate::maintenance::delete_broken(&conn, &cfg, "rss_test_b").unwrap();
        assert!(
            !ac.join("system").join("shaders").join("shader.fxo").exists(),
            "la dernière voiture du pack emporte ce que le pack avait posé"
        );
        assert!(
            !crate::extras::dir(&library, OwnerKind::Pack, &pack).exists(),
            "et son arbre de bibliothèque part aussi"
        );
    }

    #[test]
    fn leftover_keeps_its_path_relative_to_the_archive_root() {
        // Bug réel : l'emballage d'un reste ne conservait que son nom de
        // fichier, or la pose rejoue le chemin depuis la racine d'AC.
        // `content/driver` atterrissait donc à `AC\driver` au lieu d'
        // `AC\content\driver` — hors de portée du jeu.
        let base = crate::testutil::temp_dir("import-leftover-relpath");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("WithDriver");
        make_fake_car(&src.join("content").join("cars"), "some_car");
        let d = src.join("content").join("driver");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("pro.kn5"), b"driver-model").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert_eq!(r.extras, 1, "le dossier driver/ est rattaché à la voiture");

        let stored = crate::extras::dir(&library, OwnerKind::Car, "some_car")
            .join("content")
            .join("driver")
            .join("pro.kn5");
        assert!(stored.is_file(), "chemin relatif conservé en bibliothèque: {stored:?}");

        assert!(
            ac.join("content").join("driver").join("pro.kn5").is_file(),
            "posé sous content/driver, là où AC le lit"
        );
        assert!(
            !ac.join("driver").exists(),
            "jamais à la racine d'AC (le bug d'origine)"
        );
    }

    #[test]
    fn guesses_and_refusals_leave_a_readable_trace() {
        // §4.6 — l'app tranche seule tout ce qui est déterminable, mais une
        // décision fausse et **silencieuse** est ce qui a coûté le plus cher :
        // un pilote posé au mauvais endroit et un dossier d'emballage déversé à
        // la racine du jeu sont restés invisibles jusqu'à ce qu'on lise le
        // disque à la main. Ce test vérifie qu'on peut relire, longtemps après,
        // ce que l'import a décidé.
        let base = crate::testutil::temp_dir("import-journal");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        // Une voiture, un `driver/` livré à nu (deviné), un fichier isolé qui
        // ne désigne aucun chemin de jeu (refusé), et un dossier d'emballage
        // (mis en attente, §4.6ter — on ne refuse plus en silence, on demande).
        let src = base.join("SomePack");
        make_fake_car(&src.join("content").join("cars"), "some_car");
        let d = src.join("driver");
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("pro.kn5"), b"driver-model").unwrap();
        std::fs::write(src.join("notes.dat"), b"stray").unwrap();
        let wrap = src.join("Optional - No ambient sounds");
        std::fs::create_dir_all(&wrap).unwrap();
        std::fs::write(wrap.join("quiet.bank"), b"silence").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);

        let log = crate::overlay::decisions_for_mod(&conn, "some_car").unwrap();
        let normalized = log
            .iter()
            .find(|d| d.kind == "pathNormalized")
            .expect("le chemin deviné est journalisé");
        assert_eq!(normalized.subject, "driver", "ce qu'il y avait dans l'archive");
        assert_eq!(
            normalized.detail.as_deref(),
            Some("content\\driver"),
            "et ce qu'on en a fait"
        );

        let refused = log
            .iter()
            .find(|d| d.kind == "pathRefused")
            .expect("le refus est journalisé, pas seulement appliqué");
        assert_eq!(refused.subject, "notes.dat");

        // Le dossier d'emballage, lui, ne se refuse plus en silence : il attend
        // que l'utilisateur dise quoi en faire, et rien de lui n'est dans AC.
        assert_eq!(r.pending, 1, "un dossier mis en attente");
        let waiting = crate::pending::list(&conn, &cfg).unwrap();
        assert_eq!(waiting.len(), 1);
        assert_eq!(waiting[0].rel_path, "Optional - No ambient sounds");
        assert!(
            !ac.join("Optional - No ambient sounds").exists(),
            "rien n'entre dans le jeu tant que personne n'a tranché"
        );

        // Et la décision décrit bien le dernier import : réimporter efface
        // l'explication de celui d'avant plutôt que de l'empiler.
        let r2 = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r2.error.is_none(), "erreur inattendue: {:?}", r2.error);
        let log2 = crate::overlay::decisions_for_mod(&conn, "some_car").unwrap();
        assert_eq!(
            log2.iter().filter(|d| d.kind == "pathNormalized").count(),
            1,
            "une seule ligne après réimport, pas deux : {log2:?}"
        );
    }

    #[test]
    fn nested_zip_next_to_app_is_extracted_and_imported_as_other_mod() {
        // Bug réel (CMRT_Complete_hud) : un zip séparé à la racine du mod,
        // sibling du dossier `apps/`, qui vise `content/gui/...` etc. N'était
        // jamais scanné (modscan ne descend jamais dans un fichier) ni perdu
        // via le fallback « autre mod » (qui ne se déclenchait pas puisque
        // l'app, elle, était bien reconnue) — silencieusement jeté au
        // nettoyage du dossier temporaire.
        let Some(sevenzip) = crate::detect::find_7zip() else {
            eprintln!("7-Zip introuvable — test ignoré");
            return;
        };

        let base = crate::testutil::temp_dir("import-nested-zip");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("extension").join("config")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            sevenzip_exe: Some(sevenzip.clone()),
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("CMRT_HUD");
        let app = src.join("apps").join("lua").join("CMRT_HUD");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(app.join("CMRT_HUD.lua"), b"-- hud").unwrap();

        // Contenu du zip imbriqué : sa racine contient directement `extension/`,
        // comme une vraie install AC (le zip "flag/fuel/starting lights" de CMRT
        // vise réellement `content/gui/...`, ici simplifié en `extension/...`).
        let nested_src = base.join("nested_src");
        let nested_leaf = nested_src.join("extension").join("config").join("new_hud_tweak");
        std::fs::create_dir_all(&nested_leaf).unwrap();
        std::fs::write(nested_leaf.join("settings.ini"), b"x").unwrap();
        let nested_zip = src.join("CMRT_flag_fuel_and_starting_lights_replacement.zip");
        zip_dir(&sevenzip, &nested_src, &nested_zip);

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert_eq!(r.apps.len(), 1, "l'app est bien reconnue");
        assert_eq!(
            r.others.len(),
            1,
            "le zip imbriqué doit être extrait et importé comme autre mod, pas perdu"
        );
        assert!(r.others[0]
            .id
            .contains("CMRT_flag_fuel_and_starting_lights_replacement"));
        assert!(
            crate::activation::is_junction(&ac.join("extension").join("config").join("new_hud_tweak")),
            "activé par défaut, chemin du zip imbriqué préservé"
        );
    }

    #[test]
    fn a_nested_zip_that_overwrites_the_base_game_waits_for_the_user() {
        // §4.6bis — cas réel CMRT_Complete_hud : à côté de l'app, un
        // `..._replacement.zip` qui neutralise les drapeaux et la jauge de
        // carburant du jeu de base. Aucun des deux défauts n'est sûr — l'
        // installer efface des fichiers vus dans **toutes** les sessions, ne pas
        // l'installer peut faire doublonner l'affichage du HUD — donc l'app ne
        // tranche pas : elle range et laisse inactif.
        let Some(sevenzip) = crate::detect::find_7zip() else {
            eprintln!("7-Zip introuvable — test ignoré");
            return;
        };

        let base = crate::testutil::temp_dir("import-optional-zip");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        // Fichier du jeu de base, tel que Kunos le livre.
        let flags = ac.join("content").join("gui").join("flags");
        std::fs::create_dir_all(&flags).unwrap();
        std::fs::write(flags.join("blackflag.png"), b"ORIGINAL-KUNOS").unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            sevenzip_exe: Some(sevenzip.clone()),
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("CMRT_HUD");
        let app = src.join("apps").join("lua").join("CMRT_HUD");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(app.join("CMRT_HUD.lua"), b"-- hud").unwrap();

        let nested_src = base.join("nested_src");
        let nested_flags = nested_src.join("content").join("gui").join("flags");
        std::fs::create_dir_all(&nested_flags).unwrap();
        std::fs::write(nested_flags.join("blackflag.png"), b"BLANK").unwrap();
        zip_dir(&sevenzip, &nested_src, &src.join("CMRT_flag_fuel_replacement.zip"));

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert_eq!(r.apps.len(), 1, "l'app, elle, s'installe sans rien demander");
        assert_eq!(r.others.len(), 1, "le zip est rangé, jamais perdu");
        assert!(r.others[0].optional, "signalé comme optionnel");
        assert_eq!(r.others[0].game_files_replaced, 1, "et chiffré : 1 fichier du jeu");
        assert_eq!(
            std::fs::read(flags.join("blackflag.png")).unwrap(),
            b"ORIGINAL-KUNOS",
            "le drapeau du jeu est intact tant que l'utilisateur n'a pas dit oui"
        );
    }

    #[test]
    fn a_nested_zip_carrying_the_mod_itself_installs_normally() {
        // L'autre moitié de la règle, et la raison pour laquelle « archive
        // imbriquée » ne suffit pas : beaucoup d'auteurs livrent une racine
        // réduite à un readme + une archive, et c'est le **mod principal** qui
        // est dedans. Rien d'optionnel là-dedans.
        let Some(sevenzip) = crate::detect::find_7zip() else {
            eprintln!("7-Zip introuvable — test ignoré");
            return;
        };

        let base = crate::testutil::temp_dir("import-nested-main");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            sevenzip_exe: Some(sevenzip.clone()),
            library_path: Some(library.clone()),
            ac_install_path: Some(ac.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("SomeCarRelease");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("readme.txt"), b"install the zip").unwrap();
        let nested_src = base.join("nested_car");
        make_fake_car(&nested_src, "nested_gt");
        zip_dir(&sevenzip, &nested_src, &src.join("nested_gt.zip"));

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert!(r.error.is_none(), "erreur inattendue: {:?}", r.error);
        assert_eq!(r.mods.len(), 1, "la voiture sort du zip et s'importe normalement");
        assert_eq!(r.mods[0].id_interne, "nested_gt");
        assert!(
            !r.others.iter().any(|o| o.optional),
            "rien d'optionnel : le zip portait le mod lui-même"
        );
    }

    #[test]
    fn folder_import_copy_and_move() {
        let base = crate::testutil::temp_dir("import");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        // Copie : la source est préservée.
        let src_copy = base.join("src_copy");
        make_fake_car(&src_copy, "copy_car");
        let r = import_folder_for_test(&conn, &cfg, &rules, &src_copy, true, &[]);
        assert_eq!(r.mods.len(), 1);
        assert_eq!(r.mods[0].outcome, "IMPORT");
        assert!(
            src_copy.join("copy_car").join("ui").join("ui_car.json").is_file(),
            "source préservée (copie)"
        );
        assert!(
            library.join("cars").join("copy_car").exists(),
            "rangé dans la bibliothèque"
        );

        // Déplacement : la source est retirée.
        let src_move = base.join("src_move");
        make_fake_car(&src_move, "move_car");
        let r2 = import_folder_for_test(&conn, &cfg, &rules, &src_move, false, &[]);
        assert_eq!(r2.mods.len(), 1);
        assert!(!src_move.join("move_car").exists(), "source retirée (déplacement)");
        assert!(
            library.join("cars").join("move_car").exists(),
            "rangé dans la bibliothèque"
        );
    }

    #[test]
    fn pack_source_on_multi_car_folder() {
        let base = crate::testutil::temp_dir("import");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        // Dossier « pack » contenant deux voitures.
        let pack = base.join("ferrari_pack");
        make_fake_car(&pack, "ferrari_a");
        make_fake_car(&pack, "ferrari_b");
        let r = import_folder_for_test(&conn, &cfg, &rules, &pack, true, &[]);
        assert_eq!(r.mods.len(), 2);
        // Les deux mods partagent la même source de pack (§4.4).
        for id in ["ferrari_a", "ferrari_b"] {
            let m = crate::overlay::get_mod(&conn, id).unwrap().unwrap();
            assert_eq!(
                m.source_pack.as_deref(),
                Some("ferrari_pack"),
                "{id} doit pointer le pack"
            );
        }

        // Un import mono-voiture ne crée pas de pack.
        let solo = base.join("solo");
        make_fake_car(&solo, "solo_car");
        import_folder_for_test(&conn, &cfg, &rules, &solo, true, &[]);
        let m = crate::overlay::get_mod(&conn, "solo_car").unwrap().unwrap();
        assert_eq!(m.source_pack, None, "mono-voiture → pas de pack");
    }

    #[test]
    fn published_at_estimated_on_import() {
        let base = crate::testutil::temp_dir("import");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("src_pub");
        make_fake_car(&src, "pub_car");
        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(r.mods.len(), 1);

        // Date de publication estimée (§7.1) depuis la date de modification des
        // fichiers, remontée à la fois sur la version et sur le mod (version active).
        let versions = crate::overlay::get_versions(&conn, "pub_car").unwrap();
        assert!(
            versions[0].published_at.is_some(),
            "date de publication absente sur la version"
        );
        let m = crate::overlay::get_mod(&conn, "pub_car").unwrap().unwrap();
        assert!(
            m.published_at.is_some(),
            "date de publication absente sur le mod (version active)"
        );
    }

    #[test]
    fn fuzzy_conflict_and_replace() {
        let Some(sevenzip) = crate::detect::find_7zip() else {
            return;
        };
        let base = crate::testutil::temp_dir("import");
        let rules = crate::rules::default_rules();

        // Deux voitures avec des id de dossier différents mais même brand+name.
        let zip_for = |id: &str| -> String {
            let src = base.join(format!("src_{id}"));
            std::fs::create_dir_all(&src).unwrap();
            make_fake_car(&src, id);
            let zip = base.join(format!("{id}.zip"));
            zip_dir(&sevenzip, &src, &zip);
            zip.to_string_lossy().into_owned()
        };
        let zip_a = zip_for("car_a");
        let zip_b = zip_for("car_b");

        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let db = crate::overlay::Db(std::sync::Mutex::new(
            crate::overlay::open(&base.join("overlay.sqlite")).unwrap(),
        ));
        let cfg = AppConfig {
            sevenzip_exe: Some(sevenzip),
            library_path: Some(library.clone()),
            ..Default::default()
        };

        // 1er : pas de conflit (rien d'existant).
        let r1 = import_archives(&ImportCtx::silent(), &db, &cfg, &rules, &[zip_a], &[]).unwrap();
        assert!(r1[0].mods[0].conflict.is_none());

        // 2e : conflit flou vers car_a.
        let r2 = import_archives(&ImportCtx::silent(), &db, &cfg, &rules, &[zip_b], &[]).unwrap();
        let conflict = r2[0].mods[0].conflict.as_ref().expect("conflit attendu");
        assert_eq!(conflict.existing_id, "car_a");

        // Résolution "replace" : car_a disparaît, seul car_b reste.
        let conn = db.0.lock().unwrap();
        resolve_conflict(&conn, &cfg, "car_b", "car_a", "replace").unwrap();
        let mods = crate::overlay::list_mods(&conn).unwrap();
        assert_eq!(mods.len(), 1);
        assert_eq!(mods[0].id_interne, "car_b");
        assert!(!library.join("cars").join("car_a").exists(), "fichiers car_a supprimés");
    }

    #[test]
    fn resolve_conflict_replace_removes_hardlink_deployment_of_old_mod() {
        // §2 : si l'ancien mod (fuzzy conflict) était actif par hardlinks, la
        // résolution "replace" doit retirer son déploiement dans content/, pas
        // seulement ses fichiers de bibliothèque (sinon copie orpheline vivante).
        let base = crate::testutil::temp_dir("import");
        let ac = base.join("ac");
        let library = base.join("library");
        std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let now = chrono::Local::now().to_rfc3339();

        let old_dir = library.join("cars").join("car_a").join("v1");
        std::fs::create_dir_all(&old_dir).unwrap();
        std::fs::write(old_dir.join("f.txt"), "old").unwrap();
        crate::overlay::upsert_mod(&conn, "car_a", "Car", Some("B"), Some("Same"), "h", None, &now).unwrap();
        crate::overlay::insert_version(
            &conn,
            "v1",
            "car_a",
            Some("1.0"),
            None,
            &now,
            &old_dir.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        crate::overlay::set_active_version(&conn, "car_a", "v1").unwrap();
        crate::activation::activate(&conn, &cfg, "car_a", None).unwrap();
        let link = ac.join("content").join("cars").join("car_a");
        assert!(
            crate::deploy::is_deployed(&link),
            "précondition : car_a actif par hardlinks"
        );

        // "car_b" existe juste en overlay (le conflit ne dépend que de l'id passé).
        crate::overlay::upsert_mod(&conn, "car_b", "Car", Some("B"), Some("Same"), "h2", None, &now).unwrap();

        resolve_conflict(&conn, &cfg, "car_b", "car_a", "replace").unwrap();

        assert!(
            !link.exists(),
            "déploiement content/ de l'ancien mod retiré, pas laissé orphelin"
        );
    }

    #[test]
    fn keep_source_archive_pref_off_leaves_kept_path_empty() {
        // §10/§11 : réglage désactivé par défaut — aucune copie, aucun chemin
        // enregistré (comportement historique, pas d'espace disque en plus).
        let base = crate::testutil::temp_dir("import");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("src");
        make_fake_car(&src, "nokeep_car");
        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(r.mods[0].outcome, "IMPORT");

        let versions = crate::overlay::get_versions(&conn, "nokeep_car").unwrap();
        assert!(versions[0].kept_archive_path.is_none());
        assert!(!library.join("_source_archives").exists());
    }

    #[test]
    fn keep_source_archive_pref_on_copies_folder_and_records_path() {
        // §10/§11 : réglage activé — le dossier source est copié à part dans la
        // bibliothèque et son chemin enregistré sur la version, pour permettre
        // plus tard « Réinstaller depuis l'archive source » (maintenance.rs).
        let base = crate::testutil::temp_dir("import");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let mut cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        cfg.prefs.keep_source_archive = true;
        let rules = crate::rules::default_rules();

        let src = base.join("src");
        make_fake_car(&src, "keep_car");
        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(r.mods[0].outcome, "IMPORT");

        let versions = crate::overlay::get_versions(&conn, "keep_car").unwrap();
        let kept = versions[0]
            .kept_archive_path
            .as_ref()
            .expect("archive source conservée");
        let kept_path = library.join(kept);
        // La copie porte sur `dir` (le dossier passé à l'import, ici `src`, qui
        // peut contenir plusieurs mods) — le mod retrouvé est donc un niveau
        // plus bas, comme au premier import (même logique de descente).
        assert!(kept_path.is_dir(), "dossier source copié tel quel");
        assert!(kept_path.join("keep_car").join("ui").join("ui_car.json").is_file());
        assert!(
            kept_path.starts_with(&library),
            "copie rangée dans la bibliothèque, pas ailleurs"
        );
        // Source d'origine toujours présente : `copy=true` préserve la source.
        assert!(
            src.join("keep_car").join("model.kn5").is_file(),
            "source d'origine intacte (copie)"
        );
    }

    /// Règle (§10/§11) : une copie de source qu'aucune version ne réclame est
    /// retirée. `keep_source` copie avant de savoir si la copie servira — un
    /// import de dossier en mode déplacement consomme sa source pendant le
    /// rangement, il n'y a pas d'autre ordre possible. Sans ce nettoyage,
    /// réimporter la même archive de 2 Go en laissait 2 Go de plus à chaque
    /// fois, sans que rien ne les référence.
    #[test]
    fn duplicate_import_leaves_no_orphan_source_copy() {
        let base = crate::testutil::temp_dir("import");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let mut cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        cfg.prefs.keep_source_archive = true;
        let rules = crate::rules::default_rules();

        let src = base.join("src");
        make_fake_car(&src, "dup_car");
        let first = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(first.mods[0].outcome, "IMPORT");
        let kept = crate::overlay::get_versions(&conn, "dup_car").unwrap()[0]
            .kept_archive_path
            .clone()
            .expect("archive source conservée au premier import");

        // Même source à l'identique : doublon, aucune version stockée.
        let second = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(second.mods[0].outcome, "DUPLICATE");

        let copies: Vec<_> = std::fs::read_dir(library.join("_source_archives"))
            .unwrap()
            .flatten()
            .collect();
        assert_eq!(copies.len(), 1, "la copie du doublon a été retirée");
        assert!(
            library.join(&kept).exists(),
            "celle du premier import, elle, est toujours là"
        );
    }

    /// Règle (§7.3/§10) : une archive dont rien n'est reconnu devient un « autre
    /// mod », qui ne stocke aucune version — sa copie de source n'a donc rien à
    /// faire dans `_source_archives/`.
    #[test]
    fn unrecognized_content_leaves_no_orphan_source_copy() {
        let base = crate::testutil::temp_dir("import");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let mut cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        cfg.prefs.keep_source_archive = true;
        let rules = crate::rules::default_rules();

        let src = base.join("MysteryPack");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(src.join("readme.txt"), b"rien de reconnaissable").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(r.others.len(), 1, "rangé en « autre mod », jamais perdu");
        let archives = library.join("_source_archives");
        assert!(
            !archives.exists() || std::fs::read_dir(&archives).unwrap().next().is_none(),
            "aucune copie de source laissée derrière"
        );
    }

    /// Circuit synthétique <root>/<id> à plusieurs layouts, avec sa géométrie.
    fn make_track_with_layouts(root: &Path, id: &str, layouts: &[&str], geometry: bool) {
        let base = root.join(id);
        for l in layouts {
            let ui = base.join("ui").join(l);
            std::fs::create_dir_all(&ui).unwrap();
            std::fs::write(
                ui.join("ui_track.json"),
                format!(r#"{{"name":"Santa Monica -- {l}","tags":["road"],"version":"0.2"}}"#),
            )
            .unwrap();
            std::fs::write(ui.join("preview.png"), b"PREVIEW").unwrap();
        }
        if geometry {
            std::fs::write(base.join("model.kn5"), b"FAKE_KN5_DATA").unwrap();
        }
    }

    #[test]
    fn a_layer_folder_named_after_its_author_lands_on_its_track() {
        // Règle (§4.3bis) : un dossier sans géométrie ne peut pas être chargé
        // par le jeu — c'est une couche, quel que soit le nom qu'on lui a donné.
        // Bug réel `Mike08_santamonica01`, une refonte visuelle de Santa Monica
        // Mountains : nommée d'après son auteur, elle devenait un circuit à part
        // entière, sans que rien ne soit demandé, parce que l'identité d'un mod
        // se réduisait au nom de son dossier.
        let base = crate::testutil::temp_dir("import-fragment");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src1 = base.join("src1");
        make_track_with_layouts(&src1, "santa_monica_mtns", &["a_stuntRace", "c_stuntFreeroam"], true);
        let r1 = import_folder_for_test(&conn, &cfg, &rules, &src1, true, &[]);
        assert_eq!(r1.mods[0].outcome, "IMPORT", "le circuit de base s'importe normalement");

        // La couche : mêmes layouts, aucune géométrie, un nom qui ne dit rien.
        let src2 = base.join("src2");
        make_track_with_layouts(
            &src2,
            "Mike08_santamonica01",
            &["a_stuntRace", "c_stuntFreeroam"],
            false,
        );
        std::fs::create_dir_all(src2.join("Mike08_santamonica01").join("extension")).unwrap();
        std::fs::write(
            src2.join("Mike08_santamonica01")
                .join("extension")
                .join("ext_config.ini"),
            b"[PURE]",
        )
        .unwrap();

        let r2 = import_folder_for_test(&conn, &cfg, &rules, &src2, true, &[]);
        assert_eq!(r2.mods.len(), 1, "un seul contenu rangé");
        assert_eq!(r2.mods[0].outcome, "EXTENSION", "couche, pas circuit de plus");
        assert_eq!(
            r2.mods[0].id_interne, "santa_monica_mtns",
            "rattachée au circuit qu'elle complète"
        );
        assert_eq!(
            r2.mods[0].source_name.as_deref(),
            Some("Mike08_santamonica01"),
            "le rapport doit dire CE QUI a été rangé, pas seulement où"
        );
        assert!(r2.mods[0].fragment, "signalée comme couche déguisée en mod");
        assert_eq!(
            crate::overlay::list_layers(&conn, "santa_monica_mtns", crate::layers::HostKind::Track)
                .unwrap()
                .len(),
            1,
            "une couche posée sur la base"
        );
        assert!(
            crate::overlay::get_mod(&conn, "Mike08_santamonica01")
                .unwrap()
                .is_none(),
            "aucun circuit fantôme créé"
        );
    }

    // Rule (§4.3bis): a folder without `ui/` named after a known track is a
    // layer of that track — never an "other mod", never an update.
    // Real case: "Monaco 1966 (Reboot Team) new AI + background fix", a
    // `monaco_1966/` holding only `background.kn5`, `models.ini`, `ai/`,
    // `data/` and `extension/`. With no `ui_track.json` the scan saw no track
    // at all, and each file became an "other mod" of its own.
    #[test]
    fn a_patch_without_ui_named_after_a_track_lands_as_its_layer() {
        let base = crate::testutil::temp_dir("import-uiless-patch");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src1 = base.join("src1");
        make_track_with_layouts(&src1, "monaco_1966", &["gp"], true);
        let track = src1.join("monaco_1966");
        std::fs::write(track.join("models.ini"), b"[MODEL_0]\nFILE=model.kn5").unwrap();
        std::fs::create_dir_all(track.join("ai")).unwrap();
        std::fs::write(track.join("ai").join("fast_lane.ai"), b"OLD").unwrap();
        let r1 = import_folder_for_test(&conn, &cfg, &rules, &src1, true, &[]);
        assert_eq!(r1.mods[0].outcome, "IMPORT", "the base track imports normally");

        // The patch: mostly files the track already has, which the file counts
        // alone would read as an update.
        let src2 = base.join("src2");
        let patch = src2.join("monaco_1966");
        std::fs::create_dir_all(patch.join("ai")).unwrap();
        std::fs::create_dir_all(patch.join("extension")).unwrap();
        std::fs::write(patch.join("background.kn5"), b"NEW_BG").unwrap();
        std::fs::write(
            patch.join("models.ini"),
            b"[MODEL_0]\nFILE=model.kn5\n[MODEL_1]\nFILE=background.kn5",
        )
        .unwrap();
        std::fs::write(patch.join("ai").join("fast_lane.ai"), b"NEW").unwrap();
        std::fs::write(patch.join("extension").join("ext_config.ini"), b"[BASIC]").unwrap();

        let r2 = import_folder_for_test(&conn, &cfg, &rules, &src2, true, &[]);
        assert!(r2.others.is_empty(), "no file filed as an other mod");
        assert_eq!(r2.mods.len(), 1, "one content filed");
        assert_eq!(r2.mods[0].outcome, "EXTENSION", "a layer, not an update");
        assert_eq!(r2.mods[0].id_interne, "monaco_1966", "on the track it is named after");
        assert_eq!(
            crate::overlay::list_layers(&conn, "monaco_1966", crate::layers::HostKind::Track)
                .unwrap()
                .len(),
            1,
            "one layer on the track"
        );
    }

    /// A track `<root>/<id>` with one layout and the given kn5 at its root,
    /// plus a `models_<layout>.ini` loading `loads`.
    fn make_track_loading(root: &Path, id: &str, layout: &str, ships: &[&str], loads: &[&str]) {
        make_track_with_layouts(root, id, &[layout], false);
        let dir = root.join(id);
        for kn5 in ships {
            std::fs::write(dir.join(kn5), b"FAKE_KN5_DATA").unwrap();
        }
        let ini: String = loads
            .iter()
            .enumerate()
            .map(|(i, f)| format!("[MODEL_{i}]\nFILE={f}\nPOSITION=0,0,0\n\n"))
            .collect();
        std::fs::write(dir.join(format!("models_{layout}.ini")), ini).unwrap();
    }

    #[test]
    fn a_track_that_loads_another_tracks_models_lands_on_it_as_a_layer() {
        // Rule (§4.3bis): a track whose models ini lean on the kn5 of another
        // track cannot be driven alone, even though it ships kn5 of its own.
        // Real bug: `grandvalleyspeedway2010.rar`, 2010 layouts meant to be
        // extracted into `grand_valley_speedway_LL`. Its own main kn5 got it
        // past the geometry gate, it became a track of its own — offered only
        // "keep both" or "replace" against the base — and CSP refused to load
        // it, ten kn5 of the base track being "damaged or empty".
        let base = crate::testutil::temp_dir("import-borrowed-models");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let shared = ["cubes_normal.kn5", "full layout.kn5", "señales y cajones normales.kn5"];
        let mut host_ships = vec!["grand_valley_speedway_LL.kn5"];
        host_ships.extend(shared);
        let src1 = base.join("src1");
        make_track_loading(
            &src1,
            "grand_valley_speedway_LL",
            "full_layout",
            &host_ships,
            &host_ships,
        );
        let r1 = import_folder_for_test(&conn, &cfg, &rules, &src1, true, &[]);
        assert_eq!(r1.mods[0].outcome, "IMPORT", "the base track imports normally");

        let mut loads = vec!["grand_valley_speedway_LL_2010.kn5"];
        loads.extend(shared);
        let src2 = base.join("src2");
        make_track_loading(
            &src2,
            "grandvalleyspeedway2010",
            "full_layout_2010",
            &["grand_valley_speedway_LL_2010.kn5"],
            &loads,
        );
        let r2 = import_folder_for_test(&conn, &cfg, &rules, &src2, true, &[]);
        assert_eq!(r2.mods.len(), 1, "one content filed");
        assert_eq!(r2.mods[0].outcome, "EXTENSION", "a layer, not one more track");
        assert_eq!(
            r2.mods[0].id_interne, "grand_valley_speedway_LL",
            "attached to the track whose models it loads"
        );
        assert!(r2.mods[0].conflict.is_none(), "no keep-both/replace question");
        assert!(r2.mods[0].fragment, "reported as a layer disguised as a mod");
        assert!(
            crate::overlay::get_mod(&conn, "grandvalleyspeedway2010")
                .unwrap()
                .is_none(),
            "no phantom track created"
        );
    }

    #[test]
    fn a_complete_track_with_a_stale_model_line_stays_a_track() {
        // Rule (§4.3bis): a models ini naming a kn5 the track does not ship is
        // common in complete tracks — AC skips it. Measured: `nurburgring1967`
        // names a `bal_cocacola.kn5` that only `willow_springs` owns; it must
        // not become a layer of it. Below the threshold, nothing is borrowed.
        let base = crate::testutil::temp_dir("import-stale-model");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src1 = base.join("src1");
        let lender = ["willow.kn5", "bal_cocacola.kn5", "11.kn5"];
        make_track_loading(&src1, "willow_springs", "big", &lender, &lender);
        import_folder_for_test(&conn, &cfg, &rules, &src1, true, &[]);

        let src2 = base.join("src2");
        make_track_loading(
            &src2,
            "nurburgring1967",
            "nordschleife",
            &["nordschleife.kn5"],
            &["nordschleife.kn5", "bal_cocacola.kn5", "11.kn5"],
        );
        let r2 = import_folder_for_test(&conn, &cfg, &rules, &src2, true, &[]);
        assert_eq!(r2.mods[0].outcome, "IMPORT", "a complete track stays a track");
        assert_eq!(r2.mods[0].id_interne, "nurburgring1967");
    }

    #[test]
    fn a_fragment_whose_track_is_absent_is_never_imported_silently() {
        // Règle (§4.3bis) : hôte absent = rien n'est écrit et on demande. Poser
        // le fragment comme un mod donnerait l'entrée injouable qu'on cherche
        // justement à éviter ; le jeter perdrait ce que l'utilisateur a
        // téléchargé. Les deux issues sont à lui.
        let base = crate::testutil::temp_dir("import-fragment-absent");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("src");
        make_track_with_layouts(&src, "Mike08_santamonica01", &["a_stuntRace"], false);
        // Le vao-patch nomme le modèle qu'il retouche : c'est ce qui permet de
        // dire QUOI attendre, alors que le circuit n'est pas là.
        std::fs::write(
            src.join("Mike08_santamonica01").join("santa_monica_mtns.vao-patch"),
            b"VAO",
        )
        .unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(r.mods[0].outcome, "HOST_MISSING", "on demande avant d'écrire");
        assert_eq!(
            r.mods[0].host_id.as_deref(),
            Some("santa_monica_mtns"),
            "le circuit attendu est nommé"
        );
        assert!(
            crate::overlay::get_mod(&conn, "Mike08_santamonica01")
                .unwrap()
                .is_none(),
            "rien écrit tant que l'utilisateur n'a pas tranché"
        );

        // « Garder pour plus tard » : rangé sous l'id attendu, rien dans le jeu.
        let decisions = vec![ImportDecision {
            id: "Mike08_santamonica01".into(),
            decision: "park".into(),
        }];
        let r2 = import_folder_for_test(&conn, &cfg, &rules, &src, true, &decisions);
        assert_eq!(r2.mods[0].outcome, "PARKED", "gardé de côté");
        let layers = crate::overlay::list_layers(&conn, "santa_monica_mtns", crate::layers::HostKind::Track).unwrap();
        assert_eq!(layers.len(), 1, "la couche attend son circuit sous son id");
        assert!(
            crate::overlay::get_mod(&conn, "santa_monica_mtns").unwrap().is_none(),
            "aucun circuit inventé pour porter la couche"
        );
    }

    #[test]
    fn a_fragment_nobody_claims_asks_then_lands_as_a_mod_when_told_to() {
        // Rule (§4.3bis): a folder without geometry, which neither a known
        // track nor its own files name a host for, cannot be parked anywhere.
        // A single import asks and writes nothing; told "standalone", it is
        // imported as a mod — the old behaviour, chosen this time — and the
        // report still says it is a fragment, the one outcome where the entry
        // may not load in game.
        let base = crate::testutil::temp_dir("import-fragment-unknown");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("src");
        make_track_with_layouts(&src, "lonely_reskin", &["a_layout"], false);

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(r.mods[0].outcome, "HOST_UNKNOWN", "asked before anything is written");
        assert!(r.mods[0].fragment, "reported as a fragment");
        assert!(
            crate::overlay::get_mod(&conn, "lonely_reskin").unwrap().is_none(),
            "nothing written while the user has not decided"
        );

        let decisions = vec![ImportDecision {
            id: "lonely_reskin".into(),
            decision: "standalone".into(),
        }];
        let r2 = import_folder_for_test(&conn, &cfg, &rules, &src, true, &decisions);
        assert_eq!(r2.mods[0].outcome, "IMPORT", "imported as a mod of its own");
        assert!(r2.mods[0].fragment, "still flagged: it may not load in game");
        assert!(
            crate::overlay::get_mod(&conn, "lonely_reskin").unwrap().is_some(),
            "the entry exists"
        );
    }

    #[test]
    fn an_update_files_a_new_version_makes_it_active_and_says_so() {
        // Rule (§4.4, §10): content that overwrites most of an existing mod is
        // an update — a new version next to the old one, the new one active,
        // and a history line naming the version it brought. Characterises the
        // end of `process_found`, which no other test reads past its outcome.
        let base = crate::testutil::temp_dir("import-update");
        let library = base.join("library");
        std::fs::create_dir_all(&library).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        let src = base.join("src");
        make_fake_car(&src, "upd_car");
        let r1 = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(r1.mods[0].outcome, "IMPORT");
        let first = crate::overlay::active_version_id(&conn, "upd_car").unwrap();

        // Every file rewritten, and a new version label: an update by any count.
        std::fs::write(
            src.join("upd_car").join("ui").join("ui_car.json"),
            r#"{"name":"My Test Car","brand":"TestBrand","tags":["gt3"],"class":"race","year":2020,"version":"2.0","author":"Tester"}"#,
        )
        .unwrap();
        std::fs::write(src.join("upd_car").join("model.kn5"), b"A_DIFFERENT_MODEL").unwrap();
        let r2 = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(r2.mods[0].outcome, "UPDATE_REPLACE");
        assert_eq!(r2.mods[0].version_label.as_deref(), Some("2.0"));

        let versions = crate::overlay::get_versions(&conn, "upd_car").unwrap();
        assert_eq!(versions.len(), 2, "the old version is kept next to the new one");
        let active = crate::overlay::active_version_id(&conn, "upd_car").unwrap();
        assert_ne!(active, first, "the new version is the active one");
        let active_row = versions.iter().find(|v| Some(&v.id) == active.as_ref()).unwrap();
        assert_eq!(
            active_row.version_label.as_deref(),
            Some("2.0"),
            "active = what was just filed"
        );

        let history = crate::overlay::get_history(&conn, "upd_car").unwrap();
        assert_eq!(history[0].event, "UPDATE_REPLACE", "the latest line is the update");
        let details: serde_json::Value = serde_json::from_str(&history[0].details).unwrap();
        assert_eq!(
            details["key"], "updated",
            "localised on the front through history.updated"
        );
        assert_eq!(details["version"], "2.0", "names the version it brought");
    }

    #[test]
    fn the_extraction_folder_never_becomes_an_identity() {
        // Règle : 7-Zip extrait à plat dans le dossier de travail, donc une
        // archive dont le contenu est à la racine fait de CE dossier le dossier
        // du mod. Son nom est un uuid : il ne désigne rien, et il change à
        // chaque extraction — donc il ne peut être ni une identité ni une clé
        // de reprise. Bug réel : une couche rangée sous
        // « pitbox-import-4df3c112-… » dans « Couches & extensions ».
        let staging = Path::new(r"C:\Temp\pitbox-import-4df3c112-8c51-477b-b612-9726ec196631");
        assert_eq!(
            incoming_name(staging, "Mike08_santamonica01.rar"),
            "Mike08_santamonica01",
            "repli sur le nom de l'archive, sans son extension"
        );
        // Une source qui n'est pas une archive garde son nom entier : le point
        // peut faire partie du nom d'un dossier (« Track v1.2 »).
        assert_eq!(
            incoming_name(staging, "Track v1.2"),
            "Track v1.2",
            "seules les extensions d'archive reconnues sont retirées"
        );
        // Un vrai dossier de mod n'est jamais touché.
        assert_eq!(
            incoming_name(Path::new(r"C:\Temp\wrap\ks_nordschleife"), "pack.zip"),
            "ks_nordschleife",
            "le nom du dossier reste l'identité quand il en est une"
        );
    }

    #[test]
    fn files_aimed_inside_an_app_become_one_layer_of_that_app() {
        // Règle (§8.4) : des fichiers posés DANS le dossier d'une app sont
        // une couche de cette app, pas des ajouts au jeu du mod qui les livre.
        // Cas réel : le circuit `pk_gunma_cycle_sports_center` livre neuf
        // fichiers de caméras pour CamTool 2. Rangés en ajouts au jeu, ils
        // créaient `apps/python/CamTool_2/` en VRAI dossier — ce qui bloquait
        // définitivement l'installation de CamTool ensuite (§8.2).
        //
        // Et **une seule** couche, pas une par fichier.
        let base = crate::testutil::temp_dir("app-layer-import");
        let library = base.join("library");
        let ac = base.join("ac");
        std::fs::create_dir_all(&library).unwrap();
        std::fs::create_dir_all(&ac).unwrap();
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig {
            ac_install_path: Some(ac.clone()),
            library_path: Some(library.clone()),
            ..Default::default()
        };
        let rules = crate::rules::default_rules();

        // Un circuit, et à côté de lui les caméras destinées à CamTool.
        let src = base.join("src");
        make_fake_track(&src.join("content").join("tracks"), "gunma");
        let cams = src.join("apps").join("python").join("CamTool_2").join("data");
        std::fs::create_dir_all(&cams).unwrap();
        std::fs::write(cams.join("gunma-1.json"), b"{}").unwrap();
        std::fs::write(cams.join("gunma-2.json"), b"{}").unwrap();

        let r = import_folder_for_test(&conn, &cfg, &rules, &src, true, &[]);
        assert_eq!(r.mods.len(), 1, "le circuit s'importe normalement");

        // Le rapport la nomme pour ce qu'elle est : une couche d'app, pas des
        // « ajouts au jeu » — ces fichiers vont DANS l'app, pas à côté.
        assert_eq!(r.app_layers.len(), 1, "une ligne de rapport pour la couche d'app");
        assert_eq!(r.app_layers[0].app_id, "CamTool_2");
        assert_eq!(r.app_layers[0].files, 2, "les deux fichiers de caméras");
        assert!(
            !r.app_layers[0].host_known,
            "l'app n'est pas en bibliothèque : la couche attend"
        );
        assert!(
            !r.app_layers[0].replaces_main_script,
            "elle n'apporte que des données, pas le script de l'app"
        );
        assert_eq!(r.extras, 0, "et rien n'est compté en ajouts au jeu");

        let layers = crate::overlay::list_layers(&conn, "CamTool_2", crate::layers::HostKind::App).unwrap();
        assert_eq!(layers.len(), 1, "une seule couche pour les deux fichiers");
        assert_eq!(layers[0].name, "gunma", "nommée d'après le mod qui la livre");

        // Les chemins de la couche sont relatifs au dossier de l'app, sinon la
        // composition donnerait apps/python/<id>/apps/python/<id>/data/…
        let dir = crate::libpath::resolve(Some(&library), &layers[0].library_path).unwrap();
        assert!(
            dir.join("data").join("gunma-1.json").is_file(),
            "chemin relatif à l'app"
        );
        assert!(
            dir.join("data").join("gunma-2.json").is_file(),
            "les deux fichiers y sont"
        );
        assert!(
            !dir.join("apps").exists(),
            "le préfixe apps/<lang>/<id> a bien été retiré"
        );

        // Et surtout : rien n'a été créé dans le jeu pour une app absente.
        assert!(
            !ac.join("apps").join("python").join("CamTool_2").exists(),
            "aucun dossier d'app fantôme dans l'install"
        );
    }
}
