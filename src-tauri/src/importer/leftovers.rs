//! What a source delivers beside the mods it was recognised for (§7.3):
//! notices, extras for the game, app layers, folders offered to the user,
//! nested archives. **The import never throws anything away** — each leftover
//! is attached to the mod it came with, filed in its resources, parked for the
//! user, or kept as an "other mod" of its own.
//!
//! Golden rule n°3 lives here: only what sits **beside** a mod folder is a
//! leftover, never what is inside it (§4.5.1). The tests of `leftover_tests`
//! and of `importer.rs` freeze that behaviour.
//!
//! Out of `importer.rs`, a 5 000-line file where it was a subject of its own.
//! The comments are those of the original code, moved with it.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use super::filing::process_found;
use super::guide::Scan;
use super::{
    auto_activate, auto_activate_apps, fm_id, is_archive_file, is_owner_active, make_temp_dir, sanitize, tail_ratio,
    AppLayerImported, ArchiveResult, ArchiveSource, TAIL_APPS_END,
};
use crate::config::AppConfig;
use crate::extras::OwnerKind;
use crate::import_progress::{ImportCtx, PHASE_EXTRACT};
use crate::modscan;
use crate::resources::ExtractionMode;
use crate::rules::Rules;
use crate::{archive, identity, layers};

/// A temporary folder for `what`, or `None`, logged: whatever was to go
/// through it is then left out of the import, and that must leave a trace.
fn temp_dir_for(what: &str) -> Option<PathBuf> {
    make_temp_dir()
        .map_err(|e| log::warn!("{what}: no temporary folder, left out of the import: {e}"))
        .ok()
}

/// Removes a temporary folder of ours. A failure only leaves a folder behind in
/// `%TEMP%`, but it is logged so that the pile can be explained. Already gone
/// is no failure: an import that moves a folder's content may take it along.
fn remove_temp(dir: &Path) {
    match std::fs::remove_dir_all(dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => log::warn!("temporary folder {} not removed: {e}", dir.display()),
    }
}

/// Archives imbriquées sous `dir`, à n'importe quelle profondeur (§7.3).
///
/// Sert à décider si une source dont **rien** n'est reconnu mérite qu'on
/// descende avant de conclure. Recherche récursive et non limitée à la racine :
/// la même livraison se rencontre à plat (`readme.txt` + `Car.zip`) et
/// enveloppée d'un dossier (`Mod/{readme.txt, Car.zip}`), selon que l'auteur a
/// zippé le contenu ou le dossier.
fn nested_archives(dir: &Path) -> Vec<PathBuf> {
    walkdir::WalkDir::new(dir)
        .into_iter()
        .flatten()
        .map(|e| e.into_path())
        .filter(|p| is_archive_file(p))
        .collect()
}

/// Tente de sauver une source dont rien n'est reconnu en descendant dans les
/// archives qu'elle contient (§7.3). Renvoie `false` si elle n'en contient
/// aucune — l'appelant retombe alors sur « autre mod », comportement historique.
///
/// Bug réel : une archive livrant `readme.txt` + `Car.zip` (la voiture dans le
/// zip) n'était pas reconnue à la racine, donc rangée en bloc comme « autre
/// mod » — la voiture n'entrait jamais en bibliothèque, et le `.zip` brut se
/// retrouvait lié à la racine du dossier du jeu. La machinerie qui sait extraire
/// et reclasser une archive imbriquée existait déjà, ce chemin ne l'atteignait
/// simplement jamais.
#[allow(clippy::too_many_arguments)]
pub(super) fn rescue_nested_archives(
    ctx: &ImportCtx,
    index: usize,
    conn: &Connection,
    cfg: &AppConfig,
    rules: &Rules,
    library: &Path,
    source_name: &str,
    root: &Path,
    copy: bool,
    res_mode: crate::resources::ExtractionMode,
    result: &mut ArchiveResult,
) -> bool {
    let f = Filer {
        ctx,
        conn,
        cfg,
        rules,
        library,
        archive_name: source_name,
        copy,
        res_mode,
    };
    open_archives_within(&f, Some(index), 0, root, result, &mut Vec::new())
}

/// The rescue of [`rescue_nested_archives`], at any depth: the archives under
/// `root` are opened first, then what surrounds them is swept with what came
/// out of them as owners. `false` when `root` holds no archive. What came out
/// is added to `discovered`.
fn open_archives_within(
    f: &Filer,
    progress: Option<usize>,
    depth: u8,
    root: &Path,
    result: &mut ArchiveResult,
    discovered: &mut Vec<(String, OwnerKind)>,
) -> bool {
    let nested = nested_archives(root);
    if nested.is_empty() {
        return false;
    }
    let mut opened: Vec<(String, OwnerKind)> = Vec::new();
    for p in &nested {
        import_leftover(f, root, p, result, depth, &mut opened);
    }
    // Le reste (la notice, et tout ce qui entourait le zip) est arbitré ensuite,
    // avec ce qui vient d'en sortir comme propriétaires possibles. `consumed`
    // porte les archives déjà traitées : `collect_leftover` descend dans un
    // dossier qui en contient une, ce qui couvre les deux formes de livraison.
    sweep_leftovers(
        f,
        progress,
        depth,
        root,
        &nested,
        &opened,
        // Rien de reconnu à ce niveau — c'est la définition de ce chemin de
        // sauvetage. La racine de jeu retombe donc sur l'heuristique de forme,
        // et il n'y a pas de pack.
        &[],
        None,
        result,
    );
    discovered.extend(opened);
    true
}

/// Chemins, sous `dir`, qui ne sont couverts par aucun mod déjà reconnu
/// (`consumed` : dossiers de voitures/circuits/skins/sons/apps). Un dossier
/// entièrement sous un chemin `consumed` est ignoré (déjà pris en charge) ;
/// un dossier qui CONTIENT un chemin `consumed` plus profond est descendu pour
/// isoler ce qui, à côté, ne l'est pas ; tout le reste (fichier isolé ou
/// dossier sans rien de reconnu dessous) est renvoyé tel quel, en bloc.
pub(super) fn collect_leftover(dir: &Path, consumed: &[PathBuf], out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for e in entries.flatten() {
        let p = e.path();
        if consumed.iter().any(|c| c == &p) {
            continue;
        }
        if p.is_dir() {
            if consumed.iter().any(|c| c.starts_with(&p)) {
                collect_leftover(&p, consumed, out);
            } else {
                out.push(p);
            }
        } else {
            out.push(p);
        }
    }
}

/// Dossiers des mods reconnus — la matière de la déduction de racine de jeu
/// ([`crate::acpath::game_root`]). Voitures et circuits seulement : un pack de
/// skins ou une app ne dit rien de la racine, leur emplacement n'étant pas
/// contraint par `content/<type>/`.
pub(super) fn mod_dirs_of(found: &[modscan::FoundMod]) -> Vec<PathBuf> {
    found.iter().map(|f| f.dir.clone()).collect()
}

