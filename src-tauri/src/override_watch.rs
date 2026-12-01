//! Corrections the mod caught up with (§6.6).
//!
//! A correction made by hand — a name, a description, a brand, a value of the
//! tech sheet, a track's position — always stays on top: no update, reimport
//! or harmonisation undoes it (FICHE R6, §6.5). Which also means it can go on
//! hiding, without a word, a mod that has since fixed the very thing: the
//! author gave the track its coordinates, renamed the car, corrected its power.
//!
//! So beside each correction, this module keeps **what the mod said when it
//! was made** (`override_seen`). When the mod now says something else, the
//! correction is *to review*: it keeps applying until the user keeps it — the
//! mod's new word is then the one remembered — or takes the mod's.
//!
//! **No hook in the writers.** A row also keeps the correction it was taken
//! for: a correction changed or made since is stamped again with what the mod
//! says now, one gone loses its row. [`review`] does that pass first, so the
//! five ways a correction is written need not know about this module. It runs
//! at startup too, before any update: a correction made before this module
//! existed is stamped with what the mod says then, and watched from there.
//!
//! **"What the mod says"** is what Pit Box would show without the correction —
//! the `ui_*.json`, the physics, the harmonised brand, the CSP table: a change
//! of rules can therefore put a brand to review, as an update can. Values are
//! compared in a normal form (trimmed text, rounded numbers), so a mere change
//! of spelling (`"25"` → `25`, a trailing space, a coordinate's last digit)
//! raises nothing.

use std::collections::{BTreeMap, BTreeSet};

use rusqlite::{params, Connection};
use serde::Serialize;
use serde_json::{json, Value};

use crate::config::AppConfig;

/// A correction under watch: which mod, which field, and what it says.
#[derive(Debug, Clone, PartialEq)]
struct Correction {
    mod_id: String,
    /// `name`, `description`, `brand`, `position`, or `tech.<field>`.
    field: String,
    user: Value,
}

/// A correction the mod caught up with.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Review {
    pub mod_id: String,
    /// `Car` or `Track`: which library the fiche opens in.
    pub kind: String,
    /// The mod's name as shown, the user's included.
    pub name: String,
    pub field: String,
    /// The correction, still applied.
    pub user: Value,
    /// What the mod said when it was made (`null`: nothing).
    pub was: Value,
    /// What the mod says now (`null`: nothing).
    pub now: Value,
}

const TECH: &str = "tech.";

/// Text trimmed with its inner spaces collapsed, numbers rounded to four
/// decimals (eleven metres for a coordinate), empty text as nothing: the
/// form two values are compared in.
fn normal(v: &Value) -> Value {
    match v {
        Value::String(s) => {
            let t = s.split_whitespace().collect::<Vec<_>>().join(" ");
            if t.is_empty() {
                Value::Null
            } else {
                json!(t)
            }
        }
        Value::Number(n) => n.as_f64().map_or(Value::Null, |f| json!((f * 1e4).round() / 1e4)),
        Value::Array(a) => Value::Array(a.iter().map(normal).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), normal(v))).collect()),
        other => other.clone(),
    }
}

fn text(v: Option<String>) -> Value {
    v.map_or(Value::Null, Value::String)
}

