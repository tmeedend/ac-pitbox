//! Filing one mod found in an archive or a folder (§4.2–§4.4): what the
//! folder says of itself, whether it stands alone (§4.3bis), what it is to
//! the mod already there under its id — the same files, a mod of the
//! showcase coming back, an update, a layer, a question — and then the
//! library and the overlay.
//!
//! Out of `importer.rs`, where `process_found` had grown into one function of
//! 618 lines. **The order of the questions is the rule** (a duplicate is
//! recognised before a layer is laid, a fragment is never an update…), so the
//! orchestrator below reads as that order and each answer is a function of
//! its own. The comments are those of the original function, moved with the
//! code they explain.

use std::path::{Path, PathBuf};

use chrono::Local;
use rusqlite::Connection;
use uuid::Uuid;

use super::{
    classify_diff, incoming_name, layer_name, source_size, unique_dir, version_folder_name, ArchiveSource,
    FuzzyConflict, ImportClass, ImportedMod,
};
use crate::config::AppConfig;
use crate::fragment::Host;
use crate::identity::DiffStats;
use crate::layers::Twin;
use crate::modscan::{self, ModKind};
use crate::overlay::ModRow;
use crate::resources::ExtractionMode;
use crate::rules::Rules;
use crate::share::{Item, Kind};
use crate::usermeta::EntityKind;
use crate::{harmonize, identity, inspect, layers, uijson};

/// The answers to "is it an update of that layer?" (§4.3): lay it beside, or
/// replace the layer whose id follows.
const LAYER_ADD_DECISION: &str = "layer_add";
const LAYER_REPLACE_DECISION: &str = "layer_replace:";

/// What an incoming folder with the same signature is compared with: the files
/// of a mod's active version in the library (`active_content_differs`).
pub(super) struct ActiveVersion {
    dir: PathBuf,
    /// The car's original `sfx/` while a sound mod is switched on: the `sfx/`
    /// of `dir` is then the mod's, not what the car was imported with.
    original_sfx: Option<PathBuf>,
}

/// The active version of a mod in the library. `None` for a mod with no active
/// version - nothing to compare, and not worth a line in the log - and for a
/// path that cannot be resolved, which is.
pub(super) fn active_version(conn: &Connection, cfg: &AppConfig, id: &str) -> Option<ActiveVersion> {
    match crate::overlay::active_library_path(conn, id) {
        Ok(None) => None,
        Ok(Some(path)) => {
            let dir = crate::libpath::resolve(cfg.library_path.as_deref(), &path);
            if dir.is_none() {
                log::warn!("duplicate check of {id}: the library path {path} does not resolve, kept as a duplicate");
            }
            dir.map(|dir| ActiveVersion {
                dir,
                original_sfx: crate::submods::original_sfx_while_a_sound_is_on(conn, cfg, id),
            })
        }
        Err(e) => {
            log::warn!("duplicate check of {id}: active version unread ({e}), kept as a duplicate");
            None
        }
    }
}

/// Whether the incoming folder differs from the files of the `active` version
/// (`identity::content_differs`), for a mod whose signature already matches it.
/// A car whose sound was switched is compared by the original `sfx/` it was
/// imported with, not by the mod's.
///
/// `false` - "no, treat it as the duplicate the signature says" - also when
/// `active` cannot be read (disk unplugged, folder moved, original sound
/// gone). Not being able to read must not turn every re-import into an update;
/// it is logged, so that a user who reports one can be diagnosed.
pub(super) fn differs_from_active(id: &str, incoming: &Path, active: &ActiveVersion) -> bool {
    let compared = match &active.original_sfx {
        Some(original) => identity::content_differs_with_original_sfx(incoming, &active.dir, original),
        None => identity::content_differs(incoming, &active.dir),
    };
    compared.unwrap_or_else(|e| {
        log::warn!(
            "duplicate check of {id}: {} not compared ({e}), kept as a duplicate",
            active.dir.display()
        );
        false
    })
}