/// Propriétaires possibles d'un reste (§7.3) : voitures, circuits **et** apps.
/// Les packs de skins et de sons en sont absents à dessein — leur parent est
/// une voiture qui n'est pas forcément dans cette archive, donc rien ne dit
/// qu'un fichier voisin lui appartient.
pub(super) fn owners_of(found: &[modscan::FoundMod], apps: &[modscan::FoundApp]) -> Vec<(String, OwnerKind)> {
    found
        .iter()
        .map(|fm| (fm_id(fm), fm.kind.into()))
        .chain(apps.iter().map(|a| (a.name.clone(), OwnerKind::App)))
        .collect()
}

/// Chemins consommés par les mods déjà reconnus dans un dossier scanné — sert
/// à isoler ce qui reste (`collect_leftover`) pour ne plus jamais le perdre.
pub(super) fn consumed_paths(
    found: &[modscan::FoundMod],
    subs: &[modscan::FoundSub],
    apps: &[modscan::FoundApp],
) -> Vec<PathBuf> {
    found
        .iter()
        .map(|f| f.dir.clone())
        .chain(subs.iter().map(|s| s.dir.clone()))
        .chain(subs.iter().filter_map(|s| s.extra_root.clone()))
        .chain(apps.iter().map(|a| a.dir.clone()))
        .collect()
}

/// Importe tout ce qui reste après found/subs/apps (§7.3) : avant ce
/// correctif, dès qu'au moins un mod était reconnu ailleurs dans l'archive,
/// tout le reste — fichiers isolés, zips imbriqués comme les mods CMRT-style
/// (dossier `apps/` + zip séparé qui vise `content/gui/...`) — disparaissait
/// silencieusement au nettoyage du dossier temporaire (tri tout-ou-rien).
/// Un reste rattaché à un mod de la même archive devient un de ses **ajouts au jeu**
/// (§4.5.3) ; sinon il reste un « autre mod » autonome (id `<archive>__<nom>`),
/// jamais fusionné avec ses voisins.
///
/// Rattachement, dans cet ordre :
/// 1. le chemin du reste contient l'id d'exactement un mod reconnu
///    (`extension/config/cars/rss/rss_gtm_lanzo_v8/…`) — sans ambiguïté ;
/// 2. sinon, l'archive ne livre qu'un seul mod : tout ce qui l'entoure lui
///    appartient (`system/shaders/…`, `content/driver/…`).
///
/// **Les apps comptent parmi les propriétaires possibles** ([`OwnerKind`]), au
/// même titre que les voitures et les circuits. Sans elles, une archive livrant
/// une app et sa notice n'avait aucun propriétaire à proposer : le `READ ME.pdf`
/// de `_RSS_Settings` devenait un « autre mod » nommé d'après lui, inerte, et
/// dont « ouvrir le dossier » échouait.
///
/// 3. sinon, la source livre **plusieurs** mods : ils forment un pack (§4.4),
///    et c'est le **pack** qui possède ce qui les entoure.
///
/// La troisième règle remplace une limite qui coûtait cher. « Dans un pack
/// multi-mods, un reste que rien ne rattache reste un autre mod » : c'était
/// écrit comme un compromis, c'était en fait un trou. Une voiture livrée avec
/// sa variante CSP est la forme la plus banale qui soit, et **plus rien** n'y
/// était rattaché — ni le `MANUAL.pdf`, ni les `content/fonts`, qui devenaient
/// des entrées anonymes survivant à la suppression des deux voitures.
///
/// Le rattacher à *tous* les mods aurait dupliqué des arbres parfois lourds ;
/// le rattacher au pack ne duplique rien, et c'est de toute façon plus juste :
/// le manuel d'un pack de vingt voitures n'appartient à aucune d'elles.
fn owner_of_leftover<'a>(
    rel: &Path,
    mods: &'a [(String, OwnerKind)],
    pack: Option<&'a (String, OwnerKind)>,
) -> Option<&'a (String, OwnerKind)> {
    let named: Vec<&(String, OwnerKind)> = mods
        .iter()
        .filter(|(id, _)| {
            rel.components()
                .any(|c| c.as_os_str().to_str().is_some_and(|s| s.eq_ignore_ascii_case(id)))
        })
        .collect();
    if named.len() == 1 {
        return Some(named[0]);
    }
    if named.is_empty() {
        if mods.len() == 1 {
            return Some(&mods[0]);
        }
        return pack;
    }
    None
}

/// Ce reste finira-t-il dans le jeu ? Un dossier n'a qu'à **mener** dans le
/// jeu (`content` seul est un début de chemin valide), un fichier doit
/// désigner un chemin complet — même distinction que dans `others::place`,
/// pour la même raison.
fn deployable(src: &Path, rel: &Path) -> bool {
    if src.is_dir() {
        crate::acpath::leads_into_game(rel)
    } else {
        crate::acpath::is_ac_relative(rel)
    }
}

/// Where this leftover goes, when its own path does not say.
///
/// Two rules, in this order, and the original path if neither applies:
///
/// 1. a bare `driver/` folder (or a `texture/` of outfits) gets its
///    `content/` prefix ([`crate::acpath::normalize_leftover`]) — it only
///    lists folders;
/// 2. a **lone `.kn5`** that leads nowhere in the game and *is* a driver
///    model ([`crate::driver::is_driver_model`]) becomes
///    `content/driver/<name>`.
///
/// The second opens the file, which the first never does: that is why it
/// comes last, and only on what has no destination yet. A driver mod is
/// commonly shipped as a bare `.kn5` — four of the eight real examples looked
/// at — and nothing in its path says where it goes.
pub(super) fn leftover_rel(raw: &Path, src: &Path) -> Option<PathBuf> {
    if let Some(normalized) = crate::acpath::normalize_leftover(raw, src) {
        return Some(normalized);
    }
    let is_kn5 = src.extension().is_some_and(|e| e.eq_ignore_ascii_case("kn5"));
    if !is_kn5 || crate::acpath::leads_into_game(raw) || !crate::driver::is_driver_model(src) {
        return None;
    }
    let name = raw.file_name()?;
    log::info!("import: {} reconnu comme mannequin de pilote", name.to_string_lossy());
    Some(Path::new("content").join("driver").join(name))
}

/// What every leftover of one source is filed with: where the library is, what
/// the source is called — the prefix of every id it gives — and whether it
/// belongs to the user (`copy`: a folder they pointed at, never touched) or is
/// a temporary extraction of ours.
#[derive(Clone, Copy)]
pub(super) struct Filer<'a> {
    pub(super) ctx: &'a ImportCtx,
    pub(super) conn: &'a Connection,
    pub(super) cfg: &'a AppConfig,
    pub(super) rules: &'a Rules,
    pub(super) library: &'a Path,
    pub(super) archive_name: &'a str,
    pub(super) copy: bool,
    pub(super) res_mode: ExtractionMode,
}

impl<'a> Filer<'a> {
    /// The same filing for what comes out of a nested archive: its ids carry
    /// the nested archive's name, and its content is an extraction of ours.
    fn nested<'b>(&self, archive_name: &'b str) -> Filer<'b>
    where
        'a: 'b,
    {
        Filer {
            archive_name,
            copy: false,
            ..*self
        }
    }
}

