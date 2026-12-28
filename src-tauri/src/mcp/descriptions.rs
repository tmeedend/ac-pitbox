//! Translating the mods' descriptions (MCP§9, lot 7): the language to ask the
//! user about, the texts left to translate, and saving what the assistant
//! wrote.
//!
//! Applied at once, unlike a classification: a translation replaces nothing.
//! The mod's file is not touched, a text of the user's stays on top, and the
//! original is one click away on the mod's page.
//!
//! The one place where an author's free text leaves the machine (MCP§6).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::proposals::Refusal;
use super::{short, Context, ToolError};
use crate::library::native_description;
use crate::overlay::{self, DescriptionTranslation, ModRow};

/// The languages the interface is written in, the only ones a description is
/// ever shown in (`src/lib/i18n/locales`, checked by a test).
pub const LANGUAGES: [(&str, &str); 6] = [
    ("fr", "French"),
    ("en", "English"),
    ("it", "Italian"),
    ("de", "German"),
    ("es", "Spanish"),
    ("pt", "Portuguese"),
];

const DEFAULT_BATCH: usize = 25;
pub const MAX_BATCH: usize = 50;
/// A batch stops growing here: clients cut or refuse a longer answer.
const MAX_BATCH_CHARS: usize = 30_000;
/// The longest description measured on a real library has 4 900 characters.
const MAX_TRANSLATION: usize = 20_000;

fn supported(lang: &str) -> Option<&'static str> {
    LANGUAGES.iter().map(|(c, _)| *c).find(|c| *c == lang)
}

/// The language the window is in. `reported` is what the window itself said:
/// when Pit Box follows Windows, the webview's language decides, which can
/// differ from the regional format Rust reads. Before the window has spoken,
/// the setting, else that format - English when Pit Box is not written in it,
/// as `setLocale` does.
pub fn shown_language(reported: Option<&str>, forced: Option<&str>) -> &'static str {
    reported
        .and_then(supported)
        .or_else(|| supported(&crate::version_guard::language(forced)))
        .unwrap_or("en")
}

#[derive(Debug, Serialize)]
pub struct Language {
    pub code: &'static str,
    pub name: &'static str,
}

#[derive(Debug, Serialize)]
pub struct DisplayLanguage {
    #[serde(flatten)]
    pub language: Language,
    /// The setting is "system": the language is Windows' own, not a choice.
    pub follows_windows: bool,
    pub available: Vec<Language>,
}

pub fn get_display_language(ctx: &Context) -> DisplayLanguage {
    let all = || LANGUAGES.iter().map(|&(code, name)| Language { code, name });
    let forced = ctx.cfg.prefs.language.as_deref().and_then(supported);
    DisplayLanguage {
        language: all().find(|l| l.code == ctx.shown_language).unwrap_or(Language {
            code: "en",
            name: "English",
        }),
        follows_windows: forced.is_none(),
        available: all().collect(),
    }
}

#[derive(Debug, Deserialize)]
pub struct ListInput {
    pub lang: String,
    #[serde(default)]
    pub limit: usize,
}

#[derive(Debug, Serialize)]
pub struct ToTranslate {
    pub id: String,
    pub text_mark: String,
    pub kind: String,
    pub name: Option<String>,
    pub description: String,
}

#[derive(Debug, Serialize)]
pub struct Batch {
    pub lang: &'static str,
    /// Left to translate, these ones included.
    pub remaining: usize,
    pub items: Vec<ToTranslate>,
}

/// The mod's own text, `None` when it says nothing.
fn text_of(ctx: &Context, m: &ModRow) -> Option<String> {
    native_description(ctx.conn, ctx.cfg, m).filter(|t| !t.trim().is_empty())
}

/// A short mark of a text, handed out with it and taken back with its
/// translation: a mod updated in between must not have the old text's
/// translation filed under its new one. Never stored, so the hash may change
/// from one build to the next.
fn mark_of(text: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut h);
    format!("{:08x}", h.finish() as u32)
}

