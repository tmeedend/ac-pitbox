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
        ids: None,
        redo: false,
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
            line["text_mark"] = json!(mark_of(&m.and_then(|m| text_of(ctx, &m)).unwrap_or_default().0));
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
            ids: None,
            redo: false,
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
                { "id": "lanzo", "source_lang": "en", "texts": { "fr": "x", "dutch": "y" } },
                { "id": "lanzo", "source_lang": "en", "texts": { "en": "x" } },
                { "id": "lanzo", "source_lang": "en", "texts": { "fr": "  " } },
                { "id": "ae86", "source_lang": "japanese" },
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
                "UnknownLanguage"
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
            ids: None,
            redo: false,
        };
        let batch = list_descriptions_to_translate(ctx, &input).unwrap();
        assert_eq!((batch.items.len(), batch.remaining), (1, 2), "one long text at a time");
    });
}

fn list(ctx: &Context, args: Value) -> Value {
    dispatch(ctx, "t", "list_descriptions_to_translate", &args).unwrap()
}

/// MCP§9, lot 7: asked for certain mods, only those are listed and counted.
#[test]
fn only_the_mods_asked_for_are_listed() {
    run(None, |ctx, _| {
        let out = list(ctx, json!({ "lang": "fr", "ids": ["lanzo", "lanzo"] }));
        assert_eq!(out["remaining"], 1, "ae86 is not counted, nor lanzo twice: {out}");
        assert_eq!(out["items"].as_array().unwrap().len(), 1, "one mod: {out}");
        assert_eq!(out["items"][0]["id"], "lanzo", "the one asked for");
        assert!(out.get("not_listed").is_none(), "nothing left out: {out}");
    });
}

/// MCP§9, lot 7: without `ids` the whole library is listed, and the mods with
/// nothing to translate are passed over without a word, as before.
#[test]
fn without_ids_the_whole_library_is_listed() {
    run(None, |ctx, _| {
        let out = list(ctx, json!({ "lang": "fr" }));
        assert_eq!(out["remaining"], 2, "both described cars: {out}");
        let keys: Vec<&String> = out.as_object().unwrap().keys().collect();
        assert_eq!(keys.len(), 3, "lang, remaining and items, nothing more: {keys:?}");
    });
}

/// MCP§9, lot 7: a batch cut short goes on with the same `ids` once saved,
/// down to 0, without ever leaving them.
#[test]
fn the_same_ids_give_the_rest_of_a_cut_batch() {
    run(None, |ctx, ac| {
        describe(ac, "mute", "Not asked for.");
        for (id, letter) in [("ae86", "a"), ("lanzo", "b")] {
            describe(ac, id, &letter.repeat(MAX_BATCH_CHARS + 1));
        }
        let asked = json!({ "lang": "fr", "ids": ["ae86", "lanzo"] });
        let mut done = Vec::new();
        for left in [2, 1] {
            let out = list(ctx, asked.clone());
            assert_eq!(out["remaining"], left, "counted among the ids only");
            assert_eq!(out["items"].as_array().unwrap().len(), 1, "one long text at a time");
            let id = out["items"][0]["id"].as_str().unwrap().to_string();
            save(
                ctx,
                json!([{ "id": id, "source_lang": "en", "texts": { "fr": "Un texte." } }]),
            );
            done.push(id);
        }
        done.sort();
        assert_eq!(done, ["ae86", "lanzo"], "each once");
        assert_eq!(list(ctx, asked)["remaining"], 0, "done");
        assert_eq!(left(ctx, "fr"), ["mute"], "the rest of the library was not touched");
    });
}