/// The game root of what lies under `workdir`: the one its recognised mods
/// give away (§4.5.3), or `workdir` itself when that deduction lands inside a
/// recognised mod — whose content is never a wrapper to go down into.
fn game_root_of(workdir: &Path, consumed: &[PathBuf], mod_dirs: &[PathBuf]) -> PathBuf {
    let deduced = crate::acpath::game_root(workdir, mod_dirs);
    if consumed.iter().any(|c| deduced.starts_with(c)) {
        workdir.to_path_buf()
    } else {
        deduced
    }
}

/// What the sweep of one source gathers as it goes.
struct Sweep {
    /// Who a leftover may belong to: the mods recognised in the source, then
    /// those that come out of its nested archives.
    owners: Vec<(String, OwnerKind)>,
    /// The source's pack when it delivers several mods (§4.4): owner of last
    /// resort of everything around them.
    pack: Option<(String, OwnerKind)>,
    /// Owners that received at least one extra: those extras are laid at the
    /// end of the sweep. Default activation (§4.2) happens before, when their
    /// tree does not exist yet — without this catch-up they would only be laid
    /// at the next activation.
    owners_with_extras: Vec<(String, OwnerKind)>,
    /// Leftovers aimed inside an app's folder (§8.4). **Gathered, not filed on
    /// the fly**: a track delivering nine camera files to CamTool must make ONE
    /// layer, not nine. Flushed after the loop, grouped by app.
    app_layer_parts: Vec<AppLayerPart>,
    /// Proposed folders parked by this archive, to be given a remembered
    /// answer once the sweep is done (§4.6ter).
    parked_ids: Vec<String>,
}

