//! What the sweep does with what an archive delivers beside its mods (§7.3,
//! §4.5.2, §4.5.3), on the cases the older tests of `importer.rs` leave out.
//!
//! These tests freeze the behaviour of `sweep_leftovers` and `import_leftover`
//! as it stands, before they are split: golden rule n°3 lives in these two
//! functions, and a split that moved one leftover to the wrong place would
//! otherwise be seen by no one.

use super::tests::{import_folder_for_test, make_fake_car, make_fake_track, zip_dir};
use super::*;

struct Lib {
    base: crate::testutil::TempDir,
    library: PathBuf,
    ac: PathBuf,
    conn: Connection,
    cfg: AppConfig,
    rules: Rules,
}

/// A library and a game folder, with 7-Zip when the machine has one.
fn lib(tag: &str) -> Lib {
    let base = crate::testutil::temp_dir(tag);
    let library = base.join("library");
    let ac = base.join("ac");
    std::fs::create_dir_all(&library).unwrap();
    std::fs::create_dir_all(ac.join("content").join("cars")).unwrap();
    let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
    let cfg = AppConfig {
        sevenzip_exe: crate::detect::find_7zip(),
        library_path: Some(library.clone()),
        ac_install_path: Some(ac.clone()),
        ..Default::default()
    };
    Lib {
        base,
        library,
        ac,
        conn,
        cfg,
        rules: crate::rules::default_rules(),
    }
}