/// MCP§9, lot 7: an id asked for and not listed says why.
#[test]
fn an_id_left_out_comes_back_with_its_reason() {
    run(None, |ctx, ac| {
        for id in ["done", "french", "mine"] {
            describe(ac, id, "Un texte.");
            overlay::upsert_stock_mod(ctx.conn, id, "Car", None, Some(id), "2026-01-01", false).unwrap();
        }
        save(
            ctx,
            json!([
                { "id": "done", "source_lang": "en", "texts": { "fr": "Fait." } },
                { "id": "french", "source_lang": "fr" }
            ]),
        );
        overlay::set_mod_field(ctx.conn, "mine", "description_user", Some("La mienne")).unwrap();
        let out = list(
            ctx,
            json!({ "lang": "fr", "ids": ["lanzo", "lanzzo", "mute", "done", "french", "mine"] }),
        );
        assert_eq!(out["remaining"], 1, "only lanzo is left: {out}");
        let why: BTreeMap<&str, &str> = out["not_listed"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| (r["subject"].as_str().unwrap(), r["code"].as_str().unwrap()))
            .collect();
        assert_eq!(
            why,
            BTreeMap::from([
                ("lanzzo", "UnknownId"),
                ("mute", "NoDescription"),
                ("done", "AlreadyTranslated"),
                ("french", "AlreadyInLanguage"),
                ("mine", "UserDescription"),
            ]),
            "each with its code"
        );
        let unknown = out["not_listed"].as_array().unwrap().last().unwrap();
        assert_eq!(unknown["closest"][0], "lanzo", "and what was likely meant: {unknown}");
    });
}