impl Sweep {
    fn owner_of(&self, rel: &Path) -> Option<(String, OwnerKind)> {
        owner_of_leftover(rel, &self.owners, self.pack.as_ref()).cloned()
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sweep_leftovers(
    f: &Filer,
    // The item whose bar the sweep moves; `None` inside a nested archive,
    // which has no share of the bar to move (§4.2bis).
    progress: Option<usize>,
    // How deep in nested archives `workdir` already is (§7.3).
    depth: u8,
    workdir: &Path,
    consumed: &[PathBuf],
    mods: &[(String, OwnerKind)],
    mod_dirs: &[PathBuf],
    // Nom du pack quand la source livre plusieurs mods (§4.4) : propriétaire
    // de dernier recours de tout ce qui les entoure.
    pack: Option<&str>,
    result: &mut ArchiveResult,
) {
    // An "other" mod declared at the root of the archive is all of it.
    if consumed.iter().any(|c| c == workdir) {
        return;
    }
    // Le journal (§4.6) décrit le dernier passage de cette archive : on repart
    // d'une ardoise propre plutôt que d'empiler. Indispensable ici et pas
    // seulement au niveau du mod — une archive réimportée à l'identique classe
    // ses mods en doublons, ce qui saute leur écriture overlay, alors que ce
    // balayage-ci tourne quand même.
    crate::overlay::clear_decisions_for_archive(f.conn, f.archive_name);

    // **Deux racines, et il faut les deux** — c'est ce qui manquait.
    //
    // - `workdir` est la racine de *balayage* : ce qu'on parcourt pour ne rien
    //   laisser derrière. Elle ne bouge pas, sinon un fichier livré à côté de
    //   l'emballage (le `MANUAL.pdf` du VRC) ne serait jamais ramassé.
    // - `game_root` est la racine de *jeu* : celle à laquelle les chemins sont
    //   relatifs pour AC. Elle est **déduite des mods reconnus** — un mod trouvé
    //   à `<X>/content/cars/<id>` dit que `<X>` est cette racine (§4.5.3) — avec
    //   repli sur l'ancienne heuristique de forme quand la déduction ne dit rien.
    //
    // Les confondre a coûté deux bugs opposés : la font du VRC jamais posée
    // (`AC Files/` gardé dans le chemin), et le patch de LA Canyons posé dans un
    // `<AC>\MODS\` inerte (`MODS/` pris pour un chemin de jeu).
    //
    // **Jamais dans un mod reconnu**, comme avant : une archive qui ne livre
    // qu'une voiture a, elle aussi, un dossier unique à sa racine — mais c'en
    // est le contenu, pas un emballage. Descendre dedans ferait passer les
    // fichiers du mod pour des restes, et l'extraction des annexes les sortirait
    // du dossier de l'auteur : très exactement la règle d'or n°3 (§4.5.1).
    let game_root = game_root_of(workdir, consumed, mod_dirs);
    let game_root: &Path = &game_root;
    // Racine à laquelle rapporter ce reste-ci. Hors de la racine de jeu, on
    // retombe sur la racine de balayage : le chemin obtenu ne mènera nulle part
    // dans AC, ce qui est exactement ce qu'on veut dire de lui.
    let root_of = |p: &Path| if p.starts_with(game_root) { game_root } else { workdir };

    let mut leftovers = Vec::new();
    collect_leftover(workdir, consumed, &mut leftovers);
    let leftover_count = leftovers.len();
    let mut sweep = Sweep {
        owners: mods.to_vec(),
        pack: pack.map(|p| (p.to_string(), OwnerKind::Pack)),
        owners_with_extras: Vec::new(),
        app_layer_parts: Vec::new(),
        parked_ids: Vec::new(),
    };

    // Les archives imbriquées passent AVANT leurs voisins : ce qui en sort peut
    // devenir le propriétaire de ce qui les entoure. Cas réel : une archive qui
    // livre `readme.txt` + `Car.zip`, la voiture étant dans le zip — traités
    // dans l'ordre du disque, le readme serait arbitré alors qu'aucune voiture
    // n'est encore connue, et finirait « autre mod » au lieu d'être rangé dans
    // les ressources de la voiture (§4.5.2).
    let (nested, plain): (Vec<PathBuf>, Vec<PathBuf>) = leftovers.into_iter().partition(|p| is_archive_file(p));
    let step = |done: usize| {
        if let Some(index) = progress {
            f.ctx
                .file_ratio(index, tail_ratio(TAIL_APPS_END, 1.0, done, leftover_count));
        }
    };
    for (i, p) in nested.iter().enumerate() {
        step(i);
        import_leftover(f, root_of(p), p, result, depth, &mut sweep.owners);
    }
    for (i, p) in plain.iter().enumerate() {
        step(nested.len() + i);
        sweep_one(f, &mut sweep, depth, root_of(p), p, result);
    }

    flush_app_layers(f, sweep.app_layer_parts, result);
    deploy_extras(f, &sweep.owners_with_extras);

    // Last, once the owners are in place and their extras deployed: an answer
    // given at a previous import is applied the way the user would apply it
    // from the dialog, after the batch.
    let reapplied = crate::pending::reapply_remembered(f.conn, f.cfg, &sweep.parked_ids);
    result.pending -= reapplied.len();
    result.reapplied.extend(reapplied);
}

/// One leftover that is not an archive: parked for the user, an app layer,
/// attached to its owner — or, when nothing takes it, an "other mod".
fn sweep_one(f: &Filer, sweep: &mut Sweep, depth: u8, base: &Path, p: &Path, result: &mut ArchiveResult) {
    let raw = p.strip_prefix(base).unwrap_or(p).to_path_buf();
    // Dossier de jeu livré à nu (`driver/` au lieu de `content/driver/`) :
    // corrigé avant tout usage, car ce chemin est ce que l'activation
    // rejouera depuis la racine d'AC (§4.5.3).
    let normalized = leftover_rel(&raw, p);
    let rel = normalized.clone().unwrap_or(raw.clone());

    // Dossier proposé (§4.6ter). Un **dossier** qui ne mène nulle part dans
    // le jeu n'est ni un ajout ni une annexe : c'est quelque chose que
    // l'auteur propose — une variante, des textures optionnelles, un pack
    // de fonds d'écran — et rien sur le disque ne dit lequel des trois.
    // L'information est dans la notice ou dans l'intention de
    // l'utilisateur, donc on range et on demande (§4.6).
    if p.is_dir() && !crate::acpath::leads_into_game(&rel) {
        if let Some(id) = park_offered(f, sweep, p, &rel) {
            result.pending += 1;
            sweep.parked_ids.push(id);
            return;
        }
        // Rangement en attente impossible : on retombe sur le classement
        // d'avant, qui ne perd rien non plus.
    }

    // Couche d'app (§8.4) : le chemin vise l'intérieur du dossier d'une
    // app, donc ce n'est pas un ajout au jeu — c'est une couche de cette
    // app. Le test passe **avant** la recherche de propriétaire : la cible
    // est écrite dans le chemin, elle ne dépend pas de qui livre le
    // fichier. Le propriétaire sert ensuite à nommer la couche, pas à la
    // router.
    match aimed_at_apps(sweep, &rel, p) {
        AppAim::All(parts) => {
            sweep.app_layer_parts.extend(parts);
            return;
        }
        // A mixed folder (`apps/` holding an app's files and something else)
        // is gone down into, entry by entry, as the sweep goes down into a
        // folder that holds a mod: what aims inside an app becomes its layer,
        // the rest takes the usual way. Left whole to the owner's extras, it
        // was laid as a REAL app folder in the game, which then refused the
        // app itself (§8.2).
        AppAim::Mixed => match std::fs::read_dir(p) {
            Ok(entries) => {
                let mut children: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
                children.sort();
                for child in children {
                    sweep_one(f, sweep, depth, base, &child, result);
                }
                return;
            }
            Err(e) => log::warn!("app layer: {} unreadable, filed whole: {e}", p.display()),
        },
        AppAim::None => {}
    }

    match sweep.owner_of(&rel) {
        Some(owner) => {
            journal_path(f, &owner.0, &raw, normalized.as_deref(), p);
            if attach(f, sweep, &owner, p, &rel, result) {
                return;
            }
        }
        None => {
            // Nothing to attach it to — a car and an app in one source, or a
            // path that names two mods (§7.3). It becomes an "other mod" of its
            // own, which loses nothing but deserves a line: this is exactly the
            // kind of attachment the user could sometimes make.
            crate::overlay::record_decision(
                f.conn,
                None,
                f.archive_name,
                "leftoverUnattached",
                &rel.to_string_lossy(),
                None,
            );
        }
    }

    import_leftover(f, base, p, result, depth, &mut sweep.owners);
}

/// Parks a folder the author offers (§4.6ter) for the user to decide. `None`
/// when it could not be parked.
fn park_offered(f: &Filer, sweep: &Sweep, p: &Path, rel: &Path) -> Option<String> {
    let detected = crate::pending::detect(f.conn, f.cfg, p, &sweep.owners);
    // Rayon d'action (§4.6bis) : combien de fichiers du jeu de base ce
    // dossier remplacerait. C'est le seul chiffre qui dit « ceci ne
    // concerne pas que ce mod », et il change la réponse.
    let replaced = crate::others::game_files_replaced(f.conn, f.cfg, p);
    let owner = sweep.owner_of(rel);
    crate::pending::park(
        f.conn,
        f.library,
        f.archive_name,
        rel,
        p,
        owner.as_ref().map(|(id, k)| (id.as_str(), *k)),
        detected,
        f.copy,
        replaced,
    )
}

/// What a leftover holds for apps (§8.4).
enum AppAim {
    /// Nothing aims inside an app.
    None,
    /// All its files do: one layer part each.
    All(Vec<AppLayerPart>),
    /// Some of its files do, and some do not.
    Mixed,
}

fn aimed_at_apps(sweep: &Sweep, rel: &Path, p: &Path) -> AppAim {
    let aimed = app_layer_targets_under(rel, p);
    if aimed.parts.is_empty() {
        return AppAim::None;
    }
    if !aimed.consumed_everything {
        return AppAim::Mixed;
    }
    let provider = sweep.owner_of(rel).map(|(id, _)| id);
    AppAim::All(
        aimed
            .parts
            .into_iter()
            .map(|(app_id, inner, source)| AppLayerPart {
                app_id,
                inner,
                source,
                provider: provider.clone(),
            })
            .collect(),
    )
}

/// Journal (§4.6) : seulement les décisions **surprenantes**.
/// Rattacher `extension/` à la seule voiture de l'archive est la
/// routine ; le noter à chaque fois noierait ce qu'on veut voir.
/// Ce qui mérite une ligne, c'est quand l'app a deviné, ou
/// quand elle a refusé.
fn journal_path(f: &Filer, owner_id: &str, raw: &Path, normalized: Option<&Path>, p: &Path) {
    if let Some(rel) = normalized {
        crate::overlay::record_decision(
            f.conn,
            Some(owner_id),
            f.archive_name,
            "pathNormalized",
            &raw.to_string_lossy(),
            Some(&rel.to_string_lossy()),
        );
    } else if !deployable(p, raw) {
        crate::overlay::record_decision(
            f.conn,
            Some(owner_id),
            f.archive_name,
            "pathRefused",
            &raw.to_string_lossy(),
            None,
        );
    }
}

/// Attaches a leftover to its owner: a document beside the mod goes to its
/// resources, so does a file the game will never read, and the rest is one of
/// its extras (§4.5.3). `false` when it could not be stored, for the caller to
/// fall back on an "other mod".
fn attach(
    f: &Filer,
    sweep: &mut Sweep,
    owner: &(String, OwnerKind),
    p: &Path,
    rel: &Path,
    result: &mut ArchiveResult,
) -> bool {
    let (owner_id, owner_kind) = owner;
    if file_beside_root(f, owner, p, rel) {
        return true;
    }

    // **Un fichier qui n'ira jamais dans le jeu n'est pas un ajout
    // au jeu.** Il était rangé là quand même, listé « hors chemin
    // de jeu » — au motif qu'un fichier absent sans explication
    // serait plus déroutant qu'un fichier listé. C'était vrai tant
    // que rien d'autre ne l'expliquait ; le journal d'import
    // (`pathRefused`, voir `journal_path`) le dit désormais mieux, et
    // l'onglet « Ajouts au jeu » doit répondre à « qu'est-ce que ce
    // mod met chez moi ? » (§4.5.5) sans y mêler ce qu'il n'y met
    // pas.
    //
    // Cas réel, LA Canyons : le dossier `Highway Patrol Skins`
    // **contient** des skins reconnus, donc le balayage y descend
    // au lieu de le ramasser en bloc — et son `description.jsgme`
    // en ressortait seul, pour finir listé comme ajout au jeu du
    // circuit. Les livrées s'installaient parfaitement, et la fiche
    // annonçait quand même un fichier posé dans `MODS/`.
    //
    // Il part donc en ressources, avec son chemin d'archive : c'est
    // là qu'on range ce qui appartient au mod sans appartenir au
    // jeu, et le chemin dit d'où il vient.
    if p.is_file() && !deployable(p, rel) {
        let res_dir = crate::resources::resources_dir_for(f.library, owner_kind.category(), &[owner_id.as_str()]);
        if let Err(e) = crate::extras::store(&res_dir, rel, p, f.copy) {
            log::warn!("off-game file {} -> resources: {e}", rel.display());
        }
        return true;
    }
    let sat = crate::extras::dir(f.library, *owner_kind, owner_id);
    match crate::extras::store(&sat, rel, p, f.copy) {
        Ok(placed) => {
            result.extras += placed;
            if !sweep.owners_with_extras.contains(owner) {
                sweep.owners_with_extras.push(owner.clone());
            }
            true
        }
        // `sweep_one` then falls back on an "other mod", which loses
        // nothing: the leftover is just less well attached.
        Err(e) => {
            log::warn!("extras {} <- {}: {e}", owner_id, rel.display());
            false
        }
    }
}

/// A document alone at the root of what surrounds the mod: filed in its
/// owner's resources, or left in the source in mode « Aucun ». `false` when
/// the leftover is no such document, or when the mode keeps it as content.
fn file_beside_root(f: &Filer, owner: &(String, OwnerKind), p: &Path, rel: &Path) -> bool {
    let (owner_id, owner_kind) = owner;
    // Document isolé à la racine de ce qui entoure le mod : une
    // annexe (§4.5.2), pas un ajout au jeu — il n'a rien à faire dans
    // AC. Rangé dans les ressources du mod auquel il appartient,
    // là où l'utilisateur ira le lire.
    //
    // « À la racine » vaut pour **les deux** racines : le
    // `MANUAL.pdf` posé à côté de l'emballage `AC Files/` est une
    // notice au même titre que le `readme.txt` posé dedans. Le
    // `rel` d'un reste hors racine de jeu étant compté depuis la
    // racine de balayage, ce seul test les couvre tous les deux.
    let is_root_file = p.is_file() && rel.parent().is_some_and(|d| d.as_os_str().is_empty());
    if !is_root_file {
        return false;
    }
    match crate::resources::route_beside_root(p, f.res_mode) {
        crate::resources::Route::Resources => {
            let res_dir = crate::resources::resources_dir_for(f.library, owner_kind.category(), &[owner_id.as_str()]);
            let dest = res_dir.join(rel);
            if let Err(e) = crate::extras::store(&res_dir, rel, p, f.copy) {
                log::warn!("ancillary {}: {e}", dest.display());
            }
            true
        }
        // Mode « Aucun » : ni contenu, ni ressources — laissé
        // dans la source, jamais supprimé. Journalisé parce que
        // c'est le seul cas où quelque chose de l'archive
        // n'entre pas du tout en bibliothèque : sans trace,
        // l'utilisateur croirait la notice perdue.
        crate::resources::Route::Drop => {
            crate::overlay::record_decision(
                f.conn,
                Some(owner_id),
                f.archive_name,
                "ancillaryDropped",
                &rel.to_string_lossy(),
                None,
            );
            true
        }
        crate::resources::Route::Content => false,
    }
}

/// Lays in the game the extras the sweep has just stored, for the owners that
/// are there themselves.
fn deploy_extras(f: &Filer, owners: &[(String, OwnerKind)]) {
    for (id, owner) in owners {
        // Seulement si le mod est effectivement déployé : poser les ajouts au jeu
        // d'un mod inactif mettrait dans AC du contenu que rien n'y annonce.
        if !is_owner_active(f.conn, f.cfg, *owner, id) {
            continue;
        }
        if let Err(e) = crate::extras::deploy(f.conn, f.cfg, *owner, id) {
            log::warn!("deploy_extras {id}: {e}");
        }
    }
}

/// Ce qu'un reste vise à l'intérieur d'apps, et s'il n'y a que ça dedans.
struct AimedAtApps {
    /// `(id d'app, chemin dans l'app, fichier source)`.
    parts: Vec<(String, PathBuf, PathBuf)>,
    /// All the leftover's files aim inside an app. False as soon as one does
    /// not — the sweep then goes down into the leftover instead.
    consumed_everything: bool,
}

/// Cherche, **à toute profondeur** sous un reste, les fichiers qui visent
/// l'intérieur du dossier d'une app (§8.4).
///
/// Le balayage ramasse les restes **en bloc** : un `apps/` livré à côté d'un
/// circuit arrive ici comme un seul dossier nommé `apps`, pas comme ses
/// fichiers. Tester le seul chemin du reste ne voyait donc jamais rien —
/// `apps` n'a pas assez de composants pour désigner une app. Chaque fichier
/// porte en revanche son propre chemin de jeu, et c'est lui qui décide.
fn app_layer_targets_under(rel: &Path, p: &Path) -> AimedAtApps {
    if p.is_file() {
        let parts = crate::apps::app_layer_target(rel)
            .map(|(id, inner)| (id, inner, p.to_path_buf()))
            .into_iter()
            .collect::<Vec<_>>();
        let consumed_everything = !parts.is_empty();
        return AimedAtApps {
            parts,
            consumed_everything,
        };
    }
    let mut parts = Vec::new();
    let mut total = 0usize;
    for e in walkdir::WalkDir::new(p).into_iter().flatten() {
        if !e.file_type().is_file() {
            continue;
        }
        total += 1;
        let Ok(sub) = e.path().strip_prefix(p) else { continue };
        if let Some((id, inner)) = crate::apps::app_layer_target(&rel.join(sub)) {
            parts.push((id, inner, e.path().to_path_buf()));
        }
    }
    let consumed_everything = total > 0 && parts.len() == total;
    AimedAtApps {
        parts,
        consumed_everything,
    }
}

/// Un reste destiné à l'intérieur du dossier d'une app (§8.4).
struct AppLayerPart {
    /// App visée, lue dans le chemin (`apps/<lang>/<app_id>/…`).
    app_id: String,
    /// Chemin **dans** le dossier de l'app — ce que la couche reconstitue.
    inner: PathBuf,
    /// Fichier ou dossier d'où il vient.
    source: PathBuf,
    /// Mod qui le livre, quand il y en a un : sert à **nommer** la couche, pas
    /// à la router. C'est ce qui rend « les caméras de tel circuit »
    /// identifiable et supprimable à la main sur la fiche de l'app.
    provider: Option<String>,
}

/// Stages one app's parts in a temporary folder, at their paths inside the
/// app, and says how many made it. `None` when none did.
fn stage_app_layer(f: &Filer, app_id: &str, group: &[&AppLayerPart]) -> Option<(PathBuf, usize)> {
    let staged = temp_dir_for(&format!("app layer {app_id}"))?;
    let mut placed = 0usize;
    for part in group {
        // `inner` vide = le reste EST le dossier de l'app : son contenu est
        // la couche, et la racine du staging est donc sa destination.
        let dest = if part.inner.as_os_str().is_empty() {
            staged.clone()
        } else {
            staged.join(&part.inner)
        };
        if let Some(parent) = dest.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                log::warn!("app layer {app_id}: create staging dir: {e}");
                continue;
            }
        }
        // `copy` = la source appartient à l'utilisateur (dossier qu'il
        // désigne) : on n'y touche pas, exactement comme `import_leftover`.
        let ok = if part.source.is_dir() {
            if f.copy {
                archive::copy_dir(&part.source, &dest).is_ok()
            } else {
                archive::move_dir(&part.source, &dest).is_ok()
            }
        } else if f.copy {
            std::fs::copy(&part.source, &dest).is_ok()
        } else {
            std::fs::rename(&part.source, &dest).is_ok() || std::fs::copy(&part.source, &dest).is_ok()
        };
        if ok {
            placed += 1;
        } else {
            log::warn!("app layer {app_id}: could not stage {}", part.inner.display());
        }
    }
    if placed == 0 {
        remove_temp(&staged);
        return None;
    }
    Some((staged, placed))
}

