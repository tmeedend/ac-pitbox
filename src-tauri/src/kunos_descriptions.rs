//! Pit Box's own descriptions of the Kunos tracks (§5bis.3): the game only
//! gives each of them a place name (« Autodromo di Monza »), where its cars
//! have a real text. Shipped in `rules/kunos-track-descriptions.json`, in
//! every language of the interface.
//!
//! They stand in front of the game's line as a translation would, so nothing
//! is replaced: that line is one click away, and a text of the user's wins.

use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

use serde::Deserialize;

const RAW: &str = include_str!("../rules/kunos-track-descriptions.json");

#[derive(Deserialize)]
struct Entry {
    /// What the game's `ui_track.json` says: ours shows only in front of that.
    game: String,
    /// Language → text.
    #[serde(flatten)]
    texts: BTreeMap<String, Option<String>>,
}

static TABLE: LazyLock<HashMap<String, Entry>> =
    LazyLock::new(|| serde_json::from_str(RAW).expect("rules/kunos-track-descriptions.json is shipped valid"));

/// Our texts for this track, by language - none when its file no longer says
/// what the game does: someone described it (a layer, an edit in Content
/// Manager), and that text is the one to show.
pub fn of_track(id: &str, native: Option<&str>) -> Option<&'static BTreeMap<String, Option<String>>> {
    let entry = TABLE.get(id)?;
    (native?.trim() == entry.game).then_some(&entry.texts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kunos_dates;
    use crate::modscan::ModKind;

    /// Rule: every Kunos track has a text, in every language of the interface
    /// and in no other.
    #[test]
    fn every_kunos_track_is_described_in_every_language() {
        let mut languages: Vec<&str> = crate::mcp::descriptions::LANGUAGES.iter().map(|(c, _)| *c).collect();
        languages.sort();
        for (id, entry) in TABLE.iter() {
            assert!(kunos_dates::is_official(ModKind::Track, id), "{id} is a Kunos track");
            let written: Vec<&str> = entry.texts.keys().map(String::as_str).collect();
            assert_eq!(written, languages, "languages of {id}");
            let filled = |t: &Option<String>| t.as_deref().is_some_and(|t| !t.trim().is_empty());
            assert!(entry.texts.values().all(filled), "no empty text for {id}");
        }
        for id in kunos_dates::track_ids() {
            assert!(TABLE.contains_key(id), "{id} has no description");
        }
    }

    /// Rule: a text someone wrote in the track's file is never hidden.
    #[test]
    fn ours_only_stands_in_front_of_the_game_s_own_line() {
        assert!(
            of_track("monza", Some("Autodromo di Monza ")).is_some(),
            "the game's line"
        );
        assert!(of_track("monza", Some("My lap notes")).is_none(), "a file edited since");
        assert!(of_track("monza", None).is_none(), "no line to stand in front of");
        assert!(of_track("some_mod", Some("Autodromo di Monza")).is_none(), "a mod");
    }
}
