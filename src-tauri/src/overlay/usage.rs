//! Usage tracking (§6): which mods were launched, and how often.

use std::collections::{HashMap, HashSet};

use super::*;

/// Pose/incrémente le marqueur « essayé » d'un mod au lancement d'une session.
pub fn mark_launched(conn: &Connection, mod_id: &str, ts: &str) -> rusqlite::Result<()> {
    conn.execute(
        r#"INSERT INTO usage (mod_id, launched, launch_count, last_launched)
           VALUES (?1, 1, 1, ?2)
           ON CONFLICT(mod_id) DO UPDATE SET
               launched = 1,
               launch_count = usage.launch_count + 1,
               last_launched = ?2"#,
        params![mod_id, ts],
    )?;
    Ok(())
}

/// What the base knows of the use of the mods, read in one go for a whole
/// list (§6).
#[derive(Debug, Default)]
pub struct UsageMarks {
    /// Mods launched at least once from Pit Box.
    pub launched: HashSet<String>,
    /// Kilometres driven on other machines, brought by a library export
    /// (EXPORT§4.1); only the mods that have some.
    pub elsewhere_km: HashMap<String, f64>,
}

pub fn usage_marks(conn: &Connection) -> rusqlite::Result<UsageMarks> {
    let mut stmt = conn.prepare("SELECT mod_id, launched, elsewhere_km FROM usage")?;
    let rows = stmt.query_map([], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?, r.get::<_, f64>(2)?))
    })?;
    let mut marks = UsageMarks::default();
    for row in rows {
        let (id, launched, km) = row?;
        if km > 0.0 {
            marks.elsewhere_km.insert(id.clone(), km);
        }
        if launched {
            marks.launched.insert(id);
        }
    }
    Ok(marks)
}