/// Range en couches les restes qui visaient l'intérieur d'une app : **une
/// couche par app**, quel qu'en soit le nombre de fichiers (§8.4).
///
/// Chaque groupe est reconstitué dans un dossier temporaire qui rejoue les
/// chemins **relatifs au dossier de l'app** — une couche se compose par-dessus
/// la base de son hôte, donc `data/x.json`, jamais `apps/python/<id>/data/x.json`,
/// qui donnerait `apps/python/<id>/apps/python/<id>/data/x.json` à la
/// composition.
fn flush_app_layers(f: &Filer, parts: Vec<AppLayerPart>, result: &mut ArchiveResult) {
    let mut by_app: Vec<String> = parts.iter().map(|p| p.app_id.clone()).collect();
    by_app.sort();
    by_app.dedup();

    for app_id in by_app {
        let group: Vec<&AppLayerPart> = parts.iter().filter(|p| p.app_id == app_id).collect();
        let Some((staged, placed)) = stage_app_layer(f, &app_id, &group) else {
            continue;
        };

        // Décompte face à la base de l'app, quand elle est là. Absente, il n'y a
        // rien à comparer : la couche attend son hôte, et le rapport le dira.
        let base = crate::overlay::get_app(f.conn, &app_id)
            .ok()
            .flatten()
            .and_then(|a| crate::libpath::resolve(f.cfg.library_path.as_deref(), &a.library_path));
        let diff = match &base {
            Some(dir) => identity::diff_content(&staged, dir),
            None => crate::identity::DiffStats {
                added: placed,
                overwritten: 0,
                existing_total: 0,
            },
        };
        // Nommée d'après le mod qui la livre : c'est ainsi qu'on reconnaît
        // « les caméras de tel circuit » dans « Couches & extensions ».
        let name = sanitize(
            group
                .iter()
                .find_map(|p| p.provider.clone())
                .unwrap_or_else(|| f.archive_name.to_string())
                .as_str(),
        );
        // Remplacer le script principal d'une app change ce qu'elle
        // *est* : autorisé, mais jamais en silence (§8.4). Lu sur
        // le staging, avant qu'il ne soit consommé.
        let replaces_main_script = ["py", "lua"]
            .iter()
            .any(|ext| staged.join(format!("{app_id}.{ext}")).is_file());
        match file_app_layer(f, &app_id, &name, &staged, &diff) {
            Ok(()) => {
                if replaces_main_script {
                    log::warn!("app layer {name}: replaces the main script of {app_id}");
                }
                result.app_layers.push(AppLayerImported {
                    app_id: app_id.clone(),
                    name: name.clone(),
                    files: placed,
                    host_known: base.is_some(),
                    replaces_main_script,
                });
                if let Err(e) = crate::compose::recompose(f.conn, f.cfg, &app_id) {
                    // App absente : c'est le cas normal d'une couche en attente
                    // (§4.3bis), pas une anomalie — elle sera reprise le jour
                    // où l'app arrive.
                    log::warn!("recompose app {app_id} after layer: {e}");
                }
            }
            Err(e) => log::warn!("app layer {app_id}: {e}"),
        }
        remove_temp(&staged);
    }
}

