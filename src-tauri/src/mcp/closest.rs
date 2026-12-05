//! The ids nearest to one the library does not have (MCP§5): an assistant
//! that wrote `ks_ferarri_488_gt3` gets the three it most likely meant, and
//! corrects itself instead of giving up.
//!
//! Compared on the id and on the name the user sees, both folded to letters
//! and digits: a model guesses an id from a name as often as it misspells
//! one. No dependency for a dozen lines of edit distance.

use rusqlite::Connection;

use crate::overlay;

/// At most this many suggestions.
const KEEP: usize = 3;

/// Below this likeness, a candidate is noise rather than a suggestion.
const FLOOR: f64 = 0.4;

/// The ids among `candidates` — `(id, name)` — nearest to `wanted`, best
/// first, at most three, none below the floor.
pub fn closest<'a>(wanted: &str, candidates: impl IntoIterator<Item = (&'a str, Option<&'a str>)>) -> Vec<String> {
    let wanted = fold(wanted);
    let mut scored: Vec<(f64, &str)> = candidates
        .into_iter()
        .map(|(id, name)| {
            let by_name = name.map_or(0.0, |n| likeness(&wanted, &fold(n)));
            (likeness(&wanted, &fold(id)).max(by_name), id)
        })
        .filter(|(score, _)| *score >= FLOOR)
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(b.1)));
    scored.into_iter().take(KEEP).map(|(_, id)| id.to_string()).collect()
}

/// The library's mods of these kinds (`Car`, `Track`) nearest to `wanted`.
pub fn closest_mods(conn: &Connection, kinds: &[&str], wanted: &str) -> Vec<String> {
    let mods = overlay::list_mods(conn)
        .inspect_err(|e| log::warn!("mcp: library unreadable for suggestions ({e})"))
        .unwrap_or_default();
    closest(
        wanted,
        mods.iter()
            .filter(|m| kinds.contains(&m.kind.as_str()))
            .map(|m| (m.id_interne.as_str(), m.display_name.as_deref())),
    )
}

fn fold(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// 1 for the same text, 0 for nothing in common. One containing the other
/// (`spa` in `ks_spa`) is near, whatever the length gap.
fn likeness(a: &str, b: &str) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let edits = 1.0 - distance(a, b) as f64 / a.chars().count().max(b.chars().count()) as f64;
    if a.contains(b) || b.contains(a) {
        edits.max(0.8)
    } else {
        edits
    }
}

/// Levenshtein distance, in characters.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (above + 1).min(row[j] + 1).min(diagonal + usize::from(ca != *cb));
            diagonal = above;
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// MCP§5: a misspelt id, a name written in place of an id, and a guess
    /// with nothing near — the last gets no suggestion rather than noise.
    #[test]
    fn the_nearest_ids_are_suggested_best_first() {
        let cars = [
            ("ks_ferrari_488_gt3", Some("Ferrari 488 GT3")),
            ("ks_ferrari_458_gt2", Some("Ferrari 458 GT2")),
            ("ks_mazda_mx5_cup", Some("Mazda MX-5 Cup")),
            ("rss_gtm_lanzo_v8", Some("RSS GTM Lanzo V8")),
        ];
        let got = closest("ks_ferarri_488_gt3", cars);
        assert_eq!(got.first().map(String::as_str), Some("ks_ferrari_488_gt3"), "{got:?}");
        assert!(got.len() <= KEEP);

        assert_eq!(
            closest("Mazda MX5 Cup", cars).first().map(String::as_str),
            Some("ks_mazda_mx5_cup"),
            "a name for an id"
        );
        assert!(
            closest("bugatti_type_35", cars).is_empty(),
            "nothing near: nothing said"
        );
    }

    #[test]
    fn distance_counts_edits() {
        assert_eq!(distance("kitten", "sitting"), 3);
        assert_eq!(distance("", "abc"), 3);
        assert_eq!(distance("spa", "spa"), 0);
    }
}