/// Every correction of the library's cars and tracks.
fn corrections(conn: &Connection) -> rusqlite::Result<Vec<Correction>> {
    let mut out = Vec::new();
    let mut stmt = conn.prepare(
        "SELECT id_interne, display_name_user, description_user, brand_user FROM mods
         WHERE display_name_user IS NOT NULL OR description_user IS NOT NULL OR brand_user IS NOT NULL",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, Option<String>>(1)?,
            r.get::<_, Option<String>>(2)?,
            r.get::<_, Option<String>>(3)?,
        ))
    })?;
    for row in rows {
        let (id, name, description, brand) = row?;
        for (field, v) in [("name", name), ("description", description), ("brand", brand)] {
            if v.is_some() {
                out.push(Correction {
                    mod_id: id.clone(),
                    field: field.into(),
                    user: text(v),
                });
            }
        }
    }
    // The tech sheet's decisions, a forced "unknown" included (`null`).
    let mut stmt =
        conn.prepare("SELECT mod_id, field, value FROM tech_user WHERE field NOT LIKE '\\_%' ESCAPE '\\'")?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, Option<String>>(2)?,
        ))
    })?;
    for row in rows {
        let (id, field, value) = row?;
        let user = value.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
        out.push(Correction {
            mod_id: id,
            field: format!("{TECH}{field}"),
            user,
        });
    }
    // A position given to a track of the library — keyed by lowercase id.
    let mut stmt = conn.prepare(
        "SELECT m.id_interne, p.latitude, p.longitude FROM track_position_user p
         JOIN mods m ON lower(m.id_interne) = p.track_id AND m.kind = 'Track'",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?, r.get::<_, f64>(2)?))
    })?;
    for row in rows {
        let (id, lat, lon) = row?;
        out.push(Correction {
            mod_id: id,
            field: "position".into(),
            user: json!([lat, lon]),
        });
    }
    Ok(out)
}

/// What a mod says of a field, without the user's correction; `None` when it
/// cannot be told here (no AC folder for a position), never mistaken for
/// "nothing".
fn mod_value(conn: &Connection, cfg: &AppConfig, mod_id: &str, field: &str) -> Option<Value> {
    let m = crate::overlay::get_mod(conn, mod_id).ok()??;
    let value = match field {
        "name" => {
            let raw: Option<String> = conn
                .query_row("SELECT display_name FROM mods WHERE id_interne = ?1", [mod_id], |r| {
                    r.get(0)
                })
                .ok()?;
            text(raw)
        }
        "description" => text(crate::library::native_description(conn, cfg, &m)),
        "brand" => text(m.brand_auto),
        "position" => {
            let ac = cfg.ac_install_path.as_deref()?;
            crate::sun::files_location(ac, mod_id, None).map_or(Value::Null, |l| json!([l.latitude, l.longitude]))
        }
        f => {
            let f = f.strip_prefix(TECH)?;
            let sheet = crate::techsheet::effective(conn, mod_id).ok()?;
            sheet.fallback.get(f).map_or(Value::Null, |r| r.value.clone())
        }
    };
    Some(normal(&value))
}

/// The rows kept: `(mod_id, field)` → (correction, what the mod said).
fn seen(conn: &Connection) -> rusqlite::Result<BTreeMap<(String, String), (Value, Value)>> {
    let mut stmt = conn.prepare("SELECT mod_id, field, user, seen FROM override_seen")?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
        ))
    })?;
    let parse = |t: &str| serde_json::from_str(t).unwrap_or(Value::Null);
    let mut out = BTreeMap::new();
    for row in rows {
        let (id, field, user, seen) = row?;
        out.insert((id, field), (parse(&user), parse(&seen)));
    }
    Ok(out)
}

fn stamp(conn: &Connection, c: &Correction, said: &Value) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO override_seen (mod_id, field, user, seen) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(mod_id, field) DO UPDATE SET user = ?3, seen = ?4",
        params![c.mod_id, c.field, normal(&c.user).to_string(), said.to_string()],
    )?;
    Ok(())
}