/// Files one app's layer, or finds it already there (§4.3): the same files
/// change nothing, and the same mod's layer is refilled when the new files
/// cover every one of the old — nothing of it would have shown anyway. Any
/// other look-alike is laid beside: nothing here can ask.
fn file_app_layer(
    f: &Filer,
    app_id: &str,
    name: &str,
    staged: &Path,
    diff: &identity::DiffStats,
) -> Result<(), String> {
    use crate::layers::{HostKind, Twin};
    let twin = layers::twin_of(f.conn, f.library, app_id, HostKind::App, staged, f.archive_name)?;
    let previous = match twin {
        Twin::Same(layer) if !layer.is_skeleton() => return Ok(()),
        Twin::Same(layer) => Some(layer),
        Twin::Likely(l) if l.shared == l.total => crate::overlay::get_layer(f.conn, &l.layer_id)
            .map_err(|e| e.to_string())?
            .filter(|layer| layer.name == name),
        _ => None,
    };
    // `copy: false` : le staging est un temporaire à nous, il se vide.
    match previous {
        Some(layer) => {
            crate::apps::settle_before_layer_change(f.conn, f.cfg, app_id)?;
            layers::refill_layer(
                f.conn,
                f.library,
                &layer,
                staged,
                diff,
                f.archive_name,
                f.res_mode,
                true,
            )?;
        }
        None => {
            layers::store_layer(
                f.conn,
                f.library,
                app_id,
                HostKind::App,
                name,
                staged,
                false,
                diff,
                f.archive_name,
                f.res_mode,
            )?;
        }
    }
    Ok(())
}