/// [`active_version`] then [`differs_from_active`], for the import itself.
fn active_content_differs(conn: &Connection, cfg: &AppConfig, id: &str, incoming: &Path) -> bool {
    active_version(conn, cfg, id).is_some_and(|active| differs_from_active(id, incoming, &active))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn process_found(
    conn: &Connection,
    cfg: &AppConfig,
    rules: &Rules,
    library: &Path,
    archive_name: &str,
    fm: &modscan::FoundMod,
    copy: bool,
    // Source de pack commune (§4.4) si l'import contient plusieurs mods.
    pack: Option<&str>,
    // Décision utilisateur pour un cas ambigu (§4.4) : "update" | "extension".
    decision: Option<&str>,
    // Import unitaire (true) : bloque et demande sur cas ambigu. Import en masse
    // (false) : jamais de blocage, un cas ambigu retombe sur le défaut sûr.
    block_ambiguous: bool,
    source: ArchiveSource<'_>,
    // Avancement du rangement de CE mod, dans [0,1] (§4.2bis). Une simple
    // fonction plutôt que le contexte de progression : `process_found` n'a pas
    // à connaître les bandes de la barre ni le rang de l'item dans le lot.
    on_progress: &dyn Fn(f64),
) -> Result<ImportedMod, String> {
    let filing = Filing {
        conn,
        cfg,
        rules,
        library,
        archive_name,
        fm,
        copy,
        pack,
        decision,
        block_ambiguous,
        source,
        on_progress,
    };
    let key = match filing.declared_layer() {
        Some(item) => item.id.clone(),
        None => incoming_name(&fm.dir, archive_name),
    };
    let done = filing.file()?;
    if let (Some(item), "IMPORT" | "UPDATE_REPLACE" | "DUPLICATE" | "REHYDRATED") =
        (filing.declared_mod(), done.outcome.as_str())
    {
        crate::overlay::learn_about(conn, EntityKind::Mod, &done.id_interne, item);
        filing.learn_translations(&done.id_interne, item);
    }
    Ok(ImportedMod {
        decision_key: Some(key),
        ..done
    })
}

impl Filing<'_> {
    /// Keeps the description's translations the manifest brought (PITBOX§2.2).
    /// Best-effort, as `learn_about`: the mod is filed.
    fn learn_translations(&self, id: &str, item: &Item) {
        let Some(said) = &item.translations else { return };
        let learn = || -> rusqlite::Result<()> {
            let Some(m) = crate::overlay::get_mod(self.conn, id)? else {
                return Ok(());
            };
            let native = crate::library::native_description(self.conn, self.cfg, &m);
            crate::overlay::learn_description_translations(self.conn, id, native.as_deref(), said)
        };
        if let Err(e) = learn() {
            log::warn!("translations of {id}: not kept: {e}");
        }
    }

    /// The manifest's line on this folder, when it is a car or a track
    /// (PITBOX§6.2): a whole mod, no matter what it looks like.
    fn declared_mod(&self) -> Option<&Item> {
        self.source.declared.filter(|i| i.kind != Kind::Layer)
    }

    /// Same, when it is a layer: its host is written, never guessed.
    fn declared_layer(&self) -> Option<&Item> {
        self.source.declared.filter(|i| i.kind == Kind::Layer)
    }

    /// What a layer is remembered under: its own name when it is declared, or
    /// the archive's, all the extras of one archive having the same.
    fn label(&self) -> &str {
        self.declared_layer().map_or(self.archive_name, |i| &i.name)
    }

    fn file(&self) -> Result<ImportedMod, String> {
        let incoming = self.read_incoming()?;
        if let Some(done) = self.fragment_without_host(&incoming)? {
            return Ok(done);
        }
        // --- Résolution d'identité (§4.2/§4.4) ---
        let existing = crate::overlay::get_mod(self.conn, &incoming.id_interne).map_err(|e| e.to_string())?;
        if let Some(existing) = &existing {
            if let Some(done) = self.over_existing(&incoming, existing)? {
                return Ok(done);
            }
        }
        self.new_version(incoming, existing.is_some())
    }
}

/// Everything `process_found` was handed, so that each step takes `&self`
/// rather than a dozen arguments again.
struct Filing<'a> {
    conn: &'a Connection,
    cfg: &'a AppConfig,
    rules: &'a Rules,
    library: &'a Path,
    archive_name: &'a str,
    fm: &'a modscan::FoundMod,
    copy: bool,
    pack: Option<&'a str>,
    decision: Option<&'a str>,
    block_ambiguous: bool,
    source: ArchiveSource<'a>,
    on_progress: &'a dyn Fn(f64),
}

/// What the incoming folder says of itself, read once, before any decision —
/// read-only, nothing is written until a step decides to.
struct Incoming {
    folder_name: String,
    host: Host,
    is_fragment: bool,
    id_interne: String,
    source_name: Option<String>,
    ui: uijson::UiInfo,
    kind_str: String,
    brand: String,
    name: String,
    res_mode: ExtractionMode,
    signature: String,
    id_hash: String,
    now: String,
    csp: Vec<String>,
    skins: Vec<String>,
    layouts: Vec<String>,
    published_at: Option<String>,
}

impl Incoming {
    /// The report of a step that stops here, under the mod's identity; the
    /// step fills in what it knows on top (`..incoming.report("…")`).
    fn report(&self, outcome: &str) -> ImportedMod {
        ImportedMod {
            id_interne: self.id_interne.clone(),
            kind: self.kind_str.clone(),
            display_name: Some(self.name.clone()),
            outcome: outcome.into(),
            version_label: self.ui.version.clone(),
            ..Default::default()
        }
    }

    /// Same, for a fragment that is not filed under its host: the report
    /// names the folder that came in.
    fn fragment_report(&self, outcome: &str) -> ImportedMod {
        ImportedMod {
            id_interne: self.folder_name.clone(),
            fragment: true,
            ..self.report(outcome)
        }
    }

    /// The counts of a comparison, as the report shows them.
    fn counted(&self, outcome: &str, diff: Option<DiffStats>) -> ImportedMod {
        ImportedMod {
            added_count: diff.map(|d| d.added),
            overwritten_count: diff.map(|d| d.overwritten),
            existing_total: diff.map(|d| d.existing_total),
            ..self.report(outcome)
        }
    }
}

