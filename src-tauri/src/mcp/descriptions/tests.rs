use std::path::Path;

use serde_json::{json, Value};

use super::*;
use crate::config::AppConfig;
use crate::mcp::tools::dispatch;

fn describe(ac: &Path, id: &str, text: &str) {
    let ui = ac.join("content").join("cars").join(id).join("ui");
    std::fs::create_dir_all(&ui).unwrap();
    std::fs::write(
        ui.join("ui_car.json"),
        json!({ "name": id, "description": text }).to_string(),
    )
    .unwrap();
}

/// An install of three cars - English, Japanese, no description - and a
/// connector whose window is in French.
fn run(language: Option<&str>, f: impl FnOnce(&Context, &Path)) {
    let base = crate::testutil::temp_dir("mcp-descriptions");
    let ac = base.join("ac");
    let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
    for (id, text) in [("lanzo", "A fast car."), ("ae86", "峠の車"), ("mute", " ")] {
        describe(&ac, id, text);
        overlay::upsert_stock_mod(&conn, id, "Car", None, Some(id), "2026-01-01", false).unwrap();
    }
    let mut cfg = AppConfig {
        ac_install_path: Some(ac.clone()),
        ..Default::default()
    };
    cfg.prefs.language = language.map(str::to_string);
    let grids = json!({});
    let ctx = Context {
        conn: &conn,
        cfg: &cfg,
        config_dir: &base,
        saved_grids: &grids,
        saved_sessions: &[],
        sessions_dir: Path::new("."),
        shown_language: "fr",
    };
    f(&ctx, &ac);
}

fn left(ctx: &Context, lang: &str) -> Vec<String> {
    let input = ListInput {
        lang: lang.into(),
        limit: 0,
    };
    let batch = list_descriptions_to_translate(ctx, &input).unwrap();
    assert_eq!(batch.remaining, batch.items.len(), "everything fits in one batch here");
    let mut ids: Vec<String> = batch.items.into_iter().map(|i| i.id).collect();
    ids.sort();
    ids
}

/// Saves lines, each with the mark of the text its mod gives now unless the
/// line has its own.
fn save(ctx: &Context, mut translations: Value) -> Value {
    for line in translations.as_array_mut().unwrap() {
        if line.get("text_mark").is_none() {
            let m = overlay::get_mod(ctx.conn, line["id"].as_str().unwrap()).unwrap();
            line["text_mark"] = json!(mark_of(&m.and_then(|m| text_of(ctx, &m)).unwrap_or_default()));
        }
    }
    dispatch(
        ctx,
        "test",
        "save_description_translations",
        &json!({ "translations": translations }),
    )
    .unwrap()
}

fn shown(ctx: &Context, id: &str) -> BTreeMap<String, Option<String>> {
    crate::library::detail(ctx.conn, ctx.cfg, id)
        .unwrap()
        .unwrap()
        .card
        .translations
}

/// MCP§9, lot 7: what is saved is on the mod's page at once and leaves the
/// list; a language not written yet still lists the mod.
#[test]
fn a_saved_translation_shows_and_leaves_the_list() {
    run(None, |ctx, _| {
        assert_eq!(
            left(ctx, "fr"),
            ["ae86", "lanzo"],
            "a blank description is nothing to translate"
        );
        let out = save(
            ctx,
            json!([{ "id": "ae86", "source_lang": "ja", "texts": { "fr": "Une voiture de touge.", "en": "A touge car." } }]),
        );
        assert_eq!(out["saved"], 1, "saved: {out}");
        assert_eq!(
            shown(ctx, "ae86").get("fr"),
            Some(&Some("Une voiture de touge.".into())),
            "the card carries it"
        );
        let cards = crate::library::list_cards(ctx.conn, ctx.cfg).unwrap();
        let listed = cards.iter().find(|c| c.base.id_interne == "ae86").unwrap();
        assert_eq!(
            listed.translations,
            shown(ctx, "ae86"),
            "the library's list agrees with the page"
        );
        assert_eq!(left(ctx, "fr"), ["lanzo"], "done in French");
        assert_eq!(left(ctx, "en"), ["lanzo"], "done in English too");
        assert_eq!(left(ctx, "de"), ["ae86", "lanzo"], "nothing in German yet");
    });
}