/// Conserve une archive imbriquée qu'on n'a pas su ouvrir (§7.3) — sans jamais
/// la déployer. Renvoie l'entrée créée, ou `None` si l'id est déjà pris ou si
/// la mise de côté a échoué (les deux tracés).
///
/// Volontairement **pas activée** par l'appelant : le contenu est une archive,
/// et « poser » une archive dans le dossier du jeu n'a aucun sens. L'utilisateur
/// la retrouve dans les « autres mods », inerte, et décide quoi en faire.
fn keep_unreadable_archive(f: &Filer, root: &Path, p: &Path) -> Option<crate::others::OtherImported> {
    let rel = p.strip_prefix(root).unwrap_or(p);
    // Extension conservée dans l'id, contrairement à une archive lisible : ce
    // qui est rangé EST l'archive, pas ce qu'elle contient.
    let id = format!("{}__{}", f.archive_name, rel.to_string_lossy());
    let wrap = temp_dir_for(&format!("unreadable archive {}", rel.display()))?;
    let wrapped = wrap.join(rel);
    if let Some(parent) = wrapped.parent() {
        if let Err(e) = std::fs::create_dir_all(parent) {
            log::warn!("keep_unreadable_archive {}: create wrap dir: {e}", rel.display());
            remove_temp(&wrap);
            return None;
        }
    }
    // `copy` = la source appartient à l'utilisateur : on n'y touche pas.
    let placed = if f.copy {
        std::fs::copy(p, &wrapped).is_ok()
    } else {
        std::fs::rename(p, &wrapped).is_ok() || std::fs::copy(p, &wrapped).is_ok()
    };
    let out = if placed {
        let imported = crate::others::import_other(f.conn, f.library, &id, &wrap, false, f.res_mode);
        if imported.is_none() {
            log::warn!("keep_unreadable_archive {id}: id already known, archive dropped");
        }
        imported
    } else {
        log::warn!("keep_unreadable_archive {}: could not stage", rel.display());
        None
    };
    remove_temp(&wrap);
    out
}

/// How many levels of nested archives are opened (§7.3), against a
/// pathological nesting; deeper, an archive is kept unopened.
const MAX_NESTING: u8 = 2;

/// Un seul reste isolé : archive imbriquée (extraite puis reclassée comme un
/// import à part entière, profondeur limitée à 2 contre une imbrication
/// pathologique) ou contenu déjà en clair (importé directement comme « autre
/// mod », `others::import_other` ne perd jamais rien non plus).
pub(super) fn import_leftover(
    f: &Filer,
    root: &Path,
    p: &Path,
    result: &mut ArchiveResult,
    depth: u8,
    // Mods connus, complété par ceux qui sortent d'une archive imbriquée : c'est
    // ce qui permet ensuite de rattacher à une voiture la notice livrée à côté
    // du zip qui la contenait.
    discovered: &mut Vec<(String, OwnerKind)>,
) {
    // Chemin relatif à la racine balayée, et non simple nom de fichier : c'est
    // lui qui donne sa destination au reste à l'activation (`others::place`
    // rejoue `ac.join(rel)`), et lui qui distingue deux restes homonymes dans
    // des dossiers différents. Avec le seul nom, `content/driver` atterrissait
    // à `AC\driver` — et un `driver/` à la racine de l'archive aurait pris le
    // même id.
    let raw = p.strip_prefix(root).unwrap_or(p);
    // Même correction que dans le balayage : un `driver/` à nu doit devenir
    // `content/driver` **aussi** quand le reste part en « autre mod », sinon la
    // destination dépendrait de la présence d'un mod voisin à qui le rattacher.
    let normalized = leftover_rel(raw, p);
    let rel: &Path = normalized.as_deref().unwrap_or(raw);

    if depth < MAX_NESTING && is_archive_file(p) {
        open_nested(f, root, p, rel, result, depth, discovered);
    } else {
        wrap_as_other(f, p, rel, result);
    }
}

/// Opens a nested archive and files what comes out of it as an import of its
/// own — or keeps it, unopened and inactive, when it cannot be read (§7.3).
fn open_nested(
    f: &Filer,
    root: &Path,
    p: &Path,
    rel: &Path,
    result: &mut ArchiveResult,
    depth: u8,
    discovered: &mut Vec<(String, OwnerKind)>,
) {
    // Archive imbriquée : son extension n'a pas à rester dans l'id des mods
    // qui en sortiront.
    let nested_name = format!("{}__{}", f.archive_name, rel.with_extension("").to_string_lossy());
    let Some(sevenzip) = &f.cfg.sevenzip_exe else {
        return;
    };
    let Some(extracted) = temp_dir_for(&format!("nested archive {}", p.display())) else {
        return;
    };
    // Une archive imbriquée peut peser autant que celle qui l'entoure (mods
    // CMRT-style). Sans ce signalement, la barre restait figée en fin d'item
    // sans rien dire de ce qu'elle attendait. Pas de pourcentage en
    // revanche : le nombre d'archives imbriquées n'est pas connu d'avance,
    // donc leur avancement ne se projette sur aucune part fiable de la
    // barre — une précision inventée serait pire que pas de précision.
    f.ctx.phase(PHASE_EXTRACT, rel.to_string_lossy().into_owned());
    match archive::extract(sevenzip, p, &extracted) {
        Ok(_) => file_nested(&f.nested(&nested_name), &extracted, result, depth, discovered),
        Err(e) => {
            // Archive illisible (corrompue, format exotique, protégée par mot
            // de passe) : elle disparaissait au nettoyage du temporaire, sans
            // trace ni recours — contraire à §7.3, « l'import ne jette rien ».
            //
            // Conservée telle quelle, mais **jamais activée** : c'est une
            // archive, et la déployer la poserait telle quelle dans le dossier
            // du jeu. Elle apparaît donc en « autre mod » inactif — visible,
            // récupérable, et sans rien mettre dans AC.
            log::warn!("nested archive {}: {e} — conservée inactive", p.display());
            if let Some(other) = keep_unreadable_archive(f, root, p) {
                result.others.push(other);
            }
        }
    }
    remove_temp(&extracted);
}

/// The content of an opened nested archive: the mods, skins and apps it
/// carries, then what surrounds them inside it — or, when it carries none, the
/// whole of it as one "other mod".
fn file_nested(
    f: &Filer,
    extracted: &Path,
    result: &mut ArchiveResult,
    depth: u8,
    discovered: &mut Vec<(String, OwnerKind)>,
) {
    let scan = match Scan::of(extracted, &super::known_track_ids(f.conn)) {
        Ok(scan) => scan,
        // Kept whole, inactive: a newer Pit Box, or the right screen, reads it.
        Err(key) => {
            log::warn!("nested archive {}: {key}, kept as it is", f.archive_name);
            if let Some(other) =
                crate::others::import_other(f.conn, f.library, f.archive_name, extracted, false, f.res_mode)
            {
                result.others.push(other);
            }
            return;
        }
    };
    if scan.is_empty() {
        // Nothing recognised, but archives inside it: opened before concluding,
        // as at the first level — `outer.zip` holding only `car.zip` used to be
        // filed whole, and the car never reached the library. Within the depth
        // limit only: past it, the archive is kept whole as before.
        if depth + 1 < MAX_NESTING && open_archives_within(f, None, depth + 1, extracted, result, discovered) {
            return;
        }
        file_opaque(f, extracted, result);
        return;
    }
    let owners = file_nested_mods(f, extracted, &scan, result, discovered);

    // What surrounds them inside the archive is swept like the first level —
    // same two roots, same owners rules — with the mods that came out of it as
    // owners: the CSP config delivered beside the car in the zip is that car's
    // extra. It used to become an "other mod" of its own, which outlived the
    // car. No pack: a nested archive's mods are filed without one.
    let mods = scan.mods();
    let mut consumed = consumed_paths(&mods, &scan.subs, &scan.apps);
    consumed.extend(scan.consumed());
    sweep_leftovers(
        f,
        None,
        depth + 1,
        extracted,
        &consumed,
        &owners,
        &mod_dirs_of(&mods),
        None,
        result,
    );
}