/// MCP§9, lot 7: an empty `ids` is not the whole library, and a list longer
/// than a page of search_cars is refused.
#[test]
fn the_ids_are_bounded() {
    run(None, |ctx, _| {
        let code = |n: usize| {
            let args = json!({ "lang": "fr", "ids": vec!["lanzo"; n] });
            dispatch(ctx, "t", "list_descriptions_to_translate", &args).map_err(|e| e.code)
        };
        assert_eq!(code(0).unwrap_err(), "EmptyIds", "an empty list asks for nothing");
        assert_eq!(code(MAX_PAGE + 1).unwrap_err(), "TooManyIds", "one too many");
        assert!(code(MAX_PAGE).is_ok(), "a full page of search_cars fits");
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

/// Rule (§5bis.3): a Kunos track Pit Box describes in every language is not
/// left to translate - its game line is a place name nobody would see.
#[test]
fn a_kunos_track_described_by_pit_box_is_not_listed() {
    run(None, |ctx, ac| {
        let ui = ac.join("content").join("tracks").join("monza").join("ui");
        std::fs::create_dir_all(&ui).unwrap();
        let file = json!({ "name": "Monza", "description": "Autodromo di Monza" });
        std::fs::write(ui.join("ui_track.json"), file.to_string()).unwrap();
        overlay::upsert_stock_mod(ctx.conn, "monza", "Track", None, Some("Monza"), "2026-01-01", false).unwrap();

        assert!(!left(ctx, "de").contains(&"monza".to_string()), "not in the list");
        let input = ListInput {
            lang: "de".into(),
            limit: 0,
            ids: Some(vec!["monza".into()]),
            redo: false,
        };
        let batch = list_descriptions_to_translate(ctx, &input).unwrap();
        assert_eq!(batch.not_listed[0].code, "DescribedByPitBox", "and the reason is said");
    });
}

/// MCP§9, lot 7: a description is translated into any language, those Pit Box
/// does not speak included.
#[test]
fn a_language_pit_box_does_not_speak_is_translated_into() {
    run(None, |ctx, _| {
        assert_eq!(left(ctx, "nl"), ["ae86", "lanzo"], "listed for Dutch");
        let out = save(
            ctx,
            json!([
                { "id": "lanzo", "source_lang": "en", "texts": { "nl-BE": "Een snelle auto." } },
                { "id": "ae86", "source_lang": "ja" }
            ]),
        );
        assert_eq!(out["saved"], 2, "saved: {out}");
        assert_eq!(
            shown(ctx, "lanzo")["nl"],
            Some("Een snelle auto.".into()),
            "on the card"
        );
        assert_eq!(left(ctx, "nl"), ["ae86"], "and out of the list");
        assert_eq!(left(ctx, "ja"), ["lanzo"], "a text already in Japanese needs none");
    });
}

/// MCP§9, lot 7: a translation that exists is only listed and written over
/// when that is asked for, mod by mod.
#[test]
fn a_translation_is_replaced_only_when_asked() {
    run(None, |ctx, _| {
        let line = |fr: &str, replace: bool| json!([{ "id": "lanzo", "source_lang": "en", "texts": { "fr": fr }, "replace": replace }]);
        save(ctx, line("Un.", false));
        let out = save(ctx, line("Deux.", false));
        assert_eq!(out["refused"][0]["code"], "AlreadyTranslated", "not asked for: {out}");
        assert_eq!(shown(ctx, "lanzo")["fr"], Some("Un.".into()), "the first one stays");

        let both = json!([{ "id": "lanzo", "source_lang": "en", "texts": { "fr": "Deux.", "de": "Zwei." } }]);
        assert_eq!(save(ctx, both)["saved"], 1, "the new language is saved");
        assert_eq!(
            shown(ctx, "lanzo")["fr"],
            Some("Un.".into()),
            "beside the one that was there"
        );
        assert_eq!(shown(ctx, "lanzo")["de"], Some("Zwei.".into()), "German arrived");

        let args = json!({ "lang": "fr", "redo": true });
        let whole = dispatch(ctx, "t", "list_descriptions_to_translate", &args).unwrap_err();
        assert_eq!(whole.code, "RedoNeedsIds", "never the whole library at once");
        let out = list(ctx, json!({ "lang": "fr", "ids": ["lanzo"], "redo": true }));
        assert_eq!(out["items"][0]["id"], "lanzo", "listed again: {out}");
        assert_eq!(save(ctx, line("Deux.", true))["saved"], 1, "asked for");
        assert_eq!(shown(ctx, "lanzo")["fr"], Some("Deux.".into()), "replaced");
        let other = json!([{ "id": "lanzo", "source_lang": "de", "texts": { "fr": "Trois." }, "replace": true }]);
        save(ctx, other);
        assert_eq!(
            shown(ctx, "lanzo")["de"],
            Some("Zwei.".into()),
            "only what was written over goes"
        );
    });
}

/// §5bis.3: a Kunos track is translated from Pit Box's text, not the game's
/// place name, into a language Pit Box lacks or over its own words on request.
#[test]
fn a_kunos_track_is_translated_from_pit_box_s_text() {
    run(None, |ctx, ac| {
        let ui = ac.join("content").join("tracks").join("monza").join("ui");
        std::fs::create_dir_all(&ui).unwrap();
        let file = json!({ "name": "Monza", "description": "Autodromo di Monza" });
        std::fs::write(ui.join("ui_track.json"), file.to_string()).unwrap();
        overlay::upsert_stock_mod(ctx.conn, "monza", "Track", None, Some("Monza"), "2026-01-01", false).unwrap();
        let ours = shown(ctx, "monza");

        let out = list(ctx, json!({ "lang": "nl", "ids": ["monza"] }));
        assert_eq!(
            out["items"][0]["description"],
            json!(ours["en"]),
            "Pit Box's English: {out}"
        );
        let line = |lang: &str, replace: bool| json!([{ "id": "monza", "source_lang": "en", "texts": { lang: "X" }, "replace": replace }]);
        assert_eq!(save(ctx, line("nl", false))["saved"], 1, "a language Pit Box lacks");
        assert_eq!(save(ctx, line("fr", false))["saved"], 0, "its own words stay");
        let now = shown(ctx, "monza");
        assert_eq!(
            (&now["nl"], &now["fr"]),
            (&Some("X".into()), &ours["fr"]),
            "Dutch beside ours"
        );
        assert_eq!(now["en"], ours["en"], "English still is ours, not the game's line");

        let out = list(ctx, json!({ "lang": "fr", "ids": ["monza"], "redo": true }));
        assert_eq!(out["remaining"], 1, "asked to redo: {out}");
        assert_eq!(save(ctx, line("fr", true))["saved"], 1, "asked for");
        assert_eq!(shown(ctx, "monza")["fr"], Some("X".into()), "over ours");
    });
}
