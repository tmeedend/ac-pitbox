//! Translating the mods' descriptions (MCP§9, lot 7): the language to ask the
//! user about, the texts left to translate, and saving what the assistant
//! wrote.
//!
//! Applied at once, unlike a classification: a translation replaces nothing,
//! but an earlier one when the user asked for that.
//! The mod's file is not touched, a text of the user's stays on top, and the
//! original is one click away on the mod's page.
//!
//! The one place where an author's free text leaves the machine (MCP§6).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::proposals::Refusal;
use super::{closest, short, Context, ToolError, MAX_PAGE};
use crate::library::{native_description, pitbox_description, text_to_translate};
use crate::overlay::{self, language_code, DescriptionTranslation, ModRow, MAX_TRANSLATION};

/// The languages the interface is written in (`src/lib/i18n/locales`, checked
/// by a test). A description can be translated into any other.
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
    /// Only these mods. Absent is the whole library; an empty list is refused.
    pub ids: Option<Vec<String>>,
    /// Also those already translated, to write them again. Only with `ids`:
    /// what is saved stays listed, so the whole library would never end.
    #[serde(default)]
    pub redo: bool,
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
    pub lang: String,
    /// Left to translate, these ones included - among `ids` when given.
    pub remaining: usize,
    pub items: Vec<ToTranslate>,
    /// The `ids` with nothing to translate, each with its reason.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_listed: Vec<ToolError>,
}

/// The text to translate, `None` when the mod says nothing, and the texts Pit
/// Box has of its own when it is a Kunos track.
fn text_of(ctx: &Context, m: &ModRow) -> Option<(String, Option<&'static OwnTexts>)> {
    let native = native_description(ctx.conn, ctx.cfg, m);
    let text = text_to_translate(m, native.as_deref()).filter(|t| !t.trim().is_empty())?;
    Some((text.into(), pitbox_description(m, native.as_deref())))
}

type OwnTexts = BTreeMap<String, Option<String>>;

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

/// The text of `m` to translate into `lang`, or the code of why there is none:
/// a translation of today's text exists, it already is in that language, or
/// the user described the mod himself - his text is the one shown. `redo`
/// passes over the translation that exists.
fn left_to_translate(
    ctx: &Context,
    m: &ModRow,
    rows: &[DescriptionTranslation],
    lang: &str,
    redo: bool,
) -> Result<String, &'static str> {
    if m.description_user.is_some() {
        return Err("UserDescription");
    }
    let (description, ours) = text_of(ctx, m).ok_or("NoDescription")?;
    let in_ours = ours.is_some_and(|t| t.contains_key(lang));
    // Its English is what the others are made from: there is none to redo.
    if (!redo || lang == "en") && in_ours {
        return Err("DescribedByPitBox");
    }
    match overlay::standing_translations(rows, Some(&description)).get(lang) {
        None => Ok(description),
        Some(_) if redo => Ok(description),
        Some(None) => Err("AlreadyInLanguage"),
        Some(Some(_)) => Err("AlreadyTranslated"),
    }
}

/// The next descriptions to translate into `lang`, in the whole library or
/// among `ids` - then each id left out comes back with its reason.
pub fn list_descriptions_to_translate(ctx: &Context, input: &ListInput) -> Result<Batch, ToolError> {
    let lang = language_code(&input.lang).ok_or_else(|| ToolError::about("UnknownLanguage", short(&input.lang)))?;
    if input.redo && input.ids.is_none() {
        return Err(ToolError::new("RedoNeedsIds"));
    }
    let mut wanted: Option<BTreeSet<&str>> = match &input.ids {
        Some(ids) if ids.is_empty() => return Err(ToolError::new("EmptyIds")),
        Some(ids) if ids.len() > MAX_PAGE => return Err(ToolError::about("TooManyIds", MAX_PAGE.to_string())),
        ids => ids.as_ref().map(|ids| ids.iter().map(String::as_str).collect()),
    };
    let known = overlay::list_description_translations(ctx.conn).map_err(ToolError::internal)?;
    let mods = overlay::list_mods(ctx.conn).map_err(ToolError::internal)?;
    let limit = match input.limit {
        0 => DEFAULT_BATCH,
        n => n.min(MAX_BATCH),
    };
    let (mut remaining, mut chars, mut items, mut not_listed) = (0, 0, Vec::new(), Vec::new());
    for m in &mods {
        // What stays in `wanted` after the loop is not in the library.
        if wanted.as_mut().is_some_and(|w| !w.remove(m.id_interne.as_str())) {
            continue;
        }
        let rows = known.get(&m.id_interne).map(Vec::as_slice).unwrap_or_default();
        let description = match left_to_translate(ctx, m, rows, &lang, input.redo) {
            Ok(text) => text,
            Err(code) => {
                if wanted.is_some() {
                    not_listed.push(ToolError::about(code, &m.id_interne));
                }
                continue;
            }
        };
        remaining += 1;
        chars += description.chars().count();
        if items.len() < limit && (items.is_empty() || chars <= MAX_BATCH_CHARS) {
            items.push(ToTranslate {
                id: m.id_interne.clone(),
                text_mark: mark_of(&description),
                kind: m.kind.clone(),
                name: m.display_name.as_deref().map(short),
                description,
            });
        }
    }
    for id in wanted.unwrap_or_default() {
        let known = mods.iter().filter(|m| matches!(m.kind.as_str(), "Car" | "Track"));
        let near = closest::closest(id, known.map(|m| (m.id_interne.as_str(), m.display_name.as_deref())));
        not_listed.push(ToolError::about("UnknownId", short(id)).closest(near));
    }
    Ok(Batch {
        lang,
        remaining,
        items,
        not_listed,
    })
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
    /// Write over the translations that exist. Without it they stay.
    #[serde(default)]
    pub replace: bool,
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
    let (source, ours) = text_of(ctx, &m).ok_or_else(|| ToolError::about("NoDescription", short(&input.id)))?;
    if input.text_mark != mark_of(&source) {
        return Err(ToolError::about("TextChanged", short(&input.id)));
    }
    let code = |raw: &str| language_code(raw).ok_or_else(|| ToolError::about("UnknownLanguage", short(raw)));
    let source_lang = code(&input.source_lang)?;
    let mut rows = vec![DescriptionTranslation {
        lang: source_lang.clone(),
        source: source.clone(),
        text: None,
    }];
    for (lang, text) in &input.texts {
        let lang = code(lang)?;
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
            lang,
            source: source.clone(),
            text: Some(text.into()),
        });
    }
    let known = overlay::description_translations(ctx.conn, &input.id).map_err(ToolError::internal)?;
    let known = overlay::standing_translations(&known, Some(&source));
    // Only a text replaces a translation: the language recognised in passing
    // never erases one.
    rows.retain(|r| {
        let in_ours = r.text.is_some() && ours.is_some_and(|t| t.contains_key(&r.lang));
        (input.replace && r.text.is_some()) || !(known.contains_key(&r.lang) || in_ours)
    });
    // The language of the text alone is not what a line with texts came for.
    if rows.is_empty() || (!input.texts.is_empty() && rows.iter().all(|r| r.text.is_none())) {
        return Err(ToolError::about("AlreadyTranslated", short(&input.id)));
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