/// The next descriptions with nothing in `lang`: neither a translation of
/// today's text, nor the word that it already is in that language. A mod the
/// user described himself is left out: his text is the one shown.
pub fn list_descriptions_to_translate(ctx: &Context, input: &ListInput) -> Result<Batch, ToolError> {
    let lang = supported(&input.lang).ok_or_else(|| ToolError::about("UnknownLanguage", short(&input.lang)))?;
    let known = overlay::list_description_translations(ctx.conn).map_err(ToolError::internal)?;
    let limit = match input.limit {
        0 => DEFAULT_BATCH,
        n => n.min(MAX_BATCH),
    };
    let (mut remaining, mut chars, mut items) = (0, 0, Vec::new());
    for m in overlay::list_mods(ctx.conn).map_err(ToolError::internal)? {
        if m.description_user.is_some() {
            continue;
        }
        let Some(description) = text_of(ctx, &m) else {
            continue;
        };
        let rows = known.get(&m.id_interne).map(Vec::as_slice).unwrap_or_default();
        if overlay::standing_translations(rows, Some(&description)).contains_key(lang) {
            continue;
        }
        remaining += 1;
        chars += description.chars().count();
        if items.len() < limit && (items.is_empty() || chars <= MAX_BATCH_CHARS) {
            items.push(ToTranslate {
                id: m.id_interne,
                text_mark: mark_of(&description),
                kind: m.kind,
                name: m.display_name.as_deref().map(short),
                description,
            });
        }
    }
    Ok(Batch { lang, remaining, items })
}

#[derive(Debug, Deserialize)]
pub struct TranslationInput {
    pub id: String,
    /// The mark listed with the text (`mark_of`).
    pub text_mark: String,
    /// The language the mod's text is written in, as recognised by the
    /// assistant - any language, not only those of the interface.
    pub source_lang: String,
    /// Language → text.
    #[serde(default)]
    pub texts: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub struct SaveInput {
    pub translations: Vec<TranslationInput>,
}

#[derive(Debug, Serialize)]
pub struct Saved {
    pub saved: usize,
    /// Among them, those with a text: the others only said their language.
    pub translated: usize,
    pub refused: Vec<Refusal>,
}

/// What one line of the assistant's writes, or why it is refused whole.
fn rows_of(ctx: &Context, input: &TranslationInput) -> Result<Vec<DescriptionTranslation>, ToolError> {
    let m = overlay::get_mod(ctx.conn, &input.id)
        .map_err(ToolError::internal)?
        .ok_or_else(|| ToolError::about("UnknownId", short(&input.id)))?;
    let source = text_of(ctx, &m).ok_or_else(|| ToolError::about("NoDescription", short(&input.id)))?;
    if input.text_mark != mark_of(&source) {
        return Err(ToolError::about("TextChanged", short(&input.id)));
    }
    // "pt-BR" is Portuguese here, as for the interface.
    let source_lang = input.source_lang.split(['-', '_']).next().unwrap_or("").to_lowercase();
    if source_lang.is_empty() {
        return Err(ToolError::new("UnknownLanguage"));
    }
    let mut rows = Vec::new();
    if let Some(lang) = supported(&source_lang) {
        rows.push(DescriptionTranslation {
            lang: lang.into(),
            source: source.clone(),
            text: None,
        });
    }
    for (lang, text) in &input.texts {
        let lang = supported(lang).ok_or_else(|| ToolError::about("UnknownLanguage", short(lang)))?;
        if lang == source_lang {
            return Err(ToolError::about("AlreadyInLanguage", lang));
        }
        let text = text.trim();
        if text.is_empty() {
            return Err(ToolError::about("EmptyText", lang));
        }
        if text.chars().count() > MAX_TRANSLATION {
            return Err(ToolError::about("TextTooLong", MAX_TRANSLATION.to_string()));
        }
        rows.push(DescriptionTranslation {
            lang: lang.into(),
            source: source.clone(),
            text: Some(text.into()),
        });
    }
    if rows.is_empty() {
        return Err(ToolError::about("EmptyText", short(&input.id)));
    }
    Ok(rows)
}

/// Saves a batch, shown at once. A line that does not hold comes back with
/// its code, the others are kept.
pub fn save_description_translations(ctx: &Context, input: &SaveInput) -> Result<Saved, ToolError> {
    if input.translations.len() > MAX_BATCH {
        return Err(ToolError::about("TooManyLines", MAX_BATCH.to_string()));
    }
    let tx = ctx.conn.unchecked_transaction().map_err(ToolError::internal)?;
    let (mut saved, mut translated, mut refused) = (0, 0, Vec::new());
    for (index, line) in input.translations.iter().enumerate() {
        match rows_of(ctx, line) {
            Ok(rows) => {
                for row in &rows {
                    overlay::set_description_translation(&tx, &line.id, row).map_err(ToolError::internal)?;
                }
                saved += 1;
                translated += usize::from(!line.texts.is_empty());
            }
            Err(e) => refused.push(Refusal {
                index,
                code: e.code,
                subject: e.subject,
            }),
        }
    }
    tx.commit().map_err(ToolError::internal)?;
    Ok(Saved {
        saved,
        translated,
        refused,
    })
}

#[cfg(test)]
mod tests;
