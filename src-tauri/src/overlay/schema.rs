//! The schema: `init` creates the tables of a new base, `migrate` brings an
//! older one up to date with idempotent `ALTER`s (§3).

use super::*;

/// Ajoute les colonnes L2 aux bases déjà créées en L1 (ALTER idempotent).
pub(super) fn migrate(conn: &Connection) -> rusqlite::Result<()> {
    let cols = [
        "country TEXT",
        "tags_from_rule TEXT NOT NULL DEFAULT '[]'",
        "tags_manual TEXT NOT NULL DEFAULT '[]'",
        "drivetrain TEXT",
        "engine_pos TEXT",
        "aspiration TEXT",
        "engine_config TEXT",
        "gearbox TEXT",
        "source_pack TEXT",
        "source_url TEXT",
        "is_stock INTEGER NOT NULL DEFAULT 0",
        "categories TEXT NOT NULL DEFAULT '[]'",
        // Nom/description saisis par l'utilisateur (§5bis.3).
        "display_name_user TEXT",
        "description_user TEXT",
        // The brand the user filed a car under by hand, next to the one the
        // harmonisation computes (`brand`): that one is rewritten at every
        // harmonisation, a decision living there would be undone by the next.
        "brand_user TEXT",
        // What the rules computed for the category, beside what `category` and
        // `categories` show once the user's decision is laid on it
        // (`category_user`, REGLES§3 level 4): where "back to computed" goes,
        // and what the Rules screen measures. NULL until a harmonisation or
        // the backfill below wrote it.
        "category_auto TEXT",
        "categories_auto TEXT",
        // The class of the catalogue (SPEC-classes.md section 6), beside the
        // category and never in its place: `class_id` is what the car shows
        // (the class the user's forced category means, else the computed
        // one), `class_auto` what the catalogue computed. NULL until the
        // next harmonisation (`ENGINE_VERSION` 11) writes them.
        "class_id TEXT",
        "class_auto TEXT",
        // The computed class is a guess from power and weight, waiting for the
        // player (SPEC-classes.md section 6, step 4). Written with `class_auto`
        // by every harmonisation; what a car shows is this and no forced class.
        "class_auto_deduced INTEGER NOT NULL DEFAULT 0",
        // A track's level (SPEC-classes.md 10.2), computed from its layouts:
        // `international`, `national` or `club`. NULL for a car, a track
        // without a grade, and until the next harmonisation (`ENGINE_VERSION`
        // 13) wrote it.
        "track_level TEXT",
        // Mod installé hors Pit Box, trouvé dans content/ à l'indexation (§8.2).
        "is_unmanaged INTEGER NOT NULL DEFAULT 0",
        // Where the cached spec columns came from, field → source (FICHE§6.3).
        "tech_marks TEXT NOT NULL DEFAULT '{}'",
    ];
    for col in cols {
        // Ignore l'erreur « duplicate column » si la colonne existe déjà.
        let _ = conn.execute(&format!("ALTER TABLE mods ADD COLUMN {col}"), []);
    }
    // Before the category decisions existed, `category` was always what the
    // rules computed, so it IS the computed value of every row written until
    // now: copied once (`categories_auto` NULL marks a row not yet copied).
    // A row with a decision is left out - its `category` is already laid on.
    if let Err(e) = conn.execute(
        "UPDATE mods SET category_auto = category, categories_auto = categories
         WHERE categories_auto IS NULL AND kind = 'Track' AND id_interne NOT IN (SELECT mod_id FROM category_user)",
        [],
    ) {
        log::warn!("category backfill failed: {e}");
    }
    // Date de publication estimée depuis les dates de fichiers (§7.1).
    let _ = conn.execute("ALTER TABLE versions ADD COLUMN published_at TEXT", []);
    // Taille sur disque de la version, octets (§10).
    let _ = conn.execute("ALTER TABLE versions ADD COLUMN size_bytes INTEGER", []);
    // Archive/dossier source conservé (§10/§11), si le réglage était activé à
    // l'import de cette version. Rend possible « Réinstaller depuis l'archive
    // source ». `NULL` = non conservé (comportement par défaut).
    let _ = conn.execute("ALTER TABLE versions ADD COLUMN kept_archive_path TEXT", []);
    // Showcase (ESPACE§4.1): whether the version still has its files. Every
    // version written before is complete, hence the default; `freed_*` say
    // when it lost them and what that gave back. `source_*` is where its
    // archive came from (ESPACE§8.2), when Windows kept it.
    let _ = conn.execute(
        "ALTER TABLE versions ADD COLUMN content_state TEXT NOT NULL DEFAULT 'full'",
        [],
    );
    let _ = conn.execute("ALTER TABLE versions ADD COLUMN freed_at TEXT", []);
    let _ = conn.execute("ALTER TABLE versions ADD COLUMN freed_bytes INTEGER", []);
    let _ = conn.execute("ALTER TABLE versions ADD COLUMN source_site TEXT", []);
    let _ = conn.execute("ALTER TABLE versions ADD COLUMN source_file_name TEXT", []);
    // A layer or an attached skin/sound follows its mod into the showcase
    // (ESPACE§5.4): its row stays, its files go. An app or an "other" mod has
    // the state without the gesture (ESPACE§5.6): only an imported library
    // export brings one in without its files.
    for table in ["layers", "sub_mods", "apps", "other_mods"] {
        let _ = conn.execute(
            &format!("ALTER TABLE {table} ADD COLUMN content_state TEXT NOT NULL DEFAULT 'full'"),
            [],
        );
        let _ = conn.execute(&format!("ALTER TABLE {table} ADD COLUMN freed_at TEXT"), []);
    }
    // Couches/extensions (§4.4) : état actif (par défaut) + ordre de priorité.
    let _ = conn.execute("ALTER TABLE layers ADD COLUMN is_active INTEGER NOT NULL DEFAULT 1", []);
    let _ = conn.execute("ALTER TABLE layers ADD COLUMN priority INTEGER NOT NULL DEFAULT 0", []);
    // Skin fourni avec le contenu initial du mod (découvert sur disque, jamais
    // importé séparément par Pit Box) → non supprimable individuellement,
    // seulement le mod entier (§8, même logique que les skins voiture).
    // Défaut 1 (supprimable) pour tous les sous-éléments existants/normaux.
    let _ = conn.execute(
        "ALTER TABLE sub_mods ADD COLUMN removable INTEGER NOT NULL DEFAULT 1",
        [],
    );
    // Auteur d'un sous-élément : saisi à la main, parce qu'il n'est écrit nulle
    // part dans les fichiers. Un `.bank` FMOD ne le porte pas, et le lire dans
    // une notice serait une devinette sur du texte libre.
    let _ = conn.execute("ALTER TABLE sub_mods ADD COLUMN author TEXT", []);

    // --- Saisie utilisateur, toutes entités (REFONTE§6.1 et REFONTE§9.4) ---
    //
    // La note et le nom d'affichage cessent d'être un privilège des mods :
    // une couche s'appelle `spa2022-release_V1-03.rar` et c'est exactement
    // l'objet qui a besoin d'être renommé. Même principe que les colonnes
    // `*_user` de `mods` : la saisie vit **à côté** du champ dérivé du
    // fichier, jamais à sa place — sinon la première mise à jour du mod
    // l'écrase. Les erreurs « duplicate column » sont ignorées comme plus
    // haut : c'est ce qui rend ces ALTER idempotents.
    for table in ["mods", "sub_mods", "apps", "other_mods", "layers"] {
        let _ = conn.execute(&format!("ALTER TABLE {table} ADD COLUMN notes_user TEXT"), []);
    }
    // `mods` a déjà le sien depuis L2 : seule la note lui manquait.
    for table in ["sub_mods", "apps", "other_mods", "layers"] {
        let _ = conn.execute(&format!("ALTER TABLE {table} ADD COLUMN display_name_user TEXT"), []);
    }
    // Rattachement corrigé à la main (REFONTE§2.3). Seule la **correction**
    // est stockée : la déduction se recalcule à chaque lecture, `attach.rs`
    // dit pourquoi un rattachement périmé serait pire que pas de rattachement.
    let _ = conn.execute("ALTER TABLE other_mods ADD COLUMN attachment_user TEXT", []);

    // Article rendu, table des matières et crédits d'images de l'onglet
    // Wikipédia (§7.3). Ajoutés après coup : une base écrite par la version
    // précédente n'a que le texte brut, et c'est `wiki::store::CONTENT_VERSION`
    // qui la vide — un ALTER ne rétro-remplit rien.
    let _ = conn.execute("ALTER TABLE wiki_cache ADD COLUMN html TEXT NOT NULL DEFAULT ''", []);
    let _ = conn.execute(
        "ALTER TABLE wiki_cache ADD COLUMN sections TEXT NOT NULL DEFAULT '[]'",
        [],
    );
    let _ = conn.execute(
        "ALTER TABLE wiki_cache ADD COLUMN images TEXT NOT NULL DEFAULT '[]'",
        [],
    );
    // The names of the car and the track as they were when the session was
    // recorded (RESULTAT§7.6): what the history shows once the mod is gone.
    // NULL on a row recorded before — its id stands in.
    let _ = conn.execute("ALTER TABLE session_results ADD COLUMN car_name TEXT", []);
    let _ = conn.execute("ALTER TABLE session_results ADD COLUMN track_name TEXT", []);
    // Kilometres driven on other machines, brought by a library export
    // (EXPORT§4.1): Content Manager's own journal only knows this one. Added to
    // what CM says wherever a distance is shown.
    let _ = conn.execute("ALTER TABLE usage ADD COLUMN elsewhere_km REAL NOT NULL DEFAULT 0", []);
    // The real weather of a championship round (CHAMP§5.5), read once from the
    // archive and kept: JSON, NULL for a round that never read one.
    let _ = conn.execute("ALTER TABLE championship_round ADD COLUMN real_weather TEXT", []);
    // A draft proposed through the AI connector (MCP§5): the client's name, and
    // the digest of the season as it wrote it — a season whose digest has
    // changed since was touched by the user, and is no longer the AI's to
    // rewrite. Both NULL for a championship the user made.
    let _ = conn.execute("ALTER TABLE championship ADD COLUMN proposed_by TEXT", []);
    let _ = conn.execute("ALTER TABLE championship ADD COLUMN proposed_digest TEXT", []);
    // Where the AI said the content a draft lacks can be found (MCP§8): JSON,
    // NULL for a championship that has none.
    let _ = conn.execute("ALTER TABLE championship ADD COLUMN proposed_sources TEXT", []);
    // Where a season comes from, as the AI connector noted it (MCP§5): free
    // text, empty for every championship written before.
    let _ = conn.execute("ALTER TABLE championship ADD COLUMN notes TEXT NOT NULL DEFAULT ''", []);
    // A date written as free text, kept beside the date every round now has
    // (CHAMP§5.5, CHAMP§5.6). NULL for a round that never had one.
    let _ = conn.execute("ALTER TABLE championship_round ADD COLUMN date_note TEXT", []);
    // The date the real season ran a round (CHAMP§5.6), to put spaced dates
    // back; NULL for every round saved before.
    let _ = conn.execute("ALTER TABLE championship_round ADD COLUMN real_date TEXT", []);
    // The weekend as sessions (CHAMP§3, CHAMP§6): each session's rank in its
    // round, its day and its own start; the overrides by day. NULL ranks mark
    // the rows of an earlier version, stored launch by launch, read as such
    // until the round is next saved. Results and penalties name a session by
    // its rank in the round, converted once below.
    let _ = conn.execute(
        "ALTER TABLE championship_round ADD COLUMN days TEXT NOT NULL DEFAULT '{}'",
        [],
    );
    let _ = conn.execute("ALTER TABLE championship_session ADD COLUMN round_rank INTEGER", []);
    let _ = conn.execute("ALTER TABLE championship_session ADD COLUMN day INTEGER", []);
    let _ = conn.execute("ALTER TABLE championship_session ADD COLUMN start_hours REAL", []);
    let _ = conn.execute("ALTER TABLE championship_result ADD COLUMN round_session INTEGER", []);
    let _ = conn.execute("ALTER TABLE championship_penalty ADD COLUMN round_session INTEGER", []);
    // Laps led in a race (DISC§10.2); 0 for the lines recorded before.
    let _ = conn.execute(
        "ALTER TABLE championship_result ADD COLUMN laps_led INTEGER NOT NULL DEFAULT 0",
        [],
    );
    // Car class and driver category of a multiclass season (CHAMP§7.3).
    let _ = conn.execute("ALTER TABLE championship_entry ADD COLUMN car_class TEXT", []);
    let _ = conn.execute("ALTER TABLE championship_entry ADD COLUMN category TEXT", []);
    // The event a round runs, and when a car completed each lap of a race
    // (DISC§4.5); none for the rows written before.
    let _ = conn.execute("ALTER TABLE championship_round ADD COLUMN event TEXT", []);
    let _ = conn.execute("ALTER TABLE championship_result ADD COLUMN lap_ends TEXT", []);
    // The lap each stage of a race ended on (DISC§4.8); the scheduled one for the rows before.
    let _ = conn.execute("ALTER TABLE championship_result ADD COLUMN stage_laps TEXT", []);
    // How the player's AI teammate qualifies at a round (DISC§11.3); the
    // season's choice for the rows before.
    let _ = conn.execute("ALTER TABLE championship_round ADD COLUMN teammate_qualifying TEXT", []);
    // An entry's teammates (CHAMP§7.4); a driver alone for the rows before.
    let _ = conn.execute(
        "ALTER TABLE championship_entry ADD COLUMN crew TEXT NOT NULL DEFAULT '[]'",
        [],
    );
    // A guest outside the classification (DISC§4.7); no one was before.
    let _ = conn.execute(
        "ALTER TABLE championship_entry ADD COLUMN guest INTEGER NOT NULL DEFAULT 0",
        [],
    );
    // A race completed by a draw (CHAMP§14.4ter); run for the rows before.
    let _ = conn.execute(
        "ALTER TABLE championship_result ADD COLUMN simulated INTEGER NOT NULL DEFAULT 0",
        [],
    );
    // A qualifying classified in groups, a round counting several times its
    // points, a qualifying's second best lap (DISC§14.2, DISC§14.3); none for
    // the rows before.
    let _ = conn.execute("ALTER TABLE championship_session ADD COLUMN groups INTEGER", []);
    // Where a session's day and start come from; NULL: typed, or older.
    let _ = conn.execute("ALTER TABLE championship_session ADD COLUMN placed TEXT", []);
    let _ = conn.execute("ALTER TABLE championship_round ADD COLUMN points_factor INTEGER", []);
    let _ = conn.execute(
        "ALTER TABLE championship_result ADD COLUMN second_best_lap_ms INTEGER",
        [],
    );
    // The player of a race drawn without them (CHAMP§14.4bis); a retirement
    // for the rows before, as they were scored.
    let _ = conn.execute(
        "ALTER TABLE championship_result ADD COLUMN absent INTEGER NOT NULL DEFAULT 0",
        [],
    );
    // The class the user filed a car under, in an id of the class catalogue
    // (SPEC-classes.md section 6), beside `forced`, the category of before the
    // classes: that one is copied here once (below) and never read again.
    // Empty for the rows before.
    let _ = conn.execute("ALTER TABLE category_user ADD COLUMN class_forced TEXT", []);
    convert_forced_categories(conn);
    super::championships::migrate_session_ranks(conn)?;
    Ok(())
}

