//! The small map beside a track's position (§6.5), from OpenStreetMap's tiles.
//!
//! Their usage policy sets how: the app names itself (`app_user_agent`), a
//! tile is kept at least a week, and only what is on screen is asked for.

use std::path::{Path, PathBuf};
use std::time::Duration;

const HOST: &str = "tile.openstreetmap.org";
const TIMEOUT_MS: i32 = 8000;
/// A track does not move: a month, well over the week the policy asks for.
const FRESH: Duration = Duration::from_secs(30 * 24 * 3600);
const MAX_ZOOM: u32 = 19;

/// The tile on disk, asked for when it is missing or old. An old one still
/// serves when the server does not answer; `None` is no map to show.
/// Blocking: call it off the window thread.
/// shortcut: nothing evicts the cache. At the zoom shown the whole world is
/// 256 tiles; cap it if the map ever shows a closer view.
pub fn tile(cache: &Path, zoom: u32, x: u32, y: u32) -> Option<PathBuf> {
    tile_from(cache, zoom, x, y, |path| {
        let r = crate::http::get(HOST, path, &crate::http::app_user_agent(), TIMEOUT_MS)?;
        if r.status != 200 {
            log::warn!("track map: {HOST}{path} answered {}", r.status);
            return None;
        }
        Some(r.body)
    })
}

fn tile_from(cache: &Path, zoom: u32, x: u32, y: u32, fetch: impl FnOnce(&str) -> Option<Vec<u8>>) -> Option<PathBuf> {
    if zoom > MAX_ZOOM || x >= 1 << zoom || y >= 1 << zoom {
        return None;
    }
    let file = cache.join(format!("{zoom}-{x}-{y}.png"));
    let age = file
        .metadata()
        .and_then(|m| m.modified())
        .ok()
        .map(|t| t.elapsed().unwrap_or_default());
    if age.is_some_and(|a| a < FRESH) {
        return Some(file);
    }
    if let Some(body) = fetch(&format!("/{zoom}/{x}/{y}.png")).filter(|b| b.starts_with(b"\x89PNG")) {
        match std::fs::create_dir_all(cache).and_then(|()| std::fs::write(&file, body)) {
            Ok(()) => return Some(file),
            Err(e) => log::warn!("track map: {} not kept: {e}", file.display()),
        }
    }
    age.map(|_| file)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rule (§6.5): a tile is asked for once, then read from the disk; an old
    /// one still shows when the server does not answer.
    #[test]
    fn a_tile_is_asked_for_once() {
        let dir = crate::testutil::temp_dir("track-map");
        let png = || Some(b"\x89PNG tile".to_vec());
        assert!(
            tile_from(&dir, 12, 1, 2, |_| None).is_none(),
            "offline, never seen: no map"
        );
        assert!(
            tile_from(&dir, 12, 1, 2, |_| Some(b"<html>".to_vec())).is_none(),
            "a page is not a tile"
        );
        let file = tile_from(&dir, 12, 1, 2, |path| {
            assert_eq!(path, "/12/1/2.png");
            png()
        })
        .expect("fetched");
        let again = tile_from(&dir, 12, 1, 2, |_| panic!("asked for twice"));
        assert_eq!(again.as_ref(), Some(&file), "from the disk");

        let old = std::time::SystemTime::now() - FRESH - Duration::from_secs(60);
        let f = std::fs::File::options().write(true).open(&file).unwrap();
        f.set_modified(old).unwrap();
        drop(f);
        assert_eq!(
            tile_from(&dir, 12, 1, 2, |_| None),
            Some(file),
            "old, but better than none"
        );
        assert!(
            tile_from(&dir, 1, 2, 0, |_| panic!("not a tile")).is_none(),
            "off the map"
        );
    }
}