/// Files the mods, skins and apps found in a nested archive, and adds them to
/// the owners its neighbours may belong to. Returns those of this archive
/// alone, for the sweep of what surrounds them inside it. `root` is where the
/// nested archive was extracted.
fn file_nested_mods(
    f: &Filer,
    root: &Path,
    scan: &Scan,
    result: &mut ArchiveResult,
    discovered: &mut Vec<(String, OwnerKind)>,
) -> Vec<(String, OwnerKind)> {
    let (subs, apps) = (scan.subs.as_slice(), scan.apps.as_slice());
    let mut owners = Vec::new();
    for fm in &scan.found {
        if let Ok(imported) = process_found(
            f.conn,
            f.cfg,
            f.rules,
            f.library,
            f.archive_name,
            fm,
            false,
            None,
            None,
            false,
            ArchiveSource {
                declared: scan.declared(&fm.dir),
                ..Default::default()
            },
            // Contenu d'une archive imbriquée : rangé dans la queue
            // de la barre, qui n'a pas de part réservée par mod.
            &|_| {},
        ) {
            owners.push((imported.id_interne.clone(), fm.kind.into()));
            result.mods.push(imported);
        }
    }
    auto_activate(f.conn, f.cfg, &result.mods);
    if !subs.is_empty() {
        result.subs.extend(crate::submods::import_subs(
            f.conn,
            f.cfg,
            f.library,
            f.archive_name,
            subs,
            false,
            f.res_mode,
        ));
    }
    scan.file_attached(f.conn, f.cfg, f.library, f.archive_name, false, f.res_mode, result);
    if !apps.is_empty() {
        // Same rule as at the first level (§8.4): an app held in a newer or
        // unknown edition is parked and asked.
        let filed = crate::apps::import_apps(f.conn, f.cfg, f.library, f.archive_name, root, apps, false, f.res_mode);
        result.pending += filed.parked.len();
        let imported_apps = filed.imported;
        auto_activate_apps(f.conn, f.cfg, &imported_apps);
        // Propriétaires possibles, comme les voitures : la notice
        // livrée à côté d'une app appartient à cette app (§4.5.2).
        owners.extend(imported_apps.iter().map(|a| (a.name.clone(), OwnerKind::App)));
        result.apps.extend(imported_apps);
    }
    discovered.extend(owners.iter().cloned());
    owners
}

/// A nested archive that carries no mod: one "other mod" of its own, installed
/// unless it replaces files of the base game.
fn file_opaque(f: &Filer, extracted: &Path, result: &mut ArchiveResult) {
    // Composant optionnel (§4.6bis) : deux signaux **ensemble**.
    // L'auteur l'a emballé à part — personne ne zippe un
    // sous-dossier de son propre mod par accident — **et** ça
    // remplace des fichiers du jeu de base, donc ça déborde
    // largement du mod. Aucun des deux ne suffit : une archive
    // imbriquée porte très souvent le mod principal (racine réduite
    // à un readme + un zip), et remplacer du jeu de base est le
    // quotidien de mods parfaitement obligatoires (shaders, fonts).
    //
    // Mesuré avant l'import, qui déplace `extracted`.
    let replaced = crate::others::game_files_replaced(f.conn, f.cfg, extracted);
    let Some(mut other) = crate::others::import_other(f.conn, f.library, f.archive_name, extracted, false, f.res_mode)
    else {
        log::warn!(
            "nested archive {}: id already known, its content dropped",
            f.archive_name
        );
        return;
    };
    if replaced > 0 {
        // Rangé en bibliothèque — l'import ne jette rien — mais
        // laissé **inactif** : aucun des deux défauts n'est sûr
        // (installer efface des fichiers du jeu partout ; ne pas
        // installer peut faire doublonner l'affichage du mod),
        // donc c'est l'utilisateur qui tranche, en fin de lot.
        other.optional = true;
        other.game_files_replaced = replaced;
    } else if let Err(e) = crate::others::activate_other(f.conn, f.cfg, &other.id) {
        log::warn!("auto_activate_other {}: {e}", other.id);
    }
    result.others.push(other);
}

/// Imports a plain leftover as an "other mod" of its own, and activates it.
fn wrap_as_other(f: &Filer, p: &Path, rel: &Path, result: &mut ArchiveResult) {
    let nested_name = format!("{}__{}", f.archive_name, rel.to_string_lossy());
    // `p` est un reste isolé (fichier OU dossier, ex. `extension/` livré à
    // plat à côté d'une app) : enveloppé dans un temp dir qui reconstitue son
    // **chemin relatif à la racine balayée** avant d'appeler
    // `others::import_other`. `others::place` rejoue ensuite ce chemin depuis
    // cette racine (`ac.join(rel)`) — d'où deux exigences :
    //   - sans enveloppe du tout, `extension/` pris comme racine atterrirait à
    //     `ac/config/...` au lieu d'`ac/extension/config/...` ;
    //   - avec une enveloppe réduite au seul nom, `content/driver` atterrissait
    //     à `ac/driver` au lieu d'`ac/content/driver` (bug réel : le pilote du
    //     Lanzo jonctionné à la racine d'AC, donc invisible pour le jeu).
    let Some(wrap) = temp_dir_for(&format!("leftover {}", rel.display())) else {
        return;
    };
    let wrapped = wrap.join(rel);
    if let Some(parent) = wrapped.parent() {
        if let Err(e) = std::fs::create_dir_all(parent) {
            log::warn!("import_leftover {}: create wrap dir: {e}", rel.display());
            remove_temp(&wrap);
            return;
        }
    }
    let placed = if p.is_dir() {
        if f.copy {
            archive::copy_dir(p, &wrapped).is_ok()
        } else {
            archive::move_dir(p, &wrapped).is_ok()
        }
    } else if f.copy {
        // `copy` = la source appartient à l'utilisateur (import d'un dossier
        // qu'il désigne, pas d'une extraction temporaire) : on n'y touche pas.
        // Le `rename` inconditionnel d'avant retirait ses fichiers isolés de
        // son propre dossier — un import « en copie » qui déplaçait quand même.
        std::fs::copy(p, &wrapped).is_ok()
    } else {
        std::fs::rename(p, &wrapped).is_ok() || std::fs::copy(p, &wrapped).is_ok()
    };
    if !placed {
        log::warn!("import_leftover {}: could not stage leftover", rel.display());
    } else if let Some(other) = crate::others::import_other(f.conn, f.library, &nested_name, &wrap, false, f.res_mode) {
        if let Err(e) = crate::others::activate_other(f.conn, f.cfg, &other.id) {
            log::warn!("auto_activate_other {}: {e}", other.id);
        }
        result.others.push(other);
    } else {
        // Id déjà connu : `import_other` ne remplace jamais (§7.3). Sans cette
        // trace, le reste disparaissait au nettoyage de `wrap` sans laisser le
        // moindre indice — c'est ce qui rendait la collision d'id indétectable.
        log::warn!("import_leftover {}: id already known, leftover dropped", nested_name);
    }
    remove_temp(&wrap);
}