/// Copies the category a car was forced into before the classes (`forced`,
/// a `#tag`) into the class the catalogue's aliases give it (`class_forced`),
/// for every row that has no class yet and whose car already has its computed
/// class (an alias several classes list is settled by it; a car not computed
/// yet is converted by `harmonize::store`, which knows the fresh one).
/// Idempotent by that condition, and run at each start: a row brought in later
/// by a merge of two bases (`transfer::fusion`) is converted too. `forced` is no longer read nor
/// written, and stays in the table (nothing is dropped). A tag that leads to no
/// class of the catalogue becomes a class of the user's, named by the tag.
fn convert_forced_categories(conn: &Connection) {
    let rows: Vec<(String, String, Option<String>)> = match conn
        .prepare(
            "SELECT cu.mod_id, cu.forced, m.class_auto FROM category_user cu
             LEFT JOIN mods m ON m.id_interne = cu.mod_id
             WHERE cu.forced IS NOT NULL AND cu.class_forced IS NULL AND m.class_auto IS NOT NULL",
        )
        .and_then(|mut s| {
            s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                .and_then(|rows| rows.collect())
        }) {
        Ok(rows) => rows,
        Err(e) => {
            log::warn!("forced category conversion: unreadable ({e})");
            return;
        }
    };
    for (id, forced, computed) in rows {
        let class = crate::car_classes::catalog().of_decision(&forced, computed.as_deref());
        if let Err(e) = conn.execute(
            "UPDATE category_user SET class_forced = ?2 WHERE mod_id = ?1 AND class_forced IS NULL",
            params![id, class],
        ) {
            log::warn!("forced category conversion: {id} ({e})");
        }
    }
}

