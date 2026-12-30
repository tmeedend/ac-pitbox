use super::leftovers::leftover_rel;
use super::test_library::write;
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

/// A library whose Kunos track `spa` takes every import as a layer (§4.4).
fn stock_spa() -> (crate::testutil::TempDir, Connection, AppConfig) {
    let base = crate::testutil::temp_dir("import-layer-twin");
    let library = base.join("library");
    let ac = base.join("ac");
    std::fs::create_dir_all(&library).unwrap();
    let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
    let cfg = AppConfig {
        library_path: Some(library),
        ac_install_path: Some(ac.clone()),
        ..Default::default()
    };
    let now = chrono::Local::now().to_rfc3339();
    crate::overlay::upsert_stock_mod(&conn, "spa", "Track", None, Some("Spa"), &now, false).unwrap();
    write(&ac.join("content/tracks/spa"), "spa.kn5", "KUNOS");
    (base, conn, cfg)
}

/// `<base>/<version>/<archive>`: an archive of Spa holding these files.
fn spa_layer(base: &Path, version: &str, archive: &str, files: &[(&str, &str)]) -> PathBuf {
    let src = base.join(version).join(archive);
    let dir = src.join("content/tracks/spa");
    write(&dir, "ui/ui_track.json", r#"{"name":"Spa"}"#);
    for (rel, content) in files {
        write(&dir, rel, content);
    }
    src
}

fn spa_layers(conn: &Connection) -> Vec<crate::overlay::LayerRow> {
    crate::overlay::list_layers(conn, "spa", crate::layers::HostKind::Track).unwrap()
}

#[test]
fn reimporting_the_same_layer_changes_nothing() {
    // Real report on `spa2022-release_V1-03.rar`: two imports of one archive
    // made two layers (§4.3) — whatever the archive is called the second time.
    let (base, conn, cfg) = stock_spa();
    let rules = crate::rules::default_rules();
    let files = [("spa.kn5", "2022"), ("data/a.ini", "1")];
    let first = spa_layer(&base, "v1", "spa2022.rar", &files);
    assert_eq!(
        import_folder_for_test(&conn, &cfg, &rules, &first, true, &[]).mods[0].outcome,
        "EXTENSION"
    );
    let before = spa_layers(&conn);
    for (v, name) in [("v2", "spa2022.rar"), ("v3", "renamed.zip")] {
        let again = spa_layer(&base, v, name, &files);
        let r = import_folder_for_test(&conn, &cfg, &rules, &again, true, &[]);
        assert_eq!(r.mods[0].outcome, "LAYER_DUPLICATE", "{name}");
    }
    let after = spa_layers(&conn);
    assert_eq!(after.len(), 1, "one layer, not three");
    assert_eq!(after[0].id, before[0].id);
}

#[test]
fn another_extension_under_the_same_archive_name_never_replaces_the_first_one_unasked() {
    // Modders name their archives after the track: two unrelated extensions
    // of Spa both come as `spa.zip`, and the second one deleted the first.
    let (base, conn, cfg) = stock_spa();
    let rules = crate::rules::default_rules();
    let lights = spa_layer(&base, "v1", "spa.zip", &[("lights/a.ini", "1"), ("lights/b.ini", "1")]);
    import_folder_for_test(&conn, &cfg, &rules, &lights, true, &[]);
    let cams = spa_layer(&base, "v2", "spa.zip", &[("cams/a.ini", "1"), ("cams/b.ini", "1")]);
    let m = import_folder_for_test(&conn, &cfg, &rules, &cams, true, &[]).mods[0].clone();
    assert_eq!(m.outcome, "LAYER_TWIN", "a question, nothing written");
    assert_eq!(spa_layers(&conn).len(), 1);
    let twin = m.twin.expect("the layer it is asked about");
    assert_eq!((twin.shared, twin.total), (1, 3), "only ui_track.json is in both");

    let decision = |d: &str| {
        vec![ImportDecision {
            id: m.decision_key.clone().unwrap(),
            decision: d.into(),
        }]
    };
    let r = import_folder_for_test(&conn, &cfg, &rules, &cams, true, &decision("layer_add"));
    assert_eq!(r.mods[0].outcome, "EXTENSION");
    assert_eq!(spa_layers(&conn).len(), 2, "both are kept");
}

#[test]
fn a_new_version_of_a_layer_under_another_name_takes_its_place_once_the_user_says_so() {
    // The report behind §4.3's question: `V1-04` stacked on `V1-03`.
    let (base, conn, cfg) = stock_spa();
    let rules = crate::rules::default_rules();
    let v1 = spa_layer(
        &base,
        "v1",
        "spa2022_V1-03.rar",
        &[("spa.kn5", "3"), ("data/a.ini", "3"), ("old.ini", "3")],
    );
    import_folder_for_test(&conn, &cfg, &rules, &v1, true, &[]);
    let before = spa_layers(&conn).remove(0);
    let v2 = spa_layer(
        &base,
        "v2",
        "spa2022_V1-04.rar",
        &[("spa.kn5", "4"), ("data/a.ini", "4")],
    );
    let m = import_folder_for_test(&conn, &cfg, &rules, &v2, true, &[]).mods[0].clone();
    assert_eq!(m.outcome, "LAYER_TWIN");
    let decision = [ImportDecision {
        id: m.decision_key.unwrap(),
        decision: format!("layer_replace:{}", m.twin.unwrap().layer_id),
    }];
    let r = import_folder_for_test(&conn, &cfg, &rules, &v2, true, &decision);
    assert_eq!(r.mods[0].outcome, "LAYER_REPLACE");
    let layers = spa_layers(&conn);
    assert_eq!(layers.len(), 1);
    assert_eq!(
        layers[0].id, before.id,
        "the same layer, with its notes, place and switch"
    );
    assert_eq!(layers[0].source_archive.as_deref(), Some("spa2022_V1-04.rar"));
    let dir = cfg.library_path.as_ref().unwrap().join(&layers[0].library_path);
    assert_eq!(std::fs::read_to_string(dir.join("spa.kn5")).unwrap(), "4");
    assert!(!dir.join("old.ini").exists(), "a file the update dropped is gone");
}

#[test]
fn a_bulk_import_keeps_both_look_alike_layers_and_says_so() {
    // Nobody to ask (§4.2): a double goes in a click, a deleted extension
    // is lost.
    let (base, conn, cfg) = stock_spa();
    let rules = crate::rules::default_rules();
    let a = spa_layer(&base, "v1", "spa.zip", &[("a.ini", "1")]);
    import_folder_for_test(&conn, &cfg, &rules, &a, true, &[]);
    let b = spa_layer(&base, "v2", "spa.zip", &[("a.ini", "2")]);
    let source = ArchiveSource {
        kept: None,
        origin: None,
        declared: None,
    };
    let library = cfg.library_path.as_ref().unwrap();
    let fm = &modscan::scan(&b)[0];
    let m = process_found(
        &conn,
        &cfg,
        &rules,
        library,
        "spa.zip",
        fm,
        true,
        None,
        None,
        false,
        source,
        &|_| {},
    )
    .unwrap();
    assert_eq!(m.outcome, "EXTENSION");
    assert_eq!(m.twin.expect("the report names the other one").shared, 2);
    assert_eq!(spa_layers(&conn).len(), 2);
}

#[test]
fn a_layer_that_shares_few_files_is_added_without_a_question() {
    let (base, conn, cfg) = stock_spa();
    let rules = crate::rules::default_rules();
    let a = spa_layer(&base, "v1", "a.zip", &[("a/1.ini", "1"), ("a/2.ini", "1")]);
    let b = spa_layer(&base, "v2", "b.zip", &[("b/1.ini", "1")]);
    import_folder_for_test(&conn, &cfg, &rules, &a, true, &[]);
    assert_eq!(
        import_folder_for_test(&conn, &cfg, &rules, &b, true, &[]).mods[0].outcome,
        "EXTENSION"
    );
    assert_eq!(spa_layers(&conn).len(), 2);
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

    // Harmonisation (§5) : gt3 -> classe du catalogue (plus de tag `#gt3` en
    // double), turbo -> aspiration, italy -> pays ; les tags techniques/pays
    // sont retirés du vocabulaire.
    assert_eq!(mods[0].category, None, "a car has no category, it has a class");
    assert_eq!(
        mods[0].class_id.as_deref(),
        Some("gt3"),
        "the catalogue reads the raw tag"
    );
    assert!(
        !mods[0].tags_from_rule.contains(&"#gt3".to_string()),
        "no second spelling of a tag the file already has"
    );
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