/// The corrections the mod caught up with, after stamping the ones new or
/// changed since and forgetting the ones gone. Reads the mods' files: off the
/// window thread.
pub fn review(conn: &Connection, cfg: &AppConfig) -> rusqlite::Result<Vec<Review>> {
    let all = corrections(conn)?;
    let kept = seen(conn)?;
    let mut out = Vec::new();
    let mut live = BTreeSet::new();
    for c in &all {
        live.insert((c.mod_id.clone(), c.field.clone()));
        let Some(now) = mod_value(conn, cfg, &c.mod_id, &c.field) else {
            continue;
        };
        match kept.get(&(c.mod_id.clone(), c.field.clone())) {
            // The mod now says exactly what the user corrected: nothing to
            // settle, the new word is simply remembered.
            Some((user, was)) if *user == normal(&c.user) && *was != now && now == *user => stamp(conn, c, &now)?,
            Some((user, was)) if *user == normal(&c.user) => {
                if *was != now {
                    let (kind, name) = conn
                        .query_row(
                            "SELECT kind, COALESCE(display_name_user, display_name, id_interne) FROM mods WHERE id_interne = ?1",
                            [&c.mod_id],
                            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
                        )
                        .unwrap_or_else(|_| ("Car".into(), c.mod_id.clone()));
                    out.push(Review {
                        mod_id: c.mod_id.clone(),
                        kind,
                        name,
                        field: c.field.clone(),
                        user: c.user.clone(),
                        was: was.clone(),
                        now,
                    });
                }
            }
            // New, or changed since: watched from what the mod says now.
            _ => stamp(conn, c, &now)?,
        }
    }
    for key in kept.keys().filter(|k| !live.contains(*k)) {
        conn.execute(
            "DELETE FROM override_seen WHERE mod_id = ?1 AND field = ?2",
            params![key.0, key.1],
        )?;
    }
    Ok(out)
}