/// MCP§9, lot 7: a text already in the language is noted as such, never
/// listed again for it, and not counted as a translation.
#[test]
fn a_text_already_in_the_language_is_not_listed_again() {
    run(None, |ctx, _| {
        let out = save(ctx, json!([{ "id": "lanzo", "source_lang": "en-GB" }]));
        assert_eq!(
            (&out["saved"], &out["translated"]),
            (&json!(1), &json!(0)),
            "saved, not a translation"
        );
        assert_eq!(left(ctx, "en"), ["ae86"], "English needs nothing");
        assert_eq!(left(ctx, "fr"), ["ae86", "lanzo"], "French still does");
        assert_eq!(
            shown(ctx, "lanzo").get("en"),
            Some(&None),
            "the original stands for English"
        );
        assert_eq!(
            overlay::count_translated_mods(ctx.conn).unwrap(),
            0,
            "no text was written"
        );
    });
}

/// §5bis.3: when the mod's text changes, the translation of the old one is no
/// longer shown and the mod is to translate again.
#[test]
fn a_translation_falls_with_the_text_it_was_made_from() {
    run(None, |ctx, ac| {
        save(
            ctx,
            json!([{ "id": "lanzo", "source_lang": "en", "texts": { "fr": "Une voiture rapide." } }]),
        );
        assert_eq!(left(ctx, "fr"), ["ae86"], "translated");
        describe(ac, "lanzo", "A faster car, version 2.");
        assert!(shown(ctx, "lanzo").is_empty(), "the old translation no longer stands");
        assert_eq!(left(ctx, "fr"), ["ae86", "lanzo"], "back in the list");
    });
}

/// §5bis.3: the user's own text wins over any translation, and his mod is
/// not offered for translation; clearing his text brings the translation back.
#[test]
fn the_users_text_stays_on_top_of_a_translation() {
    run(None, |ctx, _| {
        save(
            ctx,
            json!([{ "id": "lanzo", "source_lang": "en", "texts": { "fr": "Une voiture rapide." } }]),
        );
        overlay::set_mod_field(ctx.conn, "lanzo", "description_user", Some("La mienne")).unwrap();
        assert!(shown(ctx, "lanzo").is_empty(), "no translation under the user's text");
        assert_eq!(left(ctx, "de"), ["ae86"], "nothing to translate: his text is shown");
        overlay::set_mod_field(ctx.conn, "lanzo", "description_user", None).unwrap();
        assert!(shown(ctx, "lanzo").contains_key("fr"), "the translation was kept");
    });
}

/// MCP§9, lot 7: a mod updated while its text was being translated refuses the
/// translation - it is of a text the mod no longer gives.
#[test]
fn a_text_changed_since_it_was_listed_is_refused() {
    run(None, |ctx, ac| {
        let input = ListInput {
            lang: "fr".into(),
            limit: 0,
        };
        let batch = list_descriptions_to_translate(ctx, &input).unwrap();
        let listed = batch.items.iter().find(|i| i.id == "lanzo").unwrap();
        let line = json!([{ "id": "lanzo", "text_mark": listed.text_mark, "source_lang": "en",
            "texts": { "fr": "Une voiture rapide." } }]);
        describe(ac, "lanzo", "A slow car.");
        let out = save(ctx, line.clone());
        assert_eq!(out["refused"][0]["code"], "TextChanged", "refused: {out}");
        assert_eq!(left(ctx, "fr"), ["ae86", "lanzo"], "still to translate");
        describe(ac, "lanzo", "A fast car.");
        assert_eq!(save(ctx, line)["saved"], 1, "the text it was made from is accepted");
    });
}

