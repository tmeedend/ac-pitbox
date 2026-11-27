//! What an export says of a music instead of its path (§16.10): a path names a
//! file of this machine and never leaves it (EXPORT R2), but the mood it sets
//! is worth sharing. The other machine gets a **hint** — what kind of source
//! it was, its name, title and artist, its number of tracks, its Steam
//! soundtrack, and the link its owner gave — enough for a person to find the
//! same music. A hint never plays: it becomes a music only once the person
//! picks a source of their own.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::steam::Soundtrack;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HintKind {
    /// A playlist.
    #[default]
    Folder,
    /// A single track, looped.
    File,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MusicHint {
    pub kind: HintKind,
    /// The folder's or the file's name, without the path or the extension.
    pub name: String,
    /// From the tags: a track's own, a folder's first track's.
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    /// A folder's number of tracks.
    pub tracks: Option<usize>,
    /// The Steam soundtrack it is, or belongs to, by its store name: the same
    /// on every machine, so the other one can match it without a search.
    pub steam: Option<String>,
    /// A page to find it, typed by its owner — `https` only.
    pub link: Option<String>,
}

/// Only an `https` address leaves, and only one: a shared file comes from
/// someone else, and what it opens must be a web page.
pub fn safe_link(raw: &str) -> Option<String> {
    let s = raw.trim();
    let rest = s.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let ok = !host.is_empty()
        && host.contains('.')
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':'));
    ok.then(|| s.to_string())
}

fn same_path(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().trim_end_matches(['\\', '/']).to_lowercase()
        == b.to_string_lossy().trim_end_matches(['\\', '/']).to_lowercase()
}

/// The link its owner gave this source, paths compared without case.
pub fn link_of(path: &Path, links: &BTreeMap<PathBuf, String>) -> Option<String> {
    links
        .iter()
        .find(|(p, _)| same_path(p, path))
        .and_then(|(_, l)| safe_link(l))
}

/// The hint of a source. Reads its tags and counts its tracks: off the
/// window thread, like the export that calls it.
pub fn of_source(path: &Path, links: &BTreeMap<PathBuf, String>, steam: &[Soundtrack]) -> MusicHint {
    // A YouTube address (§16.11) is no path of this machine: it leaves as the
    // link that finds it again, its own address.
    if super::youtube::is_youtube(path) {
        let address = path.to_string_lossy().into_owned();
        return MusicHint {
            kind: HintKind::File,
            name: "YouTube".to_string(),
            title: None,
            artist: None,
            album: None,
            tracks: None,
            steam: None,
            link: safe_link(&address),
        };
    }
    // A source gone (a drive unplugged) is told by its name: an audio
    // extension is a track, not an empty playlist.
    let is_file = path.is_file() || (!path.exists() && super::scan::has_audio_extension(path));
    let stem = |p: &Path| {
        let name = if is_file { p.file_stem() } else { p.file_name() };
        name.map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    };
    let first = if is_file {
        Some(path.to_path_buf())
    } else {
        super::scan::list_tracks(path).into_iter().next()
    };
    let tags = first.as_deref().map(super::tags::read);
    let soundtrack = steam
        .iter()
        .find(|s| same_path(&s.path, path) || (is_file && path.parent().is_some_and(|d| same_path(&s.path, d))));
    MusicHint {
        kind: if is_file { HintKind::File } else { HintKind::Folder },
        name: stem(path),
        title: tags.as_ref().and_then(|t| t.title.clone()).filter(|_| is_file),
        artist: tags.as_ref().and_then(|t| t.artist.clone()),
        album: tags.as_ref().and_then(|t| t.album.clone()),
        tracks: (!is_file).then(|| super::scan::list_tracks(path).len()),
        steam: soundtrack.map(|s| s.name.clone()),
        link: link_of(path, links),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// §16.10: a file is named by its stem, a folder by its name with its
    /// count; the owner's link comes along, paths compared without case.
    #[test]
    fn a_hint_names_the_source_without_its_path() {
        let base = crate::testutil::temp_dir("music-hint");
        let folder = base.join("Mood");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("a.mp3"), b"not really audio").unwrap();
        std::fs::write(folder.join("b.mp3"), b"not really audio").unwrap();
        let mut links = BTreeMap::new();
        links.insert(
            PathBuf::from(folder.to_string_lossy().to_uppercase()),
            "https://youtu.be/x".to_string(),
        );

        let h = of_source(&folder, &links, &[]);
        assert_eq!(h.kind, HintKind::Folder);
        assert_eq!(h.name, "Mood");
        assert_eq!(h.tracks, Some(2));
        assert_eq!(h.link.as_deref(), Some("https://youtu.be/x"));

        let gone = of_source(&base.join("gone/theme.mp3"), &BTreeMap::new(), &[]);
        assert_eq!(
            (gone.kind, gone.name.as_str()),
            (HintKind::File, "theme"),
            "a missing track stays a track"
        );

        let file = of_source(&folder.join("a.mp3"), &BTreeMap::new(), &[]);
        assert_eq!(
            (file.kind, file.name.as_str(), file.tracks),
            (HintKind::File, "a", None)
        );
        assert_eq!(file.title, None, "untagged: the name stands in");
        let json = serde_json::to_string(&h).unwrap();
        assert!(
            !json.contains(&*base.to_string_lossy().replace('\\', "\\\\")),
            "no path in a hint: {json}"
        );
    }

    /// A Steam soundtrack is named, a track inside it too.
    #[test]
    fn a_steam_soundtrack_is_named() {
        let base = crate::testutil::temp_dir("music-hint-steam");
        let ost = base.join("OST");
        std::fs::create_dir_all(&ost).unwrap();
        std::fs::write(ost.join("01.mp3"), b"x").unwrap();
        let steam = vec![Soundtrack {
            name: "Some Game Soundtrack".into(),
            path: ost.clone(),
            track_count: 1,
        }];
        assert_eq!(
            of_source(&ost, &BTreeMap::new(), &steam).steam.as_deref(),
            Some("Some Game Soundtrack")
        );
        assert_eq!(
            of_source(&ost.join("01.mp3"), &BTreeMap::new(), &steam)
                .steam
                .as_deref(),
            Some("Some Game Soundtrack"),
        );
    }

    /// A shared file comes from someone else: only an `https` page leaves.
    #[test]
    fn only_https_links_are_kept() {
        assert!(safe_link("https://open.spotify.com/track/1").is_some());
        assert!(safe_link("  https://www.youtube.com/watch?v=1 ").is_some());
        assert!(safe_link("http://example.com").is_none(), "not https");
        assert!(safe_link("file:///C:/x.exe").is_none());
        assert!(safe_link("javascript:alert(1)").is_none());
        assert!(safe_link("https://").is_none());
    }

    /// §16.11: a YouTube source leaves as its own address, never as a path
    /// read for tags.
    #[test]
    fn a_youtube_source_leaves_as_its_address() {
        let address = "https://www.youtube.com/watch?v=RFi98VZETm0&t=600&end=900";
        let hint = of_source(Path::new(address), &BTreeMap::new(), &[]);
        assert_eq!(hint.link.as_deref(), Some(address), "the address finds it again");
        assert_eq!(hint.name, "YouTube");
        assert_eq!(hint.tracks, None, "no folder counted");
    }
}
