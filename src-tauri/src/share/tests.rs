use std::io::Write;

use super::*;

/// A zip holding `entries`, as a file someone may hand over.
fn zip_of(path: &Path, entries: &[(&str, &[u8])]) {
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    for (name, bytes) in entries {
        zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
}

fn manifest_json(format: u32, kind: &str, version: u32, path: &str) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({
        "format": format,
        "app_version": "9.9.9",
        "exported_at": "2030-01-01T00:00:00Z",
        "items": [{ "kind": kind, "id": "x", "name": "X", "version": version, "path": path }]
    }))
    .unwrap()
}

fn refusal_of(path: &Path) -> Option<&'static str> {
    match open(path).expect("readable") {
        Opened::Items { refusal, .. } => refusal,
        Opened::Library => panic!("not the library archive"),
    }
}

/// PITBOX§3: what is written reads back, item by item, each in its folder.
#[test]
fn a_written_file_opens_with_its_items() {
    let dir = crate::testutil::temp_dir("share-write");
    let path = dir.join("a.pitbox");
    let mut o = Outgoing::new(Kind::Ruleset, "rs-1", "Mine", &serde_json::json!({ "a": 1 })).unwrap();
    o.files.push(("extra.bin".into(), b"bytes".to_vec().into()));
    write(&path, "1.2.3", vec![o]).unwrap();

    let mut pkg = read(&path).expect("accepted");
    assert_eq!(pkg.manifest.format, FORMAT);
    let item = pkg.manifest.items[0].clone();
    assert_eq!(item.path, "items/ruleset-rs-1/", "one folder per item");
    assert_eq!(item.version, 1);
    assert_eq!(pkg.body::<serde_json::Value>(&item).unwrap()["a"], 1);
    assert_eq!(pkg.file(&item, "extra.bin").as_deref(), Some(&b"bytes"[..]));
}

/// PITBOX§4: a newer format, an unknown kind or a newer item version are
/// refused as « too new », never half-read.
#[test]
fn a_file_from_a_newer_pit_box_is_refused() {
    let dir = crate::testutil::temp_dir("share-newer");
    let cases = [
        (FORMAT + 1, "ruleset", 1),
        (FORMAT, "hologram", 1),
        (FORMAT, "championship", 99),
    ];
    for (i, (format, kind, version)) in cases.into_iter().enumerate() {
        let path = dir.join(format!("{i}.pitbox"));
        zip_of(
            &path,
            &[(MANIFEST, &manifest_json(format, kind, version, "items/x-x/"))],
        );
        assert_eq!(refusal_of(&path), Some(crate::errors::SHARE_TOO_NEW), "case {kind}");
        assert_eq!(read(&path).err().as_deref(), Some(crate::errors::SHARE_TOO_NEW));
    }
}

/// PITBOX§4: a file that is no `.pitbox`, or an item folder Pit Box would
/// never write, is refused; the library is told apart.
#[test]
fn what_is_not_a_pitbox_of_items_is_told_apart() {
    let dir = crate::testutil::temp_dir("share-other");
    let junk = dir.join("junk.pitbox");
    std::fs::write(&junk, b"not a zip").unwrap();
    assert_eq!(open(&junk).err().as_deref(), Some(crate::errors::SHARE_NOT_A_PITBOX));

    let empty = dir.join("empty.pitbox");
    zip_of(&empty, &[("readme.txt", b"hi")]);
    assert_eq!(open(&empty).err().as_deref(), Some(crate::errors::SHARE_NOT_A_PITBOX));

    let library = dir.join("library.pitbox");
    zip_of(
        &library,
        &[(MANIFEST, &manifest_json(FORMAT, "library", 1, "items/library-main/"))],
    );
    assert!(matches!(open(&library), Ok(Opened::Library)), "the library");

    for bad in ["items/../x/", "items/a/b/", "other/x/", "items/x"] {
        let path = dir.join("bad.pitbox");
        zip_of(&path, &[(MANIFEST, &manifest_json(FORMAT, "ruleset", 1, bad))]);
        assert_eq!(refusal_of(&path), Some(crate::errors::SHARE_NOT_A_PITBOX), "path {bad}");
    }
}