pub(super) fn init(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS mods (
            id_interne        TEXT PRIMARY KEY,
            kind              TEXT NOT NULL,          -- 'Car' | 'Track'
            brand             TEXT,
            display_name      TEXT,
            -- Nom et description saisis par l'utilisateur (§5bis.3). Séparés des
            -- champs dérivés du `ui_*.json` juste au-dessus : ceux-là sont
            -- rafraîchis à chaque réindex/mise à jour du mod, une saisie qui y
            -- vivrait serait écrasée à la première mise à jour de l'auteur.
            display_name_user TEXT,
            description_user  TEXT,
            -- Brand chosen by the user, beside the computed `brand` above (same
            -- reason as the name: the computed one is rewritten).
            brand_user        TEXT,
            identity_hash     TEXT,
            car_class         TEXT,                   -- overlay-éditable (L2)
            year              INTEGER,
            category          TEXT,                   -- tag # principal (§5)
            categories        TEXT NOT NULL DEFAULT '[]', -- catégories circuit multi-valué (§5)
            country           TEXT,
            is_favorite       INTEGER NOT NULL DEFAULT 0,
            tags_from_rule    TEXT NOT NULL DEFAULT '[]',
            tags_manual       TEXT NOT NULL DEFAULT '[]',
            drivetrain        TEXT,
            engine_pos        TEXT,
            aspiration        TEXT,
            engine_config     TEXT,
            gearbox           TEXT,
            tech_marks        TEXT NOT NULL DEFAULT '{}', -- source of the five above (FICHE§6.3)
            source_pack       TEXT,                   -- pack d'origine (§4.4)
            source_url        TEXT,                   -- URL d'origine (§4.4)
            is_stock          INTEGER NOT NULL DEFAULT 0, -- indexé depuis content/ (§8.1)
            is_unmanaged      INTEGER NOT NULL DEFAULT 0, -- ... et pas du Kunos (§8.2)
            active_version_id TEXT,
            created_at        TEXT NOT NULL
        );

        -- Sous-éléments rattachés à une voiture/circuit (§8.3) : skins, sons.
        -- Ne polluent jamais la bibliothèque principale (mods de 1er niveau).
        CREATE TABLE IF NOT EXISTS sub_mods (
            id             TEXT PRIMARY KEY,
            sub_type       TEXT NOT NULL,          -- 'SKIN'|'SOUND'|'TRACK_SKIN'|'TRACK_MOD'
            parent_id      TEXT NOT NULL,          -- id_interne de la voiture/circuit cible (mod OU stock)
            name           TEXT NOT NULL,
            library_path   TEXT NOT NULL,
            source_archive TEXT,
            is_active      INTEGER NOT NULL DEFAULT 0, -- SOUND (exclusif) et TRACK_SKIN (pas exclusif)
            removable      INTEGER NOT NULL DEFAULT 1, -- faux si fourni avec le mod, découvert sur disque
            imported_at    TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_sub_parent ON sub_mods(parent_id);

        -- Apps Python (§8.4) : type autonome, activable par junction.
        CREATE TABLE IF NOT EXISTS apps (
            id             TEXT PRIMARY KEY,       -- nom du dossier de l'app
            library_path   TEXT NOT NULL,
            source_archive TEXT,
            imported_at    TEXT NOT NULL
        );

        -- What an app's archive shipped, file by file (§8.4): at its next
        -- update, a file whose bytes no longer match was changed by the app or
        -- the user, and is kept instead of being replaced unasked. `path` is
        -- relative to the app's folder, lower case, `/`.
        CREATE TABLE IF NOT EXISTS app_shipped_files (
            app_id TEXT NOT NULL,
            path   TEXT NOT NULL,
            size   INTEGER NOT NULL,
            sha256 TEXT NOT NULL,
            PRIMARY KEY (app_id, path)
        );

        -- Suivi d'usage propre à l'app (§6) : marqueur « déjà essayé » définitif
        -- posé au lancement d'une session. Fiabilise les faux zéros de CM.
        CREATE TABLE IF NOT EXISTS usage (
            mod_id        TEXT PRIMARY KEY,  -- id_interne de la voiture ou du circuit
            launched      INTEGER NOT NULL DEFAULT 0,
            launch_count  INTEGER NOT NULL DEFAULT 0,
            last_launched TEXT
        );

        CREATE TABLE IF NOT EXISTS versions (
            id                TEXT PRIMARY KEY,
            mod_id            TEXT NOT NULL REFERENCES mods(id_interne) ON DELETE CASCADE,
            version_label     TEXT,
            author            TEXT,
            imported_at       TEXT NOT NULL,
            library_path      TEXT NOT NULL,
            source_archive    TEXT,
            content_signature TEXT,
            csp_features      TEXT NOT NULL DEFAULT '[]',
            skins             TEXT NOT NULL DEFAULT '[]',
            layouts           TEXT NOT NULL DEFAULT '[]',
            tags_from_mod     TEXT NOT NULL DEFAULT '[]',
            published_at      TEXT,                   -- date de publication estimée (§7.1)
            size_bytes        INTEGER                 -- taille sur disque, octets (§10)
        );

        CREATE TABLE IF NOT EXISTS history (
            id        INTEGER PRIMARY KEY AUTOINCREMENT,
            mod_id    TEXT NOT NULL,
            timestamp TEXT NOT NULL,
            event     TEXT NOT NULL,
            details   TEXT NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS profiles (
            id         TEXT PRIMARY KEY,
            name       TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS profile_entries (
            profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
            mod_id     TEXT NOT NULL,
            version_id TEXT NOT NULL
        );

        -- Autres mods (§7.3) et Apps (§8.4) capturés par un profil : ni
        -- l'un ni l'autre n'a de notion de version (juste actif/inactif), donc
        -- une table séparée plutôt que de rendre `version_id` optionnelle sur
        -- profile_entries (SQLite ne sait pas assouplir une contrainte NOT NULL
        -- par ALTER). `kind` distingue 'other' | 'app', `entry_id` est l'id dans
        -- la table other_mods ou apps selon le cas.
        CREATE TABLE IF NOT EXISTS profile_extra_entries (
            profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
            kind       TEXT NOT NULL,
            entry_id   TEXT NOT NULL
        );

        -- Mods « autres » (§7.3) : ni voiture, circuit, skin, son, ni app —
        -- jamais perdus. Activables par junction (garde-fou habituel) ; en cas
        -- d'emplacement disputé avec un autre mod « autre », la priorité tranche.
        CREATE TABLE IF NOT EXISTS other_mods (
            id             TEXT PRIMARY KEY,
            library_path   TEXT NOT NULL,
            source_archive TEXT,
            imported_at    TEXT NOT NULL,
            is_priority    INTEGER NOT NULL DEFAULT 0,
            is_active      INTEGER NOT NULL DEFAULT 0,
            junctions      TEXT NOT NULL DEFAULT '[]'
        );

        -- Couches / extensions (§4.4) : contenu importé par-dessus une base
        -- (mod OU stock) qui n'est PAS une mise à jour — surtout des chemins
        -- nouveaux. Rangé à part, ne touche jamais la base (jamais destructif).
        CREATE TABLE IF NOT EXISTS layers (
            id                TEXT PRIMARY KEY,
            parent_id         TEXT NOT NULL,          -- id_interne de la base (mod ou stock)
            parent_kind       TEXT NOT NULL,          -- 'Car' | 'Track'
            name              TEXT NOT NULL,          -- nom de l'archive/dossier source
            library_path      TEXT NOT NULL,          -- <lib>/layers/<parent_id>/<name>
            source_archive    TEXT,
            added_count       INTEGER NOT NULL DEFAULT 0,
            overwritten_count INTEGER NOT NULL DEFAULT 0,
            is_active         INTEGER NOT NULL DEFAULT 1, -- appliquée à la composition (§4.4)
            priority          INTEGER NOT NULL DEFAULT 0, -- ordre : la + haute gagne
            imported_at       TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_layers_parent ON layers(parent_id);

        -- Rattachement manuel d'un screenshot/replay (§6.1) : repli quand le
        -- matching automatique par nom de fichier (media.rs) ne trouve pas
        -- l'entité, ou pour corriger un faux négatif. Jamais rempli par le
        -- matching automatique lui-même — uniquement par une action explicite
        -- « Associer un fichier » côté fiche.
        CREATE TABLE IF NOT EXISTS media_links (
            file_path TEXT NOT NULL,
            entity_id TEXT NOT NULL, -- id_interne voiture/circuit
            kind      TEXT NOT NULL, -- 'SCREENSHOT' | 'REPLAY'
            PRIMARY KEY (file_path, entity_id)
        );
        CREATE INDEX IF NOT EXISTS idx_media_links_entity ON media_links(entity_id);

        -- Ajouts au jeu posés dans AC pour un mod (§4.5.3) : ce qui a été
        -- réellement écrit hors de `content/<type>/<id>` à la dernière
        -- activation. Retirer exactement cette liste — et rien d'autre — est ce
        -- qui rend la désinstallation propre : un fichier qu'on n'a pas posé
        -- (contenu Kunos, ajout d'un autre mod) n'y figure jamais.
        -- `is_dir` : dossier créé pour l'occasion, à élaguer au retrait. Sans
        -- cette distinction, l'élagage se fondait sur « dossier vide » et
        -- pouvait emporter un dossier d'AC préexistant devenu vide.
        -- `kind`/`claimed_at` sont dupliqués depuis `mods` **volontairement** :
        -- une ligne doit suffire à elle-même pour décider quoi poser. Avec une
        -- jointure, une ligne `mods` manquante faisait disparaître la
        -- réclamation, et l'arbitrage effaçait d'AC un fichier encore utile.
        -- `provided` : c'est *cette* ligne qui fournit l'exemplaire actuellement
        -- posé dans AC (au plus une par chemin). Sans elle, il faudrait déduire
        -- le fournisseur de la taille et de la date du fichier posé — ce qui
        -- échoue précisément dans le cas qu'on veut arbitrer, deux exemplaires
        -- de même date (archives repackées).
        CREATE TABLE IF NOT EXISTS extra_links (
            mod_id     TEXT NOT NULL,
            ac_path    TEXT NOT NULL,
            is_dir     INTEGER NOT NULL DEFAULT 0,
            kind       TEXT NOT NULL DEFAULT 'Car',
            claimed_at TEXT NOT NULL DEFAULT '',
            provided   INTEGER NOT NULL DEFAULT 0,
            PRIMARY KEY (mod_id, ac_path)
        );
        CREATE INDEX IF NOT EXISTS idx_sat_path ON extra_links(ac_path);

        -- Fichiers du jeu qu'un mod a remplacés (§4.5.4), et où dort l'original.
        -- Clé sur le chemin d'AC, pas sur le mod : c'est le fichier qui n'a
        -- qu'un seul original, quel que soit le nombre de mods qui le visent.
        CREATE TABLE IF NOT EXISTS game_backups (
            ac_path     TEXT PRIMARY KEY,
            backup_path TEXT NOT NULL,
            created_at  TEXT NOT NULL DEFAULT ''
        );

        -- Journal des décisions d'import (§4.6). L'app tranche seule tout ce
        -- qui est déterminable depuis le disque — c'est son travail — mais une
        -- décision fausse et **silencieuse** est ce qui a coûté le plus cher :
        -- un pilote posé au mauvais endroit et trois dossiers d'emballage
        -- déversés à la racine du jeu sont restés invisibles jusqu'à ce qu'on
        -- aille lire le disque à la main. Ce journal est la trace lisible de
        -- ces arbitrages, consultable longtemps après l'import.
        --
        -- `mod_id` is nullable: a decision can be about a leftover no mod
        -- claims. No foreign key for that reason, and because a mod in the
        -- showcase (ESPACE R2) keeps its journal: only a **complete**
        -- deletion removes it, explicitly (`delete_mod`, ESPACE§5.3).
        -- Chemins d'AC que l'utilisateur a **explicitement** demande d'installer
        -- (§4.6ter). L'arbitrage par date (§4.5.4) protege les poses
        -- automatiques : il empeche un exemplaire plus ancien de deloger ce qui
        -- tourne. Il n'a aucune autorite contre une decision prise en connaissance
        -- de cause — l'utilisateur venait de lire « remplace N fichiers du jeu de
        -- base » et a repondu « ajouter au jeu ».
        --
        -- Table separee de `extra_links`, qui est effacee et reecrite a chaque
        -- deploiement : l'autorisation, elle, doit survivre a une desactivation
        -- suivie d'une reactivation. La sauvegarde de l'original reste
        -- obligatoire — seule la comparaison de dates est levee.
        CREATE TABLE IF NOT EXISTS forced_extras (
            mod_id  TEXT NOT NULL,
            ac_path TEXT NOT NULL,
            PRIMARY KEY (mod_id, ac_path)
        );

        -- Dossiers proposes par l'auteur (§4.6ter) : livres a cote du mod, ni
        -- chemin de jeu ni annexe, donc sans sort deductible du disque. Ranges
        -- en attente et **jamais poses** tant que l'utilisateur n'a pas
        -- tranche. La ligne survit a un redemarrage : la question est posee en
        -- fin de lot, mais ne rien decider est une reponse valable, et ce qui
        -- attend ne doit pas disparaitre parce qu'on a ferme l'app.
        CREATE TABLE IF NOT EXISTS pending_folders (
            id           TEXT PRIMARY KEY,
            archive      TEXT NOT NULL DEFAULT '',
            rel_path     TEXT NOT NULL,
            library_path TEXT NOT NULL,
            owner_id     TEXT,
            owner_kind   TEXT,
            shape        TEXT NOT NULL DEFAULT 'unknown',
            title        TEXT,
            description  TEXT,
            readme       TEXT,
            skin_target  TEXT,
            replaced     INTEGER NOT NULL DEFAULT 0,
            found_at     TEXT NOT NULL DEFAULT ''
        );

        -- Answers given to proposed folders (§4.6ter), per owner and folder
        -- name: a mod updated with the same `Wallpapers/` gets the same answer
        -- again instead of the same question. Keyed by the name the author gave
        -- the folder (lower-case), not by the archive path, whose wrapping
        -- folder changes with every version. Written by `pending::resolve`, and
        -- by removing what an answer produced (a kept folder, a layer), which
        -- becomes "do not import".
        CREATE TABLE IF NOT EXISTS pending_answers (
            owner_id    TEXT NOT NULL,
            owner_kind  TEXT NOT NULL,
            name        TEXT NOT NULL,
            action      TEXT NOT NULL,
            answered_at TEXT NOT NULL DEFAULT '',
            PRIMARY KEY (owner_id, owner_kind, name)
        );

        CREATE TABLE IF NOT EXISTS import_decisions (
            id         INTEGER PRIMARY KEY AUTOINCREMENT,
            mod_id     TEXT,
            archive    TEXT NOT NULL DEFAULT '',
            kind       TEXT NOT NULL,
            subject    TEXT NOT NULL,
            detail     TEXT,
            decided_at TEXT NOT NULL DEFAULT ''
        );
        CREATE INDEX IF NOT EXISTS idx_decisions_mod ON import_decisions(mod_id);

        -- Petit magasin clé/valeur décrivant la base elle-même, par
        -- opposition à ce qu'elle contient (§5 : version du moteur qui a
        -- calculé l'harmonisation stockée). Volontairement pas dans
        -- `config.json` : le frontend le réécrit en entier, un marqueur qu'il
        -- ignore y disparaîtrait au premier enregistrement des réglages.
        CREATE TABLE IF NOT EXISTS meta (
            key   TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        -- Enrichissement Wikipédia de la fiche (docs/SPEC-wikipedia-fiche-detail.md
        -- §3). Trois tables : l'appariement, que l'utilisateur peut corriger et
        -- qui circulera un jour entre installations (§10) ; le contenu rapporté
        -- du réseau ; et le cache négatif, sans lequel chaque ouverture d'une
        -- fiche sans correspondance relancerait une résolution complète.
        --
        -- `mod_key` est le nom du dossier du mod, donc `mods.id_interne` —
        -- **sans clé étrangère, délibérément** : les `foreign_keys` sont à ON
        -- dans cette base, et un appariement est précisément ce qui doit
        -- survivre à la suppression puis au réimport du mod.
        CREATE TABLE IF NOT EXISTS wiki_link (
            mod_key     TEXT PRIMARY KEY,
            entity_id   TEXT NOT NULL,          -- Q-id Wikidata, jamais une URL (WIKI§3.1)
            source      TEXT NOT NULL,          -- 'auto' | 'import' | 'manual', par précédence
            resolved_at TEXT NOT NULL
        );

        -- Clé composite (entité, langue **demandée**) : la langue réellement
        -- servie peut différer quand la chaîne de repli du WIKI§5.2 est descendue
        -- sur l'anglais, et elle se relit dans `article_url` — c'est pourquoi
        -- cette URL est stockée et jamais reconstruite (WIKI§3.2).
        CREATE TABLE IF NOT EXISTS wiki_cache (
            entity_id       TEXT NOT NULL,
            lang            TEXT NOT NULL,
            article_title   TEXT NOT NULL,
            article_url     TEXT NOT NULL,
            revision_id     INTEGER,
            extract         TEXT NOT NULL,
            parent_entity   TEXT,               -- non nul = repli sur l'entité parente (WIKI§5.3)
            available_langs TEXT NOT NULL DEFAULT '[]',
            fetched_at      TEXT NOT NULL,
            PRIMARY KEY (entity_id, lang)
        );

        -- The tech sheet (FICHE§6.1). What the sources say, recomputed and
        -- never edited: per version, since an update may change the physics
        -- ('' for the game's own content and for what the rules settle).
        -- Every source is kept, not only the winner, so the edit mode can say
        -- where a value comes from and "revert" knows where to go back to.
        CREATE TABLE IF NOT EXISTS tech_facts (
            mod_id     TEXT NOT NULL REFERENCES mods(id_interne) ON DELETE CASCADE,
            version_id TEXT NOT NULL DEFAULT '',
            field      TEXT NOT NULL,
            source     TEXT NOT NULL,          -- 'physics' | 'ui' | 'table' | 'rules'
            value      TEXT NOT NULL,          -- JSON
            PRIMARY KEY (mod_id, version_id, field, source)
        );

        -- What the user decided, never recomputed (FICHE R6). **No foreign
        -- key, deliberately**, like `wiki_link`: a decision survives a
        -- deletion followed by a reimport. A complete deletion removes it
        -- explicitly (`delete_mod`).
        CREATE TABLE IF NOT EXISTS tech_user (
            mod_id    TEXT NOT NULL,
            field     TEXT NOT NULL,
            value     TEXT,                    -- JSON; NULL = forced "unknown"
            edited_at TEXT NOT NULL,
            PRIMARY KEY (mod_id, field)
        );

        -- The user's decision on a mod's category, the fourth level of the
        -- cascade (REGLES§3): it wins over the rules and no recomputation
        -- touches it. A car holds one forced category (`forced`); a track
        -- holds deltas on the computed list (`added`, `removed`: JSON arrays
        -- of `#tag`). **No foreign key, deliberately**, like `tech_user`: a
        -- decision survives a deletion followed by a reimport; a complete
        -- deletion removes it explicitly (`delete_mod`).
        CREATE TABLE IF NOT EXISTS category_user (
            mod_id    TEXT PRIMARY KEY,
            forced    TEXT,
            added     TEXT NOT NULL DEFAULT '[]',
            removed   TEXT NOT NULL DEFAULT '[]',
            edited_at TEXT NOT NULL
        );

        -- Track categories chosen on the Online page (SPEC-play-online.md),
        -- by lowercase track id: a track one does not own has none
        -- otherwise. Kept when the track is installed - a choice made by
        -- hand comes first. `categories` is space-separated (`#drift #touge`).
        CREATE TABLE IF NOT EXISTS online_track_categories (
            track_id   TEXT PRIMARY KEY,
            categories TEXT NOT NULL,
            chosen_at  TEXT NOT NULL
        );

        -- Where a track is, given by the user when its files do not say
        -- (§6.5), by lowercase track id. **No foreign key, deliberately**:
        -- a place survives a deletion followed by a reimport. Mirrored in
        -- memory by `track_position`, whose readers hold no connection.
        CREATE TABLE IF NOT EXISTS track_position_user (
            track_id  TEXT PRIMARY KEY,
            latitude  REAL NOT NULL,
            longitude REAL NOT NULL,
            place     TEXT,
            edited_at TEXT NOT NULL
        );

        -- What the mod said of a field when the user corrected it (§6.6):
        -- `user` the correction it was taken for, `seen` the mod's value, both
        -- JSON in their compared form. When the mod says something else, the
        -- correction is to review. No foreign key, like the corrections.
        CREATE TABLE IF NOT EXISTS override_seen (
            mod_id TEXT NOT NULL,
            field  TEXT NOT NULL,
            user   TEXT NOT NULL,
            seen   TEXT NOT NULL,
            PRIMARY KEY (mod_id, field)
        );

        -- The mods' own descriptions in other languages (section 5bis.3),
        -- written by the AI connector. `source`: the mod's text each was made
        -- from, kept whole - when the mod says something else, the row no
        -- longer stands. `text` NULL: the mod's text already is in `lang`.
        -- No foreign key, deliberately: `source` makes a row safe to find
        -- again after a deletion followed by a reimport.
        -- What the content says of itself in a pitbox.json (PITBOX§2.2).
        CREATE TABLE IF NOT EXISTS content_about (
            entity_type TEXT NOT NULL,
            entity_id   TEXT NOT NULL,
            uid         TEXT,
            author      TEXT,
            version     TEXT,
            page_url    TEXT,
            update_url  TEXT,
            original    TEXT,
            PRIMARY KEY (entity_type, entity_id)
        );

        CREATE TABLE IF NOT EXISTS description_translations (
            mod_id TEXT NOT NULL,
            lang   TEXT NOT NULL,
            source TEXT NOT NULL,
            text   TEXT,
            PRIMARY KEY (mod_id, lang)
        );

        CREATE TABLE IF NOT EXISTS wiki_no_match (
            mod_key      TEXT PRIMARY KEY,
            attempted_at TEXT NOT NULL
        );

        -- Every game Pit Box started, noted at the start (RESULTAT§2): what
        -- tells Content Manager's copies apart. Times in ms since the epoch.
        CREATE TABLE IF NOT EXISTS launch_log (
            id           INTEGER PRIMARY KEY AUTOINCREMENT,
            kind         TEXT NOT NULL,             -- session | gameshot | story | online | replay
            started_at   INTEGER NOT NULL,
            ended_at     INTEGER,                   -- when the game closed
            car_id       TEXT,
            track_id     TEXT,
            track_layout TEXT,
            cars         TEXT NOT NULL DEFAULT '[]', -- every car asked for (a thumbnail job)
            setup        TEXT,                      -- the launch's own setup, to start it again
            preset       TEXT,                      -- quickdrive::preset_value with its PitBox block
            detail       TEXT                       -- online: the server
        );

        -- The sessions the user drove (RESULTAT§3). Like `usage`, tied to mods by
        -- id only: they survive the mod's removal.
        CREATE TABLE IF NOT EXISTS session_results (
            id           INTEGER PRIMARY KEY AUTOINCREMENT,
            launch_id    INTEGER UNIQUE,            -- NULL for a session started elsewhere
            cm_file      TEXT UNIQUE,               -- its copy in CM's Progress\Sessions, once seen
            origin       TEXT NOT NULL,             -- pitbox | cm
            started_at   INTEGER,
            ended_at     INTEGER NOT NULL,
            mode         TEXT NOT NULL,             -- practice | hotlap | race | weekend | trackday | online | other
            car_id       TEXT NOT NULL,
            skin         TEXT NOT NULL DEFAULT '',
            track_id     TEXT NOT NULL,
            track_layout TEXT,
            best_lap_ms  INTEGER,                   -- the player's best valid lap
            laps         INTEGER NOT NULL DEFAULT 0,
            result       TEXT NOT NULL,             -- raceresult::SessionResult
            quick_drive  TEXT                       -- CM's __quickDrive, for a session CM started
        );
        CREATE INDEX IF NOT EXISTS idx_results_combo ON session_results(car_id, track_id, track_layout);

        -- Content Manager's session copies already read: the scan never reads
        -- one twice (RESULTAT§3.2).
        CREATE TABLE IF NOT EXISTS cm_session_files (
            file    TEXT PRIMARY KEY,
            seen_at INTEGER NOT NULL,
            outcome TEXT NOT NULL
        );

        -- Championships (CHAMP§3). A championship is saved whole: its rounds,
        -- launches, sessions and entries are rewritten together, so their
        -- ids stay stable and the results and penalties, written apart,
        -- keep naming them. Ids are drawn at random: an exported season
        -- imported elsewhere collides with nothing there (CHAMP§12).
        -- Settings and overrides are JSON whose every field has a default.
        CREATE TABLE IF NOT EXISTS championship (
            id          TEXT PRIMARY KEY,
            name        TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            author      TEXT NOT NULL DEFAULT '',
            state       TEXT NOT NULL DEFAULT 'draft',   -- draft | active | finished
            ruleset_id  TEXT NOT NULL,
            team_ids    TEXT NOT NULL DEFAULT '[]',      -- strongest first (CHAMP§4.2)
            settings    TEXT NOT NULL DEFAULT '{}',      -- SeasonSettings
            generator   TEXT,                            -- CM's raceGridData, as read
            source      TEXT,                            -- what an import kept without effect
            image       BLOB,
            created_at  TEXT NOT NULL,
            updated_at  TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS championship_round (
            id                TEXT PRIMARY KEY,
            championship_id   TEXT NOT NULL REFERENCES championship(id) ON DELETE CASCADE,
            rank              INTEGER NOT NULL,
            track_id          TEXT NOT NULL,
            track_layout      TEXT,
            date              TEXT,
            name              TEXT,
            overrides         TEXT NOT NULL DEFAULT '{}',
            weather_seed      TEXT NOT NULL,             -- u64, as text
            format_overridden INTEGER NOT NULL DEFAULT 0
        );
        CREATE INDEX IF NOT EXISTS idx_champ_round ON championship_round(championship_id);
        CREATE TABLE IF NOT EXISTS championship_launch (
            round_id  TEXT NOT NULL REFERENCES championship_round(id) ON DELETE CASCADE,
            rank      INTEGER NOT NULL,
            overrides TEXT NOT NULL DEFAULT '{}',
            PRIMARY KEY (round_id, rank)
        );
        CREATE TABLE IF NOT EXISTS championship_session (
            round_id    TEXT NOT NULL REFERENCES championship_round(id) ON DELETE CASCADE,
            launch_rank INTEGER NOT NULL,
            rank        INTEGER NOT NULL,
            kind        TEXT NOT NULL,                   -- format::SessionKind
            duration    INTEGER,                         -- NULL: inherited
            grid        TEXT,                            -- grid::GridRule, NULL: the season's
            PRIMARY KEY (round_id, launch_rank, rank)
        );
        CREATE TABLE IF NOT EXISTS championship_entry (
            id              TEXT PRIMARY KEY,
            championship_id TEXT NOT NULL REFERENCES championship(id) ON DELETE CASCADE,
            rank            INTEGER NOT NULL,
            is_player       INTEGER NOT NULL DEFAULT 0,
            driver_name     TEXT NOT NULL DEFAULT '',
            nationality     TEXT,                        -- as the author wrote it
            car_id          TEXT NOT NULL,
            skin            TEXT,
            team_id         TEXT,
            ballast         INTEGER NOT NULL DEFAULT 0,
            restrictor      INTEGER NOT NULL DEFAULT 0,
            ai_level        INTEGER,
            aggression      INTEGER,
            hand_edited     TEXT NOT NULL DEFAULT '[]'
        );
        CREATE INDEX IF NOT EXISTS idx_champ_entry ON championship_entry(championship_id);
        -- One car's line in one session run. `session_id` ties it to the
        -- history (RESULTAT§3) on this machine only.
        CREATE TABLE IF NOT EXISTS championship_result (
            id              TEXT PRIMARY KEY,
            championship_id TEXT NOT NULL REFERENCES championship(id) ON DELETE CASCADE,
            round_id        TEXT NOT NULL,
            launch_rank     INTEGER NOT NULL,
            session_rank    INTEGER NOT NULL,
            kind            TEXT NOT NULL,
            entry_id        TEXT NOT NULL,
            position        INTEGER NOT NULL,
            laps            INTEGER NOT NULL DEFAULT 0,
            best_lap_ms     INTEGER,
            total_ms        INTEGER NOT NULL DEFAULT 0,
            dnf             INTEGER NOT NULL DEFAULT 0,
            session_id      INTEGER,
            launch_seed     TEXT,                        -- the weather draw, after derivation (CHAMP§13.1)
            recorded_at     TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_champ_result ON championship_result(championship_id);
        CREATE TABLE IF NOT EXISTS championship_penalty (
            id              TEXT PRIMARY KEY,
            championship_id TEXT NOT NULL REFERENCES championship(id) ON DELETE CASCADE,
            entry_id        TEXT NOT NULL,
            round_id        TEXT NOT NULL,
            launch_rank     INTEGER NOT NULL,
            session_rank    INTEGER NOT NULL,
            kind            TEXT NOT NULL,               -- model::PenaltyKind
            reason          TEXT NOT NULL DEFAULT '',
            source          TEXT NOT NULL DEFAULT 'manual',
            created_at      TEXT NOT NULL
        );
        -- A team is a library entity, reused across seasons (CHAMP§4).
        CREATE TABLE IF NOT EXISTS team (
            id         TEXT PRIMARY KEY,
            name       TEXT NOT NULL,
            color      TEXT NOT NULL,
            logo       BLOB,
            created_at TEXT NOT NULL
        );
        -- The user's rulesets; the built-in ones are read from the code,
        -- never copied here (CHAMP§9.1).
        CREATE TABLE IF NOT EXISTS championship_ruleset (
            id         TEXT PRIMARY KEY,
            name       TEXT NOT NULL,
            body       TEXT NOT NULL,                    -- ruleset::Ruleset
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_versions_mod ON versions(mod_id);
        CREATE INDEX IF NOT EXISTS idx_history_mod  ON history(mod_id);
        CREATE INDEX IF NOT EXISTS idx_mods_idhash  ON mods(identity_hash);
        CREATE INDEX IF NOT EXISTS idx_pe_profile   ON profile_entries(profile_id);
        CREATE INDEX IF NOT EXISTS idx_pee_profile  ON profile_extra_entries(profile_id);
        "#,
    )
}