impl Filing<'_> {
    fn read_incoming(&self) -> Result<Incoming, String> {
        let fm = self.fm;
        let folder_name = incoming_name(&fm.dir, self.archive_name);
        if folder_name.is_empty() {
            return Err(crate::errors::UNNAMED_MOD_FOLDER.into());
        }

        // --- Fragment ou mod ? (§4.3bis) ---
        //
        // L'identité d'un mod, c'était le nom de son dossier et rien d'autre. Un
        // dossier nommé d'après son auteur (`Mike08_santamonica01`) ne rencontrait
        // donc jamais l'arbitrage mise à jour / couche ci-dessous : il devenait un
        // circuit de plus, que le jeu ne peut pas charger faute de géométrie.
        // `fragment::resolve` répond d'abord à la vraie question — ce dossier
        // tient-il debout seul ? — avant celle de son identité.
        let host = match self.source.declared {
            Some(Item {
                kind: Kind::Layer,
                original: Some(o),
                ..
            }) => match crate::overlay::mod_exists(self.conn, &o.id).map_err(|e| e.to_string())? {
                true => Host::Known(o.id.clone()),
                false => Host::Missing(o.id.clone()),
            },
            Some(_) => Host::SelfStanding,
            None => crate::fragment::resolve(self.conn, self.cfg, fm.kind, &fm.dir),
        };
        let is_fragment = host != Host::SelfStanding;
        // Un fragment rattaché prend l'identité de son hôte : c'est ce qui le fait
        // entrer dans le chemin « couche » plus bas, au lieu de créer une entrée.
        let id_interne = match &host {
            Host::Known(id) => id.clone(),
            _ => folder_name.clone(),
        };
        let source_name = is_fragment.then(|| match self.declared_layer() {
            Some(item) => item.name.clone(),
            None => folder_name.clone(),
        });

        let mut ui = match fm.kind {
            ModKind::Car => uijson::read_car(&fm.dir),
            ModKind::Track => uijson::read_track(&fm.dir),
        }
        .unwrap_or_default();
        // Many authors leave these out of `ui_*.json`: the manifest says them.
        if let Some(item) = self.declared_mod() {
            ui.author = ui.author.or_else(|| item.about.author.clone());
            ui.version = ui.version.or_else(|| item.about.version.clone());
        }

        let kind_str = format!("{:?}", fm.kind); // "Car" | "Track"
        let brand = ui.brand.clone().unwrap_or_default();
        // Circuit : racine commune de ses layouts (§5bis.3), pas le nom du premier
        // d'entre eux — `ui.name` vaut ici « Highlands Drift » pour un circuit qui
        // s'appelle « Highlands ».
        let name = match fm.kind {
            ModKind::Track => uijson::read_track_name(&fm.dir),
            ModKind::Car => ui.name.clone(),
        }
        .unwrap_or_else(|| id_interne.clone());
        // Extraction des fichiers annexes (§4.5.2) : réglage global, jamais reposé
        // à chaque import.
        let res_mode = ExtractionMode::parse(&self.cfg.prefs.resource_extraction_mode);
        let signature = identity::content_signature(&fm.dir);
        let id_hash = identity::identity_hash(&id_interne, &brand, &name);
        let now = Local::now().to_rfc3339();

        // Features lues à la volée (lecture seule).
        let csp = inspect::csp_features(&fm.dir);
        let skins = match fm.kind {
            ModKind::Car => inspect::car_skins(&fm.dir),
            ModKind::Track => Vec::new(),
        };
        let layouts = match fm.kind {
            ModKind::Track => inspect::track_layouts(&fm.dir),
            ModKind::Car => Vec::new(),
        };
        // Date de publication estimée (§7.1), lue sur les fichiers avant rangement.
        let published_at = inspect::estimate_published_at(&fm.dir);

        Ok(Incoming {
            folder_name,
            host,
            is_fragment,
            id_interne,
            source_name,
            ui,
            kind_str,
            brand,
            name,
            res_mode,
            signature,
            id_hash,
            now,
            csp,
            skins,
            layouts,
            published_at,
        })
    }

    /// A fragment whose host is not here: asked, parked, or let through to be
    /// imported as a mod (`None`).
    ///
    /// --- Fragment dont l'hôte n'est pas là (§4.3bis) ---
    ///
    /// Rien à composer : l'hôte n'existe pas. Poser le fragment comme un mod
    /// donnerait l'entrée fantôme qu'on cherche justement à éviter, alors on
    /// demande — et par défaut on propose de ne pas importer. En import de
    /// masse, où l'on ne peut pas demander, le défaut sûr est de **garder** :
    /// la couche est rangée sous l'id attendu, sans rien poser dans le jeu, et
    /// l'hôte la reprendra le jour où il arrivera (`compose::recompose` lit les
    /// couches par `parent_id`, que le mod existe ou non). Même parti que
    /// `submods::sounds::resolve_sound_parent` pour un son dont la voiture manque :
    /// ranger au bon endroit pour le jour où il y aura quelque chose dessous.
    fn fragment_without_host(&self, incoming: &Incoming) -> Result<Option<ImportedMod>, String> {
        match &incoming.host {
            Host::Missing(host_id) => {
                // The next version of a layer that already waits (PITBOX§6.2).
                if let Some(layer) = self
                    .known_layer(host_id)?
                    .filter(|_| self.decision != Some("standalone"))
                {
                    self.refill(incoming, &layer, None)?;
                    return Ok(Some(ImportedMod {
                        host_id: Some(host_id.clone()),
                        ..incoming.fragment_report("PARKED")
                    }));
                }
                let park = match self.decision {
                    Some("standalone") => false,
                    Some("park") => true,
                    // Import unitaire : on ne décide pas à la place de l'utilisateur.
                    _ if self.block_ambiguous => {
                        return Ok(Some(ImportedMod {
                            host_id: Some(host_id.clone()),
                            ..incoming.fragment_report("HOST_MISSING")
                        }));
                    }
                    _ => true,
                };
                if park {
                    // The same files already wait for that host: nothing to add.
                    if let Twin::Same(l) = layers::twin_of(
                        self.conn,
                        self.library,
                        host_id,
                        self.fm.kind.into(),
                        &self.fm.dir,
                        self.label(),
                    )? {
                        if !l.is_skeleton() {
                            self.learn_layer(&l.id);
                            return Ok(Some(ImportedMod {
                                host_id: Some(host_id.clone()),
                                ..incoming.fragment_report("PARKED")
                            }));
                        }
                    }
                    let (layer_id, resources_extracted) = layers::store_layer(
                        self.conn,
                        self.library,
                        host_id,
                        self.fm.kind.into(),
                        &self.layer_folder(),
                        &self.fm.dir,
                        self.copy,
                        &DiffStats::default(),
                        self.label(),
                        incoming.res_mode,
                    )?;
                    let optional = self.settle_layer(&layer_id)?;
                    return Ok(Some(ImportedMod {
                        resources_extracted,
                        optional,
                        layer_id: Some(layer_id),
                        host_id: Some(host_id.clone()),
                        ..incoming.fragment_report("PARKED")
                    }));
                }
                Ok(None)
            }
            // Aucun id à attendre : impossible de ranger la couche « quelque part ».
            // Il ne reste que le choix entre renoncer et importer tel quel —
            // c'est-à-dire l'ancien comportement, assumé cette fois.
            Host::Unknown if self.block_ambiguous && self.decision.is_none() => {
                Ok(Some(incoming.fragment_report("HOST_UNKNOWN")))
            }
            _ => Ok(None),
        }
    }

    /// Content aimed at an id already known: decide update vs layer/extension
    /// BEFORE acting (§4.4), so that a false "update" never destroys content.
    /// `None` = it is an update, filed as a new version by `new_version`.
    fn over_existing(&self, incoming: &Incoming, existing: &ModRow) -> Result<Option<ImportedMod>, String> {
        let (conn, cfg, fm) = (self.conn, self.cfg, self.fm);
        let id_interne = &incoming.id_interne;

        // The archive of a version in the showcase (ESPACE§7.3): its files
        // come back into that very version, instead of the duplicate the
        // signature would otherwise make of it — a skeleton keeps the
        // signature of its complete files, precisely for this.
        if let Some(v) = crate::overlay::version_by_signature(conn, id_interne, &incoming.signature)
            .map_err(|e| e.to_string())?
            .filter(|v| v.is_skeleton())
        {
            let back = crate::showcase::rehydrate(
                conn,
                cfg,
                self.library,
                fm.kind,
                &v,
                &fm.dir,
                !self.copy,
                incoming.res_mode,
                self.source,
                self.on_progress,
            )?;
            return Ok(Some(ImportedMod {
                version_label: v.version_label,
                resources_extracted: back.resources_extracted,
                missing_files: back.missing.len(),
                ..incoming.report("REHYDRATED")
            }));
        }

        // Identical re-import: same id, same signature AND same files - neither
        // a version nor a layer (no false "update" when the same archive comes
        // back). The signature only looks at `.kn5`/`.acd` files: without the
        // comparison below, an update touching only `ui_car.json`, a
        // `data/*.ini` or some skins was taken for a duplicate, without a word.
        let active_sig = crate::overlay::active_signature(conn, id_interne).map_err(|e| e.to_string())?;
        if active_sig.as_deref() == Some(incoming.signature.as_str())
            && !active_content_differs(conn, cfg, id_interne, &fm.dir)
        {
            return Ok(Some(incoming.report("DUPLICATE")));
        }

        // Mod installé hors Pit Box (§8.2) : **rien n'est écrit**. Le
        // dossier de `content/` est à l'utilisateur, l'app ne l'a pas mis là.
        // Le classer en extension — ce que faisait la branche `is_stock`
        // ci-dessous, qui ramassait tout ce qui traînait dans `content/` —
        // revenait à sauvegarder puis **effacer** son vrai dossier pour
        // reconstruire un composé à la place, sans le lui dire. Le décompte
        // est calculé quand même : c'est ce qui permet au rapport de dire de
        // quoi il s'agit avant qu'il décide.
        if existing.is_unmanaged {
            return Ok(Some(incoming.counted("UNMANAGED", self.diff_against_game(id_interne))));
        }

        let (class, diff) = self.classify(id_interne, existing)?;

        // La décision explicite de l'utilisateur (§4.4) prime sur l'auto-classement.
        let resolved = match self.decision {
            Some("update") => ImportClass::Update,
            Some("extension") => ImportClass::Extension,
            // Asked about a layer already here: a layer it is.
            Some(d) if d == LAYER_ADD_DECISION || d.starts_with(LAYER_REPLACE_DECISION) => ImportClass::Extension,
            // The manifest says it is that mod's next version (PITBOX§6.2) —
            // unless someone else signs it. Base content is never replaced.
            _ if self.declared_mod().is_some() && !existing.is_stock => {
                if self.same_author_as_active(incoming, existing)? {
                    ImportClass::Update
                } else {
                    ImportClass::Ambiguous
                }
            }
            _ => class,
        };
        // Sauf pour un fragment (§4.3bis) : **jamais** de mise à jour. Il n'a
        // pas de géométrie, ou pas toute — remplacer la base par lui la rendrait injouable,
        // et c'est le seul cas où le décompte de fichiers peut mentir (un
        // fragment qui ne fait que retoucher des `ui/` recouvre proportionnellement
        // beaucoup d'un circuit qui en a peu). Même règle absolue que `is_stock`.
        let resolved = if incoming.is_fragment {
            ImportClass::Extension
        } else {
            resolved
        };

        match resolved {
            // Poursuit vers le chemin UPDATE_REPLACE (`new_version`).
            ImportClass::Update => Ok(None),
            ImportClass::Extension => self.as_layer(incoming, diff).map(Some),
            ImportClass::Ambiguous | ImportClass::Rebuild if self.block_ambiguous => {
                // Rien écrit : on attend le choix de l'utilisateur (§4.4).
                Ok(Some(incoming.counted("AMBIGUOUS", diff)))
            }
            // Nobody to ask (bulk import): what it always was (§4.3).
            ImportClass::Rebuild => Ok(None),
            // Import en masse : défaut sûr = extension (jamais destructif).
            ImportClass::Ambiguous => self.as_layer(incoming, diff).map(Some),
        }
    }

    fn same_author_as_active(&self, incoming: &Incoming, existing: &ModRow) -> Result<bool, String> {
        let version = match &existing.active_version_id {
            Some(id) => crate::overlay::get_version(self.conn, id).map_err(|e| e.to_string())?,
            None => None,
        };
        let known = version.and_then(|v| v.author);
        Ok(crate::overlay::same_author(
            known.as_deref(),
            incoming.ui.author.as_deref(),
        ))
    }

    /// The incoming files compared with the base game's own folder for this
    /// id (`content/<type>s/<id>`), when there is one.
    fn diff_against_game(&self, id_interne: &str) -> Option<DiffStats> {
        self.cfg.ac_install_path.as_ref().and_then(|ac| {
            let base = ac.join("content").join(self.fm.kind.content_folder()).join(id_interne);
            base.is_dir().then(|| identity::diff_content(&self.fm.dir, &base))
        })
    }

    /// Update, layer or question, from the file counts — before the user's
    /// decision and the fragment rule, which the caller applies on top.
    fn classify(&self, id_interne: &str, existing: &ModRow) -> Result<(ImportClass, Option<DiffStats>), String> {
        // Règle absolue (§4.4) : le contenu de base Kunos (is_stock) ne reçoit
        // JAMAIS de remplacement — toujours une couche par-dessus. Sinon,
        // comparer les fichiers pour classer update / extension / ambigu.
        if existing.is_stock {
            // Toujours une extension (règle absolue). On calcule néanmoins le
            // décompte pour l'affichage, en comparant au dossier de base Kunos
            // (content/<type>s/<id>) : le stock n'a pas de version bibliothèque.
            return Ok((ImportClass::Extension, self.diff_against_game(id_interne)));
        }
        let active_dir = crate::overlay::active_library_path(self.conn, id_interne)
            .map_err(|e| e.to_string())?
            .and_then(|p| crate::libpath::resolve(self.cfg.library_path.as_deref(), &p));
        let diff = if existing.showcase {
            // A mod in the showcase (ESPACE§7.3, ESPACE§7.5): compared with what its
            // version held before its files went, as its manifest says — not
            // with its skeleton, next to which almost everything looks new. A
            // complete archive is then an update, the skeleton staying in the
            // timeline, and a layer (a new layout, a texture pack) stays a
            // layer.
            let original = active_dir
                .map(|dir| crate::skeleton::original_files(&dir))
                .unwrap_or_default();
            identity::diff_against(&self.fm.dir, &original)
        } else {
            match active_dir {
                Some(active_path) => identity::diff_content(&self.fm.dir, &active_path),
                // Pas de dossier de base à comparer : on ne peut pas prouver que
                // c'est une extension → comportement historique (mise à jour).
                None => DiffStats::default(),
            }
        };
        Ok((classify_diff(&diff), Some(diff)))
    }

    /// Lays the incoming files as a layer on the existing mod, whose base is
    /// never touched (§4.3) — or finds that this layer is already there.
    ///
    /// The very same files are a duplicate: real report, two imports of
    /// `spa2022-release_V1-03.rar` made two layers. A layer that only looks
    /// like one of the host's (`layers::twin_of`) is a question, never a
    /// replacement: `spa.zip` is the name of many extensions of Spa. With
    /// nobody to ask (bulk import) both stay, and the report says so — a
    /// double is removed in a click, an extension deleted is lost.
    fn as_layer(&self, incoming: &Incoming, diff: Option<DiffStats>) -> Result<ImportedMod, String> {
        let kind = self.fm.kind.into();
        let id_interne = &incoming.id_interne;
        let about = |outcome: &str, diff| ImportedMod {
            fragment: incoming.is_fragment,
            source_name: incoming.source_name.clone(),
            ..incoming.counted(outcome, diff)
        };
        let twin = layers::twin_of(self.conn, self.library, id_interne, kind, &self.fm.dir, self.label())?;
        let likely = match twin {
            // It followed its host into the showcase and comes back into its
            // own row (ESPACE§7.5): same id, name, notes, place in the order
            // and switch. Not REHYDRATED: that one offers to activate the
            // mod, and a layer's host may well still be in the showcase.
            Twin::Same(layer) if layer.is_skeleton() => {
                self.refill(incoming, &layer, diff)?;
                return Ok(about("LAYER_REHYDRATED", None));
            }
            Twin::Same(layer) => {
                self.learn_layer(&layer.id);
                return Ok(about("LAYER_DUPLICATE", None));
            }
            Twin::Likely(l) => Some(l),
            Twin::None => None,
        };
        // Same identifier in the manifest: that layer's next version, whatever
        // its files and its name became (PITBOX§6.2). Two identifiers: two
        // works, however alike.
        let mut likely = likely;
        if let Some(item) = self.declared_layer() {
            let text = |e: rusqlite::Error| e.to_string();
            if let Some(layer) = self.known_layer(id_interne)? {
                self.refill(incoming, &layer, diff)?;
                return Ok(about("LAYER_REPLACE", diff));
            }
            if let Some(l) = &likely {
                let uid = crate::overlay::content_about(self.conn, EntityKind::Layer, &l.layer_id)
                    .map_err(text)?
                    .uid;
                if uid.is_some_and(|uid| uid != item.id) {
                    likely = None;
                }
            }
        }
        if let Some(target) = self.decision.and_then(|d| d.strip_prefix(LAYER_REPLACE_DECISION)) {
            let layer = crate::overlay::list_layers(self.conn, id_interne, kind)
                .map_err(|e| e.to_string())?
                .into_iter()
                .find(|l| l.id == target)
                .ok_or(crate::errors::LAYER_NOT_FOUND)?;
            self.refill(incoming, &layer, diff)?;
            return Ok(about("LAYER_REPLACE", diff));
        }
        if likely.is_some() && self.block_ambiguous && self.decision != Some(LAYER_ADD_DECISION) {
            return Ok(ImportedMod {
                twin: likely,
                ..about("LAYER_TWIN", diff)
            });
        }
        let (layer_id, resources_extracted) = self.store_layer(incoming, diff)?;
        let optional = self.settle_layer(&layer_id)?;
        // Couche active par défaut : composer tout de suite pour qu'elle
        // apparaisse en jeu (§4.4). Best-effort, comme auto_activate.
        self.recompose(id_interne);
        Ok(ImportedMod {
            resources_extracted,
            optional,
            layer_id: Some(layer_id),
            twin: likely.filter(|_| !self.block_ambiguous),
            ..about("EXTENSION", diff)
        })
    }

    /// The layer of `host` whose identifier the manifest gives this one.
    fn known_layer(&self, host: &str) -> Result<Option<crate::overlay::LayerRow>, String> {
        let text = |e: rusqlite::Error| e.to_string();
        let Some(item) = self.declared_layer() else {
            return Ok(None);
        };
        let Some(id) = crate::overlay::known_as(self.conn, EntityKind::Layer, item).map_err(text)? else {
            return Ok(None);
        };
        let layers = crate::overlay::list_layers(self.conn, host, self.fm.kind.into()).map_err(text)?;
        Ok(layers.into_iter().find(|l| l.id == id))
    }

    /// New files for a layer of the host, which keeps its id, name, notes,
    /// place in the order and switch.
    fn refill(
        &self,
        incoming: &Incoming,
        layer: &crate::overlay::LayerRow,
        diff: Option<DiffStats>,
    ) -> Result<(), String> {
        layers::refill_layer(
            self.conn,
            self.library,
            layer,
            &self.fm.dir,
            &diff.unwrap_or_default(),
            self.label(),
            incoming.res_mode,
            !self.copy,
        )?;
        self.learn_layer(&layer.id);
        // A host that is not here has nothing to lay it on.
        if matches!(incoming.host, Host::Missing(_)) {
            return Ok(());
        }
        self.recompose(&incoming.id_interne);
        Ok(())
    }

    fn learn_layer(&self, layer_id: &str) {
        if let Some(item) = self.declared_layer() {
            crate::overlay::learn_about(self.conn, EntityKind::Layer, layer_id, item);
        }
    }

    /// Keeps what the manifest says of a new layer, and leaves an option off
    /// until the user turns it on. Returns whether it is one.
    fn settle_layer(&self, layer_id: &str) -> Result<bool, String> {
        self.learn_layer(layer_id);
        let optional = self.declared_layer().is_some_and(|i| i.optional);
        if optional {
            crate::overlay::set_layer_active(self.conn, layer_id, false).map_err(|e| e.to_string())?;
        }
        Ok(optional)
    }

    fn layer_folder(&self) -> String {
        match self.declared_layer() {
            Some(item) => crate::share::pack::file_name(&item.name),
            None => layer_name(self.fm, self.archive_name),
        }
    }

    fn recompose(&self, id: &str) {
        if let Err(e) = crate::compose::recompose(self.conn, self.cfg, id) {
            log::warn!("recompose {id} after a layer: {e}");
        }
    }

    /// Stores the incoming files as a new layer of the existing mod, named
    /// after the incoming folder or the archive.
    fn store_layer(&self, incoming: &Incoming, diff: Option<DiffStats>) -> Result<(String, usize), String> {
        layers::store_layer(
            self.conn,
            self.library,
            &incoming.id_interne,
            self.fm.kind.into(),
            &self.layer_folder(),
            &self.fm.dir,
            self.copy,
            diff.as_ref().unwrap_or(&DiffStats::default()),
            self.label(),
            incoming.res_mode,
        )
    }

    /// Files the incoming folder as a new version — of a new mod, or of the
    /// existing one when it is an update — and writes the overlay.
    fn new_version(&self, incoming: Incoming, is_update: bool) -> Result<ImportedMod, String> {
        let conn = self.conn;
        let Incoming {
            id_interne,
            kind_str,
            name,
            ui,
            ..
        } = &incoming;

        let conflict = if is_update {
            None
        } else {
            crate::overlay::find_fuzzy(conn, kind_str, &incoming.brand, name, id_interne)
                .map_err(|e| e.to_string())?
                .into_iter()
                .next()
                .map(|m| FuzzyConflict {
                    existing_id: m.id_interne,
                    existing_name: m.display_name,
                })
        };
        let (dest, resources_extracted) = self.file_into_library(&incoming)?;
        let sound_off = self.record_version(&incoming, &dest)?;

        let outcome = if is_update { "UPDATE_REPLACE" } else { "IMPORT" };
        // Détails structurés (§ i18n) : rendus localisés côté front via `history.<key>`.
        let details = match (is_update, &ui.version) {
            (true, Some(v)) => serde_json::json!({ "key": "updated", "version": v }).to_string(),
            (true, None) => serde_json::json!({ "key": "updatedNoVersion" }).to_string(),
            (false, _) => serde_json::json!({ "key": "imported", "archive": self.archive_name }).to_string(),
        };
        crate::overlay::add_history(conn, id_interne, &incoming.now, outcome, &details).map_err(|e| e.to_string())?;

        Ok(ImportedMod {
            conflict,
            resources_extracted,
            // Un fragment qui arrive ici a été importé **comme mod** : hôte
            // introuvable et décision prise en ce sens (ou import de masse, où l'on
            // préfère un mod de trop à un contenu perdu). Le rapport doit le dire —
            // c'est la seule issue où l'entrée créée risque d'être injouable.
            fragment: incoming.is_fragment,
            sound_off,
            ..incoming.report(outcome)
        })
    }

    /// --- Rangement bibliothèque ---
    ///
    /// Copies or moves the incoming folder into a version folder of its own,
    /// reporting progress as it goes; returns where it landed and how many
    /// ancillary files went to the mod's resources.
    fn file_into_library(&self, incoming: &Incoming) -> Result<(PathBuf, usize), String> {
        let (fm, library) = (self.fm, self.library);
        let (id_interne, ui) = (&incoming.id_interne, &incoming.ui);
        let version_folder = version_folder_name(ui.version.as_deref(), &incoming.now);
        let dest = unique_dir(
            &library
                .join(fm.kind.content_folder())
                .join(id_interne)
                .join(&version_folder),
        );
        // Copie (préserve la source) ou déplacement adaptatif (rename / copie+suppr).
        // Fichiers annexes (§4.5.2) redirigés vers le dossier ressources du mod,
        // jamais dans le contenu de jeu, selon le réglage global.
        let resources_dest = crate::resources::resources_dir(library, fm.kind, id_interne);
        // Taille mesurée avant le rangement : c'est le dénominateur de la
        // progression. Un parcours de métadonnées de plus, négligeable devant la
        // copie qu'il sert à commenter.
        let total_bytes = source_size(&fm.dir).max(1);
        let copied = std::cell::Cell::new(0u64);
        let resources_extracted = crate::resources::file_mod_reported(
            &fm.dir,
            &dest,
            &resources_dest,
            incoming.res_mode,
            !self.copy,
            crate::resources::Source::ModFolder,
            &|bytes| {
                copied.set(copied.get() + bytes);
                (self.on_progress)((copied.get() as f64 / total_bytes as f64).min(1.0));
            },
        )?;
        Ok((dest, resources_extracted))
    }

    /// --- Écriture overlay ---
    ///
    /// The mod, its new version made active, and what the files of that
    /// version say: tech sheet, tags, country. Returns the sound mod taken off
    /// the version left, if one was on (§8.3).
    fn record_version(&self, incoming: &Incoming, dest: &Path) -> Result<Option<crate::submods::SoundOff>, String> {
        let (conn, fm) = (self.conn, self.fm);
        let Incoming {
            id_interne,
            kind_str,
            name,
            ui,
            ..
        } = incoming;
        let library_path = crate::libpath::to_relative(Some(self.library), dest);

        // Le journal (§4.6) décrit le **dernier** import de ce mod : réimporter un
        // mod corrigé doit effacer l'explication de l'import fautif, sinon la
        // fiche garderait indéfiniment à l'écran une décision qui n'a plus cours.
        // Effacé ici, avant le balayage des restes qui réenregistrera les nouvelles.
        crate::overlay::clear_decisions(conn, id_interne);
        crate::overlay::upsert_mod(
            conn,
            id_interne,
            kind_str,
            ui.brand.as_deref(),
            Some(name),
            &incoming.id_hash,
            ui.year,
            &incoming.now,
        )
        .map_err(|e| e.to_string())?;

        // Source de pack (§4.4) — uniquement quand l'import regroupe plusieurs mods.
        if self.pack.is_some() {
            crate::overlay::set_source(conn, id_interne, self.pack, None).map_err(|e| e.to_string())?;
        }

        let version_id = Uuid::new_v4().to_string();
        crate::overlay::insert_version(
            conn,
            &version_id,
            id_interne,
            ui.version.as_deref(),
            ui.author.as_deref(),
            &incoming.now,
            &library_path,
            Some(self.archive_name),
            &incoming.signature,
            &incoming.csp,
            &incoming.skins,
            &incoming.layouts,
            &ui.tags,
            incoming.published_at.as_deref(),
        )
        .map_err(|e| e.to_string())?;

        // Archive/dossier source conservé (§10/§11), s'il y en a un pour cet import.
        if let Some(kept) = self.source.kept {
            crate::overlay::set_kept_archive(conn, &version_id, kept).map_err(|e| e.to_string())?;
        }
        if let Some(origin) = self.source.origin {
            crate::overlay::set_version_origin(conn, &version_id, origin).map_err(|e| e.to_string())?;
        }

        // Taille sur disque (§10) : calculée maintenant, le dossier final venant
        // d'être créé par la copie/le déplacement ci-dessus.
        let size_bytes = inspect::dir_size_bytes(dest) as i64;
        crate::overlay::update_version_size(conn, &version_id, size_bytes).map_err(|e| e.to_string())?;

        // The sound mod lives in the `sfx/` of the version it was laid on:
        // it comes off that version while it is still the active one, and
        // the update plays its own sound (§8.3). Never asked here - in a bulk
        // import there is no one to ask - the report offers to lay it again.
        let sound_off = match fm.kind {
            ModKind::Car => crate::submods::leave_version(conn, self.cfg, id_interne),
            ModKind::Track => None,
        };
        // A step failing from here on fails the import, and the report that
        // would have named the sound taken off is never shown: the log does.
        let said = |e: String| {
            if let Some(off) = &sound_off {
                log::warn!(
                    "update of {id_interne} failed with the sound {} already off: {e}",
                    off.sub_id
                );
            }
            e
        };
        crate::overlay::set_active_version(conn, id_interne, &version_id).map_err(|e| said(e.to_string()))?;
        // The skins stored apart for this mod (§8.3) - attached to an earlier
        // version, or waiting for a host that was not there yet (§4.3bis) -
        // are projected into the version coming in, before `auto_activate`
        // deploys it: the game would lose them otherwise.
        crate::submods::enter_version(conn, self.cfg, id_interne, dest);

        // What the files of this version say, for the tech sheet (FICHE§6.2) —
        // before the harmonisation, which refreshes the sheet's cache.
        if fm.kind == ModKind::Car {
            crate::techsheet::record(conn, id_interne, &version_id, dest, false).map_err(|e| said(e.to_string()))?;
        }

        // Harmonisation des tags + extraction specs/pays (§5), stockée en overlay.
        let class = ui.class.clone().unwrap_or_default();
        let h = harmonize::compute(
            self.rules,
            fm.kind,
            &ui.tags,
            name,
            &class,
            harmonize::FileValues {
                car_id: id_interne,
                country: ui.country.as_deref(),
                brand: ui.brand.as_deref(),
                year: ui.year,
                bhp: crate::techsheet::ui::power_bhp(ui.bhp.as_deref()),
                weight_kg: crate::techsheet::ui::weight_kg(ui.weight.as_deref()),
                layouts: &ui.layouts,
            },
        );
        harmonize::store(conn, id_interne, &h, ui.country.as_deref(), self.rules).map_err(|e| said(e.to_string()))?;
        Ok(sound_off)
    }
}
