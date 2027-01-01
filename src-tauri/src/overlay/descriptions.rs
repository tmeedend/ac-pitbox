//! Translations of the mods' own descriptions (§5bis.3), pushed by the AI
//! connector (MCP§9, lot 7) or brought by the mod's archive (PITBOX§2.2).
//! Never the user's text: that one is `mods.description_user`, and it always
//! comes first.

use std::collections::{BTreeMap, HashMap};

use super::*;

/// The longest description measured on a real library has 4 900 characters.
pub const MAX_TRANSLATION: usize = 20_000;

/// The code a translation is filed under: "pt-BR" is `pt`, as for the
/// interface. Any language, known to Pit Box or not; `None` for what cannot be
/// a code ("system").
/// shortcut: a script or a region is dropped, so simplified and traditional
/// Chinese share `zh`; keep the script subtag if someone asks for both.
pub fn language_code(raw: &str) -> Option<String> {
    let code = raw.trim().split(['-', '_']).next()?.to_ascii_lowercase();
    (matches!(code.len(), 2 | 3) && code.bytes().all(|b| b.is_ascii_lowercase())).then_some(code)
}

/// One mod's description in one language.
#[derive(Debug, Clone, PartialEq)]
pub struct DescriptionTranslation {
    pub lang: String,
    /// The mod's text it was made from: it stands only while the mod still
    /// says that.
    pub source: String,
    /// `None`: the mod's text already is in this language.
    pub text: Option<String>,
}

/// The translations still standing for the text the mod gives today, by
/// language. One made from an older text is left out: the mod changed.
pub fn standing_translations(
    rows: &[DescriptionTranslation],
    native: Option<&str>,
) -> BTreeMap<String, Option<String>> {
    let Some(native) = native.map(str::trim) else {
        return BTreeMap::new();
    };
    rows.iter()
        .filter(|r| r.source.trim() == native)
        .map(|r| (r.lang.clone(), r.text.clone()))
        .collect()
}

fn from_row(r: &rusqlite::Row) -> rusqlite::Result<(String, DescriptionTranslation)> {
    Ok((
        r.get(0)?,
        DescriptionTranslation {
            lang: r.get(1)?,
            source: r.get(2)?,
            text: r.get(3)?,
        },
    ))
}

/// Every translation, by mod: one query for the whole library's cards.
pub fn list_description_translations(
    conn: &Connection,
) -> rusqlite::Result<HashMap<String, Vec<DescriptionTranslation>>> {
    let mut stmt = conn.prepare("SELECT mod_id, lang, source, text FROM description_translations")?;
    let mut out: HashMap<String, Vec<DescriptionTranslation>> = HashMap::new();
    for row in stmt.query_map([], from_row)? {
        let (id, t) = row?;
        out.entry(id).or_default().push(t);
    }
    Ok(out)
}

pub fn description_translations(conn: &Connection, mod_id: &str) -> rusqlite::Result<Vec<DescriptionTranslation>> {
    let mut stmt = conn.prepare("SELECT mod_id, lang, source, text FROM description_translations WHERE mod_id = ?1")?;
    let rows = stmt.query_map([mod_id], |r| Ok(from_row(r)?.1))?;
    rows.collect()
}

pub fn set_description_translation(
    conn: &Connection,
    mod_id: &str,
    t: &DescriptionTranslation,
) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO description_translations (mod_id, lang, source, text) VALUES (?1, ?2, ?3, ?4)",
        params![mod_id, t.lang, t.source, t.text],
    )?;
    Ok(())
}

/// Files the translations a mod's archive brought (PITBOX§2.2). `native` is
/// the text the mod gives here. One already here stays, unless it was made
/// from a text the mod no longer gives and the one that arrives was not.
pub fn learn_description_translations(
    conn: &Connection,
    mod_id: &str,
    native: Option<&str>,
    said: &crate::share::Translations,
) -> rusqlite::Result<()> {
    let source = said.source.trim();
    if source.is_empty() || source.chars().count() > MAX_TRANSLATION {
        return Ok(());
    }
    let native = native.map(str::trim);
    let mut known: HashMap<String, String> = description_translations(conn, mod_id)?
        .into_iter()
        .map(|t| (t.lang, t.source))
        .collect();
    for (lang, text) in &said.texts {
        let Some(lang) = language_code(lang) else { continue };
        let text = text.as_deref().map(str::trim);
        if text.is_some_and(|t| t.is_empty() || t.chars().count() > MAX_TRANSLATION) {
            continue;
        }
        let stale = |from: &String| native == Some(source) && from.trim() != source;
        if known.get(&lang).is_some_and(|from| !stale(from)) {
            continue;
        }
        let t = DescriptionTranslation {
            lang,
            source: source.into(),
            text: text.map(Into::into),
        };
        set_description_translation(conn, mod_id, &t)?;
        known.insert(t.lang, t.source);
    }
    Ok(())
}

/// How many mods have a translated text (one already in the language is not
/// a translation).
pub fn count_translated_mods(conn: &Connection) -> rusqlite::Result<usize> {
    conn.query_row(
        "SELECT COUNT(DISTINCT mod_id) FROM description_translations WHERE text IS NOT NULL",
        [],
        |r| r.get::<_, i64>(0),
    )
    .map(|n| n as usize)
}

/// Every description goes back to the mods' own text.
pub fn clear_description_translations(conn: &Connection) -> rusqlite::Result<usize> {
    conn.execute("DELETE FROM description_translations", [])
}