fn write(path: &Path, content: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

/// Every file under `dir`, relative to it, with its content.
fn tree(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(PathBuf, Vec<u8>)>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(root, &p, out);
            } else {
                out.push((p.strip_prefix(root).unwrap().to_path_buf(), std::fs::read(&p).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

/// The journal lines that name no mod: what the import could not attach.
fn unattached_decisions(conn: &Connection) -> Vec<(String, String)> {
    let mut stmt = conn
        .prepare("SELECT kind, subject FROM import_decisions WHERE mod_id IS NULL ORDER BY id")
        .unwrap();
    stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

/// Rule (§7.3): a leftover that no rule attaches — the source delivers a car
/// and an app, so it is neither "the only mod" nor a pack — becomes an "other
/// mod" of its own, and the journal says so. Imported a second time, the same
/// leftover keeps its entry: `import_other` never replaces one.
#[test]
fn a_leftover_with_two_possible_owners_becomes_an_other_mod_and_is_logged() {
    let l = lib("leftover-unattached");
    let src = l.base.join("CarAndApp");
    make_fake_car(&src.join("content").join("cars"), "some_car");
    write(
        &src.join("apps").join("lua").join("SomeApp").join("SomeApp.lua"),
        b"-- app",
    );
    write(&src.join("system").join("shaders").join("shader.fxo"), b"shader");

    let r = import_folder_for_test(&l.conn, &l.cfg, &l.rules, &src, true, &[]);
    assert!(r.error.is_none(), "unexpected error: {:?}", r.error);
    assert_eq!(r.mods.len(), 1, "the car is recognised");
    assert_eq!(r.apps.len(), 1, "the app is recognised");
    assert_eq!(r.extras, 0, "nothing is attached to either of them");
    assert_eq!(r.others.len(), 1, "the shaders become an other mod: {:?}", r.others);
    assert_eq!(r.others[0].id, "CarAndApp__system");
    assert_eq!(
        unattached_decisions(&l.conn),
        vec![("leftoverUnattached".to_string(), "system".to_string())],
        "the journal says nothing could own it"
    );
    assert!(
        l.ac.join("system").join("shaders").join("shader.fxo").is_file(),
        "the other mod is active, its path replayed from the game root"
    );

    let again = import_folder_for_test(&l.conn, &l.cfg, &l.rules, &src, true, &[]);
    assert!(
        again.others.is_empty(),
        "the second import adds no entry: {:?}",
        again.others
    );
    assert_eq!(
        crate::overlay::list_other_mods(&l.conn).unwrap().len(),
        1,
        "the first entry is kept, not replaced"
    );
}

/// Rule (§8.4, §8.2): a mixed `apps/` — CamTool cameras beside a file aimed
/// at no app — is split: the cameras become a layer of CamTool, the rest an
/// extra of the car. Left whole to the car's extras, it was laid as a real
/// `apps/python/CamTool_2/` folder, which then refused CamTool itself.
#[test]
fn a_mixed_apps_folder_is_split_between_the_app_and_the_extras() {
    let l = lib("leftover-mixed-apps");
    let src = l.base.join("MixedApps");
    make_fake_car(&src.join("content").join("cars"), "some_car");
    let apps = src.join("apps");
    write(
        &apps.join("python").join("CamTool_2").join("data").join("cam.json"),
        b"{}",
    );
    write(&apps.join("readme.txt"), b"how to install");

    let r = import_folder_for_test(&l.conn, &l.cfg, &l.rules, &src, true, &[]);
    assert!(r.error.is_none(), "unexpected error: {:?}", r.error);
    assert_eq!(r.app_layers.len(), 1, "one CamTool layer: {:?}", r.app_layers);
    assert_eq!(r.app_layers[0].app_id, "CamTool_2");
    assert_eq!(r.app_layers[0].files, 1, "the camera file");
    assert!(r.others.is_empty(), "nothing anonymous: {:?}", r.others);
    let sat = crate::extras::dir(&l.library, OwnerKind::Car, "some_car").join("apps");
    assert!(sat.join("readme.txt").is_file(), "the neighbour stays the car's extra");
    assert!(
        !sat.join("python").exists(),
        "and the camera is not duplicated in the extras"
    );
    assert!(
        !l.ac.join("apps").join("python").join("CamTool_2").exists(),
        "no app folder laid in the game"
    );
    assert_eq!(tree(&src).len(), 4, "copy mode: the source keeps its four files");

    // §4.3: the same cameras again change nothing, and the next version of
    // them takes the place of its own layer instead of stacking on it.
    let layers = || crate::overlay::list_layers(&l.conn, "CamTool_2", crate::layers::HostKind::App).unwrap();
    let first = layers().remove(0);
    import_folder_for_test(&l.conn, &l.cfg, &l.rules, &src, true, &[]);
    assert_eq!(layers().len(), 1, "imported twice, one layer");
    write(
        &apps.join("python").join("CamTool_2").join("data").join("cam.json"),
        b"{\"v\":2}",
    );
    import_folder_for_test(&l.conn, &l.cfg, &l.rules, &src, true, &[]);
    let now = layers();
    assert_eq!((now.len(), &now[0].id), (1, &first.id), "refilled in place");
    let file = l.library.join(&now[0].library_path).join("data/cam.json");
    assert_eq!(std::fs::read(file).unwrap(), b"{\"v\":2}");
}

/// Rule (§7.3, golden rule n°3): an import in copy mode takes from the user's
/// folder, it never takes away. Every kind of leftover — an extra, a notice
/// beside the mod, a file aimed at no game path, a folder offered to the user
/// — leaves the source exactly as it was.
#[test]
fn a_copy_import_leaves_every_leftover_in_the_source_folder() {
    let l = lib("leftover-copy");
    let src = l.base.join("UserFolder");
    make_fake_car(&src.join("content").join("cars"), "some_car");
    write(
        &src.join("extension").join("config").join("cars").join("some_car.ini"),
        b"[CSP]",
    );
    write(&src.join("readme.txt"), b"notice");
    write(&src.join("notes.dat"), b"stray");
    write(&src.join("Optional skins").join("skin.dds"), b"dds");
    let before = tree(&src);

    let r = import_folder_for_test(&l.conn, &l.cfg, &l.rules, &src, true, &[]);
    assert!(r.error.is_none(), "unexpected error: {:?}", r.error);
    assert_eq!(r.extras, 1, "the CSP config is the car's extra");
    assert_eq!(r.pending, 1, "the optional folder waits for the user");
    let res = crate::resources::resources_dir(&l.library, ModKind::Car, "some_car");
    assert!(res.join("readme.txt").is_file(), "the notice is in the car's resources");
    assert!(res.join("notes.dat").is_file(), "so is the off-game file");

    assert_eq!(tree(&src), before, "the source folder is untouched");
}

/// Rule (§4.5.3): a crew outfit delivered bare beside a bare `cars/` — the
/// LaFerrari's `texture/crew_brand/mnba/`, which every skin names — is the
/// car's `content/texture` extra, laid in the game with it. It used to be
/// parked as an offered folder, with "resources" as the obvious answer.
#[test]
fn a_bare_crew_texture_folder_is_the_cars_game_extra() {
    let l = lib("leftover-crew-texture");
    let src = l.base.join("bg_ferrari_laferrari");
    make_fake_car(&src.join("cars"), "some_car");
    write(
        &src.join("texture")
            .join("crew_brand")
            .join("mnba")
            .join("Brands_Crew.dds"),
        b"DDS",
    );

    let r = import_folder_for_test(&l.conn, &l.cfg, &l.rules, &src, true, &[]);
    assert!(r.error.is_none(), "unexpected error: {:?}", r.error);
    assert_eq!(r.pending, 0, "nothing waits for the user");
    assert_eq!(r.extras, 1, "the outfit is the car's extra");
    let rel = Path::new("content")
        .join("texture")
        .join("crew_brand")
        .join("mnba")
        .join("Brands_Crew.dds");
    assert!(
        crate::extras::dir(&l.library, OwnerKind::Car, "some_car")
            .join(&rel)
            .is_file(),
        "stored under its game path"
    );
    assert!(l.ac.join(&rel).is_file(), "laid in the game with the car");
}

/// Rule (§7.3, §4.5.3): what a nested archive delivers beside its car is swept
/// like the first level, with the same two roots — the author's `AC Files/`
/// wrapper is not part of the game path — and belongs to that car. It used to
/// become an "other mod" named after the nested archive, which outlived the
/// car.
#[test]
fn leftovers_inside_a_nested_archive_belong_to_the_mod_beside_them() {
    let l = lib("leftover-nested");
    let Some(sevenzip) = l.cfg.sevenzip_exe.clone() else {
        eprintln!("7-Zip not found — test skipped");
        return;
    };
    let inner = l.base.join("inner").join("AC Files");
    make_fake_car(&inner.join("content").join("cars"), "inner_car");
    write(
        &inner
            .join("extension")
            .join("config")
            .join("cars")
            .join("inner_car.ini"),
        b"[CSP]",
    );
    let src = l.base.join("Release");
    write(&src.join("readme.txt"), b"install the zip");
    zip_dir(&sevenzip, &l.base.join("inner"), &src.join("inner_car.zip"));

    let r = import_folder_for_test(&l.conn, &l.cfg, &l.rules, &src, true, &[]);
    assert!(r.error.is_none(), "unexpected error: {:?}", r.error);
    assert_eq!(r.mods.len(), 1, "the car comes out of the zip");
    assert_eq!(r.mods[0].id_interne, "inner_car");
    assert_eq!(r.extras, 1, "the CSP config is the car's extra");
    assert!(r.others.is_empty(), "nothing anonymous: {:?}", r.others);
    let stored = crate::extras::dir(&l.library, OwnerKind::Car, "inner_car")
        .join("extension")
        .join("config")
        .join("cars")
        .join("inner_car.ini");
    assert!(stored.is_file(), "stored under the car, from the game root: {stored:?}");
    assert!(
        l.ac.join("extension")
            .join("config")
            .join("cars")
            .join("inner_car.ini")
            .is_file(),
        "laid in the game with the car, the wrapper left out"
    );
    let res = crate::resources::resources_dir(&l.library, ModKind::Car, "inner_car");
    assert!(
        res.join("readme.txt").is_file(),
        "the notice beside the zip goes to the car that came out of it"
    );
    crate::maintenance::delete_broken(&l.conn, &l.cfg, "inner_car").unwrap();
    assert!(
        !l.ac
            .join("extension")
            .join("config")
            .join("cars")
            .join("inner_car.ini")
            .exists(),
        "and gone with the car"
    );
}

/// Rule (§7.3): nested archives are opened two levels deep, no further. The
/// third is kept as it is — inside an "other mod", never lost, and never laid
/// into the game folder.
#[test]
fn an_archive_nested_three_levels_deep_is_kept_unopened() {
    let l = lib("leftover-depth");
    let Some(sevenzip) = l.cfg.sevenzip_exe.clone() else {
        eprintln!("7-Zip not found — test skipped");
        return;
    };
    // c.zip holds a track; b.zip holds a car and c.zip; a.zip holds a car and
    // b.zip.
    let c_src = l.base.join("c_src");
    make_fake_track(&c_src, "deep_track");
    let b_src = l.base.join("b_src");
    make_fake_car(&b_src, "car_b");
    zip_dir(&sevenzip, &c_src, &b_src.join("c.zip"));
    let a_src = l.base.join("a_src");
    make_fake_car(&a_src, "car_a");
    zip_dir(&sevenzip, &b_src, &a_src.join("b.zip"));
    let src = l.base.join("Deep");
    std::fs::create_dir_all(&src).unwrap();
    zip_dir(&sevenzip, &a_src, &src.join("a.zip"));

    let r = import_folder_for_test(&l.conn, &l.cfg, &l.rules, &src, true, &[]);
    assert!(r.error.is_none(), "unexpected error: {:?}", r.error);
    let mut ids: Vec<&str> = r.mods.iter().map(|m| m.id_interne.as_str()).collect();
    ids.sort();
    assert_eq!(ids, ["car_a", "car_b"], "two levels are opened, not the third");
    assert_eq!(r.others.len(), 1, "the third archive is kept: {:?}", r.others);
    assert_eq!(r.others[0].id, "Deep__a__b__c");
    assert!(
        !l.ac.join("c.zip").exists(),
        "an archive is never laid into the game folder"
    );
}

/// Rule (§4.2): 7-Zip is a prerequisite of every import. Without it a folder
/// import used to go ahead and drop the archives nested in the folder without a
/// word — a partial import that looked complete. Each entry now refuses before
/// writing anything.
#[test]
fn every_import_is_refused_without_7zip() {
    let mut l = lib("leftover-no-7zip");
    l.cfg.sevenzip_exe = None;
    let src = l.base.join("parent").join("WithZip");
    make_fake_car(&src, "some_car");
    write(&src.join("extra.zip"), b"an archive");
    let ctx = ImportCtx::silent();
    let db = crate::overlay::Db(std::sync::Mutex::new(
        crate::overlay::open(&l.base.join("other.sqlite")).unwrap(),
    ));
    let folder = vec![src.to_string_lossy().into_owned()];
    let refused = Err(crate::errors::SEVENZIP_NOT_CONFIGURED.to_string());

    let r = import_folders(&ctx, &db, &l.cfg, &l.rules, &folder, true, &[]).map(|_| ());
    assert_eq!(r, refused, "a folder import is refused");
    let r = import_archives(&ctx, &db, &l.cfg, &l.rules, &folder, &[]).map(|_| ());
    assert_eq!(r, refused, "an archive import is refused");
    let r = bulk::plan_bulk(&l.conn, &l.cfg, &l.base.join("parent")).map(|_| ());
    assert_eq!(r, refused, "a bulk import is refused at the analysis");
    let r = bulk::execute_bulk(&ctx, &db, &l.cfg, &l.rules, &[], true).map(|_| ());
    assert_eq!(r, refused, "and at the execution");
    assert_eq!(
        std::fs::read_dir(&l.library).unwrap().count(),
        0,
        "nothing written to the library"
    );
}

/// Rule (§7.3): a nested archive that holds nothing but another archive is
/// opened further, within the depth limit — what is inside is imported, not
/// filed whole as an "other mod" that hides it.
#[test]
fn a_nested_archive_holding_only_an_archive_is_opened_too() {
    let l = lib("leftover-zip-in-zip");
    let Some(sevenzip) = l.cfg.sevenzip_exe.clone() else {
        eprintln!("7-Zip not found — test skipped");
        return;
    };
    let b_src = l.base.join("b_src");
    make_fake_track(&b_src, "deep_track");
    let a_src = l.base.join("a_src");
    std::fs::create_dir_all(&a_src).unwrap();
    zip_dir(&sevenzip, &b_src, &a_src.join("b.zip"));
    let src = l.base.join("Release");
    std::fs::create_dir_all(&src).unwrap();
    zip_dir(&sevenzip, &a_src, &src.join("a.zip"));

    let r = import_folder_for_test(&l.conn, &l.cfg, &l.rules, &src, true, &[]);
    assert!(r.error.is_none(), "unexpected error: {:?}", r.error);
    let ids: Vec<&str> = r.mods.iter().map(|m| m.id_interne.as_str()).collect();
    assert_eq!(ids, ["deep_track"], "the track inside b.zip is imported");
    assert!(r.others.is_empty(), "nothing filed whole: {:?}", r.others);
}