/// MCP§9, lot 7: a wrong line is refused with its code and writes nothing;
/// its neighbours are saved.
#[test]
fn a_refused_line_leaves_its_neighbours() {
    run(None, |ctx, _| {
        let out = save(
            ctx,
            json!([
                { "id": "nosuch", "source_lang": "en", "texts": { "fr": "x" } },
                { "id": "mute", "source_lang": "en", "texts": { "fr": "x" } },
                { "id": "lanzo", "source_lang": "en", "texts": { "fr": "x", "nl": "y" } },
                { "id": "lanzo", "source_lang": "en", "texts": { "en": "x" } },
                { "id": "lanzo", "source_lang": "en", "texts": { "fr": "  " } },
                { "id": "ae86", "source_lang": "ja" },
                { "id": "ae86", "source_lang": "ja", "texts": { "fr": "Une voiture." } }
            ]),
        );
        let codes: Vec<&str> = out["refused"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["code"].as_str().unwrap())
            .collect();
        assert_eq!(
            codes,
            [
                "UnknownId",
                "NoDescription",
                "UnknownLanguage",
                "AlreadyInLanguage",
                "EmptyText",
                "EmptyText"
            ],
            "each with its code"
        );
        assert_eq!(out["saved"], 1, "the good line is saved");
        assert!(shown(ctx, "lanzo").is_empty(), "a refused line writes nothing");
        assert_eq!(
            dispatch(ctx, "t", "list_descriptions_to_translate", &json!({ "lang": "system" }))
                .unwrap_err()
                .code,
            "UnknownLanguage",
            "\"system\" is not a language"
        );
    });
}

/// MCP§9, lot 7: a batch stops before it is too long for a client to take in,
/// but always holds one description, however long.
#[test]
fn a_batch_is_bounded_in_length() {
    run(None, |ctx, ac| {
        describe(ac, "ae86", &"a".repeat(MAX_BATCH_CHARS + 1));
        describe(ac, "lanzo", &"b".repeat(MAX_BATCH_CHARS + 1));
        let input = ListInput {
            lang: "fr".into(),
            limit: 0,
        };
        let batch = list_descriptions_to_translate(ctx, &input).unwrap();
        assert_eq!((batch.items.len(), batch.remaining), (1, 2), "one long text at a time");
    });
}

/// MCP§9, lot 7: "system" is never handed out as a language - the answer is
/// the one on screen, and says whether it was chosen or is Windows' own.
#[test]
fn the_display_language_is_a_real_one() {
    for (setting, follows) in [(None, true), (Some(""), true), (Some("fr"), false)] {
        run(setting, |ctx, _| {
            let v = dispatch(ctx, "t", "get_display_language", &json!({})).unwrap();
            assert_eq!(
                (&v["code"], &v["follows_windows"]),
                (&json!("fr"), &json!(follows)),
                "setting {setting:?}"
            );
        });
    }
    assert_eq!(
        shown_language(Some("en"), Some("fr")),
        "en",
        "what the window reports comes first"
    );
    assert_eq!(shown_language(None, Some("it")), "it", "then the setting");
    assert_eq!(
        shown_language(None, Some("nl")),
        "en",
        "a language Pit Box is not written in shows in English"
    );
}

/// A base written before the translations existed opens and lists its mods.
#[test]
fn an_older_base_reads_without_translations() {
    let base = crate::testutil::temp_dir("mcp-descriptions-old");
    let path = base.join("overlay.sqlite");
    let conn = overlay::open(&path).unwrap();
    overlay::upsert_stock_mod(&conn, "lanzo", "Car", None, Some("Lanzo"), "2026-01-01", false).unwrap();
    conn.execute("DROP TABLE description_translations", []).unwrap();
    drop(conn);
    let conn = overlay::open(&path).unwrap();
    let cards = crate::library::list_cards(&conn, &AppConfig::default()).unwrap();
    assert_eq!(cards.len(), 1, "the library is still there");
    assert!(cards[0].translations.is_empty(), "nothing translated yet");
}

/// The languages offered are those the interface is written in.
#[test]
fn the_languages_are_the_locales() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/lib/i18n/locales");
    let mut files: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path().file_stem().unwrap().to_string_lossy().into_owned())
        .collect();
    files.sort();
    let mut ours = LANGUAGES.map(|(c, _)| c.to_string()).to_vec();
    ours.sort();
    assert_eq!(ours, files);
}