/// Settles a correction to review: `keep` remembers what the mod says now,
/// and asks again only at its next change; otherwise the correction goes and
/// the mod's value shows.
pub fn resolve(conn: &Connection, cfg: &AppConfig, mod_id: &str, field: &str, keep: bool) -> Result<(), String> {
    let err = |e: rusqlite::Error| e.to_string();
    if keep {
        let c = corrections(conn)
            .map_err(err)?
            .into_iter()
            .find(|c| c.mod_id == mod_id && c.field == field)
            .ok_or(crate::errors::MOD_NOT_FOUND)?;
        let now = mod_value(conn, cfg, mod_id, field).ok_or(crate::errors::AC_NOT_CONFIGURED)?;
        return stamp(conn, &c, &now).map_err(err);
    }
    match field {
        "name" => crate::overlay::set_mod_field(conn, mod_id, "display_name_user", None).map_err(err)?,
        "description" => crate::overlay::set_mod_field(conn, mod_id, "description_user", None).map_err(err)?,
        "brand" => {
            crate::overlay::set_brand_user(conn, mod_id, None).map_err(err)?;
        }
        "position" => crate::track_position::save(conn, mod_id, None)?,
        f => {
            let f = f
                .strip_prefix(TECH)
                .ok_or_else(|| format!("override: unknown field {f}"))?;
            crate::techsheet::save_user(
                conn,
                mod_id,
                vec![crate::techsheet::Edit {
                    field: f.to_string(),
                    value: Value::Null,
                    revert: true,
                }],
            )?;
        }
    }
    conn.execute(
        "DELETE FROM override_seen WHERE mod_id = ?1 AND field = ?2",
        params![mod_id, field],
    )
    .map_err(err)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base(tag: &str) -> (crate::testutil::TempDir, Connection, AppConfig) {
        let dir = crate::testutil::temp_dir(tag);
        let conn = crate::overlay::open(&dir.join("overlay.sqlite")).unwrap();
        let cfg = AppConfig::default();
        (dir, conn, cfg)
    }

    fn add_car(conn: &Connection, id: &str, name: &str) {
        conn.execute(
            "INSERT INTO mods (id_interne, kind, display_name, brand, created_at) VALUES (?1, 'Car', ?2, 'Ferrari', 'now')",
            params![id, name],
        )
        .unwrap();
    }

    fn set_name(conn: &Connection, id: &str, file: &str) {
        conn.execute(
            "UPDATE mods SET display_name = ?2 WHERE id_interne = ?1",
            params![id, file],
        )
        .unwrap();
    }

    /// §6.6: a correction made before anything is watched raises nothing; the
    /// mod changing under it puts it to review, the correction still applied.
    #[test]
    fn a_correction_the_mod_changed_under_is_to_review() {
        let (_d, conn, cfg) = base("override-review");
        add_car(&conn, "car_a", "Ferari 488");
        crate::overlay::set_mod_field(&conn, "car_a", "display_name_user", Some("Ferrari 488 GTB")).unwrap();
        assert!(
            review(&conn, &cfg).unwrap().is_empty(),
            "first seen: stamped, nothing to say"
        );
        set_name(&conn, "car_a", "Ferrari 488 GTB Evo");
        let r = review(&conn, &cfg).unwrap();
        assert_eq!(r.len(), 1, "the mod renamed itself");
        assert_eq!((r[0].field.as_str(), &r[0].user), ("name", &json!("Ferrari 488 GTB")));
        assert_eq!(
            (&r[0].was, &r[0].now),
            (&json!("Ferari 488"), &json!("Ferrari 488 GTB Evo"))
        );
        assert_eq!(review(&conn, &cfg).unwrap().len(), 1, "asked until settled");
    }

    /// §6.6: a change of spelling only — spaces — raises nothing.
    #[test]
    fn a_change_of_spelling_only_raises_nothing() {
        let (_d, conn, cfg) = base("override-spelling");
        add_car(&conn, "car_a", "Ferari 488");
        crate::overlay::set_mod_field(&conn, "car_a", "display_name_user", Some("Mine")).unwrap();
        review(&conn, &cfg).unwrap();
        set_name(&conn, "car_a", "  Ferari   488 ");
        assert!(review(&conn, &cfg).unwrap().is_empty());
    }

    /// §6.6: a mod that comes to say exactly the correction leaves nothing to
    /// settle — and is watched from there.
    #[test]
    fn a_mod_that_caught_up_exactly_raises_nothing() {
        let (_d, conn, cfg) = base("override-caught-up");
        add_car(&conn, "car_a", "Ferari 488");
        crate::overlay::set_mod_field(&conn, "car_a", "display_name_user", Some("Ferrari 488")).unwrap();
        review(&conn, &cfg).unwrap();
        set_name(&conn, "car_a", "Ferrari 488");
        assert!(review(&conn, &cfg).unwrap().is_empty(), "the mod says the correction");
        set_name(&conn, "car_a", "Ferrari 488 GTB");
        assert_eq!(review(&conn, &cfg).unwrap().len(), 1, "and its next change is asked");
    }

    /// §6.6: keeping the correction remembers the mod's new word and asks no
    /// more; taking the mod's removes the correction.
    #[test]
    fn keeping_or_taking_settles_the_review() {
        let (_d, conn, cfg) = base("override-settle");
        add_car(&conn, "car_a", "Old");
        crate::overlay::set_mod_field(&conn, "car_a", "display_name_user", Some("Mine")).unwrap();
        review(&conn, &cfg).unwrap();
        set_name(&conn, "car_a", "New");
        resolve(&conn, &cfg, "car_a", "name", true).unwrap();
        assert!(review(&conn, &cfg).unwrap().is_empty(), "kept: not asked again");
        set_name(&conn, "car_a", "Newer");
        assert_eq!(review(&conn, &cfg).unwrap().len(), 1, "asked again at the next change");
        resolve(&conn, &cfg, "car_a", "name", false).unwrap();
        let m = crate::overlay::get_mod(&conn, "car_a").unwrap().unwrap();
        assert_eq!(m.display_name_user, None, "the correction is gone");
        assert!(review(&conn, &cfg).unwrap().is_empty());
    }

    /// §6.6: a correction changed by the user is watched from what the mod
    /// says then — editing is not a change of the mod.
    #[test]
    fn an_edited_correction_is_watched_afresh() {
        let (_d, conn, cfg) = base("override-edited");
        add_car(&conn, "car_a", "Old");
        crate::overlay::set_mod_field(&conn, "car_a", "display_name_user", Some("Mine")).unwrap();
        review(&conn, &cfg).unwrap();
        set_name(&conn, "car_a", "New");
        crate::overlay::set_mod_field(&conn, "car_a", "display_name_user", Some("Mine, again")).unwrap();
        assert!(review(&conn, &cfg).unwrap().is_empty(), "stamped anew with the edit");
        crate::overlay::set_mod_field(&conn, "car_a", "display_name_user", None).unwrap();
        review(&conn, &cfg).unwrap();
        let rows: i64 = conn
            .query_row("SELECT COUNT(*) FROM override_seen", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, 0, "a correction gone loses its row");
    }

    /// §6.6, the tech sheet: a value corrected by hand is to review when the
    /// mod's own value changes, and taking the mod's reverts the decision.
    #[test]
    fn a_tech_value_follows_the_same_rule() {
        let (_d, conn, cfg) = base("override-tech");
        add_car(&conn, "car_a", "Car");
        let fact = |n: f64| {
            conn.execute(
                "INSERT OR REPLACE INTO tech_facts (mod_id, version_id, field, source, value) VALUES ('car_a', '', 'power', 'ui', ?1)",
                [json!({"n": n, "unit": "bhp"}).to_string()],
            )
            .unwrap();
        };
        fact(500.0);
        crate::techsheet::save_user(
            &conn,
            "car_a",
            vec![crate::techsheet::Edit {
                field: "power".into(),
                value: json!(520),
                revert: false,
            }],
        )
        .unwrap();
        assert!(review(&conn, &cfg).unwrap().is_empty());
        fact(530.0);
        let r = review(&conn, &cfg).unwrap();
        assert_eq!(r.len(), 1, "the mod's power changed");
        assert_eq!(r[0].field, "tech.power");
        assert_eq!(r[0].now, json!({"n": 530.0, "unit": "bhp"}));
        resolve(&conn, &cfg, "car_a", "tech.power", false).unwrap();
        let sheet = crate::techsheet::effective(&conn, "car_a").unwrap();
        assert!(sheet.edited.is_empty(), "the decision is reverted");
    }

    /// §6.6, the case that started it: a track placed by hand whose update
    /// brings its own coordinates is to review.
    #[test]
    fn a_track_that_now_gives_its_position_is_to_review() {
        let (dir, conn, mut cfg) = base("override-position");
        cfg.ac_install_path = Some(dir.to_path_buf());
        let ui = dir.join("content").join("tracks").join("Test_Override_Pos").join("ui");
        std::fs::create_dir_all(&ui).unwrap();
        std::fs::write(ui.join("ui_track.json"), r#"{"geotags": ["lat", "lon"]}"#).unwrap();
        conn.execute(
            "INSERT INTO mods (id_interne, kind, display_name, created_at) VALUES ('Test_Override_Pos', 'Track', 'T', 'now')",
            [],
        )
        .unwrap();
        let placed = crate::track_position::UserPosition {
            latitude: 42.6268,
            longitude: 9.4204,
            place: None,
        };
        crate::track_position::save(&conn, "Test_Override_Pos", Some(&placed)).unwrap();
        assert!(review(&conn, &cfg).unwrap().is_empty(), "the mod said nothing");
        std::fs::write(ui.join("ui_track.json"), r#"{"geotags": ["42.62", "9.42"]}"#).unwrap();
        let r = review(&conn, &cfg).unwrap();
        assert_eq!(r.len(), 1, "the update gives a position");
        assert_eq!(
            (r[0].field.as_str(), &r[0].was, &r[0].now),
            ("position", &Value::Null, &json!([42.62, 9.42]))
        );
        resolve(&conn, &cfg, "Test_Override_Pos", "position", false).unwrap();
        assert_eq!(crate::track_position::get("test_override_pos"), None, "taken back");
    }
}
