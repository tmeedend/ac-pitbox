//! What a mod, a layer, a skin, a sound or an "other" mod says of itself in a
//! `pitbox.json` (PITBOX§2.2): who made it, where its page is, and the
//! identifier that recognises its next version. Read on import, asked again on
//! export. Beside what its files say, never in their place.

use super::*;
use crate::share::{About, Original};
use crate::usermeta::EntityKind;
use rusqlite::OptionalExtension;

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct ContentAbout {
    /// Permanent identifier, of its first export. `None` for a car or a track:
    /// its folder name already is one.
    pub uid: Option<String>,
    pub about: About,
    pub original: Option<Original>,
}

fn type_key(kind: EntityKind) -> &'static str {
    match kind {
        EntityKind::Mod => "MOD",
        EntityKind::SubMod => "SUB_MOD",
        EntityKind::App => "APP",
        EntityKind::Other => "OTHER",
        EntityKind::Layer => "LAYER",
    }
}

/// Empty when nothing was ever said.
pub fn content_about(conn: &Connection, kind: EntityKind, id: &str) -> rusqlite::Result<ContentAbout> {
    conn.query_row(
        "SELECT uid, author, version, page_url, update_url, original
         FROM content_about WHERE entity_type = ?1 AND entity_id = ?2",
        params![type_key(kind), id],
        |r| {
            Ok(ContentAbout {
                uid: r.get(0)?,
                about: About {
                    author: r.get(1)?,
                    version: r.get(2)?,
                    page_url: r.get(3)?,
                    update_url: r.get(4)?,
                },
                original: r
                    .get::<_, Option<String>>(5)?
                    .and_then(|raw| serde_json::from_str(&raw).ok()),
            })
        },
    )
    .optional()
    .map(Option::unwrap_or_default)
}

pub fn set_content_about(conn: &Connection, kind: EntityKind, id: &str, a: &ContentAbout) -> rusqlite::Result<()> {
    let original = a.original.as_ref().and_then(|o| serde_json::to_string(o).ok());
    conn.execute(
        "INSERT OR REPLACE INTO content_about
             (entity_type, entity_id, uid, author, version, page_url, update_url, original)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            type_key(kind),
            id,
            a.uid,
            a.about.author,
            a.about.version,
            a.about.page_url,
            a.about.update_url,
            original
        ],
    )?;
    Ok(())
}

/// The entity of `kind` that carries `uid`.
pub fn entity_by_uid(conn: &Connection, kind: EntityKind, uid: &str) -> rusqlite::Result<Option<String>> {
    conn.query_row(
        "SELECT entity_id FROM content_about WHERE entity_type = ?1 AND uid = ?2",
        params![type_key(kind), uid],
        |r| r.get(0),
    )
    .optional()
}

pub fn delete_content_about(conn: &Connection, kind: EntityKind, id: &str) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM content_about WHERE entity_type = ?1 AND entity_id = ?2",
        params![type_key(kind), id],
    )?;
    Ok(())
}

/// Keeps what the `pitbox.json` that brought `id` says of it, on top of what
/// was known. An identifier already carried by something else stays there: it
/// is what recognises its next version. Best-effort: the content is filed.
pub fn learn_about(conn: &Connection, kind: EntityKind, id: &str, item: &crate::share::Item) {
    let learn = || -> rusqlite::Result<()> {
        let known = content_about(conn, kind, id)?;
        let said = item.about.clone().cleaned();
        let uid = match (&known.uid, kind) {
            (Some(uid), _) => Some(uid.clone()),
            (None, EntityKind::Mod) => None,
            (None, _) => entity_by_uid(conn, kind, &item.id)?.is_none().then(|| item.id.clone()),
        };
        let about = About {
            author: said.author.or(known.about.author),
            version: said.version.or(known.about.version),
            page_url: said.page_url.or(known.about.page_url),
            update_url: said.update_url.or(known.about.update_url),
        };
        let original = item.original.clone().or(known.original).map(|o| Original {
            url: crate::share::web_address(o.url),
            ..o
        });
        set_content_about(conn, kind, id, &ContentAbout { uid, about, original })
    };
    if let Err(e) = learn() {
        log::warn!("about {} {id}: not kept: {e}", type_key(kind));
    }
}

/// The entity of `kind` that `item` is a new version of: same identifier, and
/// no other author. The identifier travels in a file anyone can edit: another
/// author's name is someone else's work.
pub fn known_as(conn: &Connection, kind: EntityKind, item: &crate::share::Item) -> rusqlite::Result<Option<String>> {
    let Some(id) = entity_by_uid(conn, kind, &item.id)? else {
        return Ok(None);
    };
    let known = content_about(conn, kind, &id)?;
    Ok(same_author(known.about.author.as_deref(), item.about.author.as_deref()).then_some(id))
}

/// False only when both are named and differ.
pub fn same_author(a: Option<&str>, b: Option<&str>) -> bool {
    match (a.map(str::trim), b.map(str::trim)) {
        (Some(a), Some(b)) if !a.is_empty() && !b.is_empty() => a.to_lowercase() == b.to_lowercase(),
        _ => true,
    }
}
