//! YouTube as a music source (§16.11, `docs/youtube-music-research.md`).
//!
//! A source of `music.json` is a path — or the address of a YouTube video or
//! playlist, stored in the very same place, as text. The engine does not play
//! it: the official embedded player does, in the interface, the only way the
//! YouTube terms allow (visible, never hidden). The engine still decides
//! *when* it plays, by the same rules as a folder, and tells the interface
//! (`engine::External`).
//!
//! Only the host is read here: what the address holds (video, playlist,
//! start, end) is the interface's business (`src/lib/music/youtube.ts`).

use std::path::Path;

/// The hosts a YouTube address can have. `https` only: an address in `http`
/// is not one Pit Box offers to type, and is left for a missing file.
const HOSTS: &[&str] = &[
    "youtube.com",
    "www.youtube.com",
    "m.youtube.com",
    "music.youtube.com",
    "youtu.be",
];

/// Whether a source is a YouTube address rather than a path.
pub fn is_youtube(source: &Path) -> bool {
    let Some(text) = source.to_str() else { return false };
    let Some(rest) = text
        .get(..8)
        .filter(|s| s.eq_ignore_ascii_case("https://"))
        .map(|_| &text[8..])
    else {
        return false;
    };
    let host = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    HOSTS.contains(&host.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rule (§16.11): a YouTube address is told from a path by its scheme and
    /// host alone; a path or another site never is one.
    #[test]
    fn a_youtube_address_is_told_from_a_path() {
        for yes in [
            "https://www.youtube.com/watch?v=abc&list=PL1",
            "https://youtu.be/abc?t=30",
            "https://music.youtube.com/playlist?list=PL1",
            "HTTPS://WWW.YOUTUBE.COM/watch?v=abc",
        ] {
            assert!(is_youtube(Path::new(yes)), "{yes}");
        }
        for no in [
            r"C:\Music\Menu",
            "http://www.youtube.com/watch?v=abc",
            "https://www.youtube.com.evil.example/watch",
            "https://vimeo.com/123",
            "youtube.com/watch?v=abc",
        ] {
            assert!(!is_youtube(Path::new(no)), "{no}");
        }
    }
}
