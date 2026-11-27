//! Lists of links (§4.8): a `.txt` full of addresses of the mods a
//! championship or a pack needs, read into a list the user downloads from.
//!
//! **Nothing here asks the network before a click.** Reading a list only cuts
//! the text into addresses and gives each a state deduced from the address
//! itself and from the base: a list is something somebody else wrote, and
//! dropping it on the window must not make Pit Box call anything.
//!
//! **The states are a safety rule, not a guess at what the address holds.**
//! An address aimed at this machine or its network is refused outright — a
//! crafted list must not get Pit Box, or the browser it hands pages to, to
//! call a router or a NAS. An address the app cannot download meaningfully
//! (plain `http://`, or one whose `#fragment` only a page's script reads, as
//! a Mega key) goes to the browser. Everything else follows the rule of the
//! updates (§4.7, `cup::download_archive`): an archive recognised on its
//! bytes goes to the import, anything else to the browser — still no list of
//! file hosts to keep up to date.
//!
//! Pure except [`read_file`], [`known_archives`] and [`download`].

use std::collections::{HashMap, HashSet};
use std::path::Path;

use rusqlite::Connection;
use serde::Serialize;

use crate::cup::DownloadOutcome;

/// A list is a text file someone wrote by hand: a megabyte is thousands of
/// addresses. Anything larger is not a list, and is not read into memory.
pub const MAX_FILE_BYTES: u64 = 1024 * 1024;

/// More addresses than any list of mods needs; past it, the rest is dropped.
pub const MAX_LINKS: usize = 500;

/// A download is stopped past this size: the largest track archives weigh a
/// few gigabytes, and a link that keeps streaming is filling the disk.
pub const MAX_DOWNLOAD_BYTES: u64 = 16 * 1024 * 1024 * 1024;

/// What the archives a library was imported from are named — lower-case
/// file name → the name of what came out of it.
pub type KnownArchives = HashMap<String, String>;

/// What can be done with one address, from the address alone (§4.8).
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum LinkState {
    /// Aimed at this machine or its network, or carrying credentials: no
    /// gesture at all.
    Refused,
    /// For the browser only.
    Page,
    /// Pit Box tries to download it; what comes back decides.
    Download,
}

/// Why an address is refused.
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Refusal {
    LocalNetwork,
    Credentials,
}

/// One address of a list, as the screen shows it.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Link {
    pub url: String,
    /// The text of its line without the address: what the author called it.
    pub label: Option<String>,
    pub state: LinkState,
    pub refusal: Option<Refusal>,
    /// `https://host/`: what a downloaded archive's `Zone.Identifier` is
    /// matched on.
    pub site: Option<String>,
    /// The id the download goes by — its progress, the archive's name.
    pub download_id: String,
    /// The name of what the library already imported from an archive of the
    /// same name (§4.8, "Déjà importée").
    pub known_as: Option<String>,
}

/// An address and the text of its line, before any state.
#[derive(Debug, Clone, PartialEq)]
pub struct RawLink {
    pub url: String,
    pub label: Option<String>,
}

/// Every `http(s)://` address of `text`, in order, each once.
///
/// Whatever the formatting — one per line, inside a sentence, Markdown
/// `[name](url)`, BBCode `[url=…]name[/url]` — an address ends at the first
/// space, quote, angle or square bracket, and loses the punctuation a
/// sentence puts after it.
pub fn parse(text: &str) -> Vec<RawLink> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for line in text.lines() {
        let urls = urls_in(line);
        if urls.is_empty() {
            continue;
        }
        let label = label_of(line, &urls);
        for url in urls {
            if out.len() >= MAX_LINKS {
                return out;
            }
            if seen.insert(url.clone()) {
                out.push(RawLink {
                    url,
                    label: label.clone(),
                });
            }
        }
    }
    out
}

fn urls_in(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let lower = line.to_ascii_lowercase();
    let mut from = 0;
    while let Some(pos) = next_scheme(&lower, from) {
        let rest = &line[pos..];
        let scheme_len = rest.find("://").map_or(0, |i| i + 3);
        // An IPv6 literal (`https://[::1]/`) opens with a bracket that must
        // not end the address: it is kept, and refused as such by `state_of`.
        let ipv6 = rest[scheme_len..].starts_with('[');
        let end = rest
            .char_indices()
            .find(|&(i, c)| {
                c.is_whitespace()
                    || matches!(c, '"' | '\'' | '<' | '>' | '`')
                    || (matches!(c, '[' | ']') && !(ipv6 && rest[..i].matches(']').count() == 0))
            })
            .map_or(rest.len(), |(i, _)| i);
        let url = trim_trailing(&rest[..end]);
        from = pos + end.max(1);
        // `https://` alone, or a scheme with nothing readable after it.
        if crate::http::split_url(url).is_some() || url.contains('@') || ipv6 {
            out.push(url.to_string());
        }
    }
    out
}

fn next_scheme(lower: &str, from: usize) -> Option<usize> {
    let tail = lower.get(from..)?;
    let https = tail.find("https://");
    let http = tail.find("http://");
    let first = match (https, http) {
        (Some(a), Some(b)) => a.min(b),
        (a, b) => a.or(b)?,
    };
    Some(from + first)
}

/// Punctuation a sentence or a Markdown link leaves after an address. A `)`
/// stays when the address opened one itself (a Wikipedia-style path).
fn trim_trailing(url: &str) -> &str {
    let mut url = url;
    loop {
        let Some(last) = url.chars().last() else { return url };
        let drop = match last {
            '.' | ',' | ';' | ':' | '!' | '?' | '}' => true,
            ')' => url.matches('(').count() < url.matches(')').count(),
            _ => false,
        };
        if !drop {
            return url;
        }
        url = &url[..url.len() - last.len_utf8()];
    }
}

/// The line without its addresses and the separators around them:
/// `Formula Hybrid - https://…` → `Formula Hybrid`.
fn label_of(line: &str, urls: &[String]) -> Option<String> {
    let mut text = line.to_string();
    for url in urls {
        // Replaced by nothing, so the `()` of a Markdown link closes up and
        // goes with the brackets below.
        text = text.replace(url.as_str(), "");
    }
    // Markdown and BBCode around a link.
    for noise in ["[url=", "[/url]", "[url]", "]()", "](", "[", "]", "()"] {
        text = text.replace(noise, " ");
    }
    let label = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(|c: char| matches!(c, '-' | '–' | '—' | ':' | '|' | '•' | '*' | '>' | '=' | ' ' | '#'))
        .to_string();
    (!label.is_empty()).then_some(label)
}

/// The state of one address, from the address alone.
pub fn state_of(url: &str) -> (LinkState, Option<Refusal>) {
    let Some(rest) = url
        .get(..8)
        .filter(|s| s.eq_ignore_ascii_case("https://"))
        .map(|_| &url[8..])
        .or_else(|| {
            url.get(..7)
                .filter(|s| s.eq_ignore_ascii_case("http://"))
                .map(|_| &url[7..])
        })
    else {
        return (LinkState::Refused, Some(Refusal::LocalNetwork));
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.contains('@') {
        return (LinkState::Refused, Some(Refusal::Credentials));
    }
    let Some(parts) = crate::http::split_url(url) else {
        // An IPv6 literal, or nothing readable: never a file host's address.
        return (LinkState::Refused, Some(Refusal::LocalNetwork));
    };
    if is_local_host(&parts.host) {
        return (LinkState::Refused, Some(Refusal::LocalNetwork));
    }
    if !parts.secure || url.contains('#') {
        return (LinkState::Page, None);
    }
    (LinkState::Download, None)
}

/// Whether `host` names this machine or its network: loopback, private and
/// link-local IPv4, `localhost`, and the names only a local network resolves
/// (no dot, or one of the suffixes routers and NAS boxes use).
fn is_local_host(host: &str) -> bool {
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if let Ok(ip) = host.parse::<std::net::Ipv4Addr>() {
        let [a, b, ..] = ip.octets();
        return ip.is_loopback()
            || ip.is_private()
            || ip.is_link_local()
            || ip.is_unspecified()
            || ip.is_broadcast()
            // Carrier-grade NAT (100.64/10): never a public file host.
            || (a == 100 && (64..128).contains(&b));
    }
    // A host whose every label is a number is an address in a legacy form
    // (`192.168.1`, `2130706433`, `0x7f.0.0.1`, `0177.0.0.1`) that the
    // Windows resolver may still read as a local one. A real name always has
    // a label that is not a number (`0x1.com`).
    let numeric = |label: &str| {
        let hex = label.strip_prefix("0x");
        match hex {
            Some(h) => h.chars().all(|c| c.is_ascii_hexdigit()),
            None => !label.is_empty() && label.chars().all(|c| c.is_ascii_digit()),
        }
    };
    if host.split('.').all(numeric) {
        return true;
    }
    !host.contains('.')
        || host == "localhost"
        || [
            ".localhost",
            ".local",
            ".lan",
            ".home",
            ".internal",
            ".intranet",
            ".corp",
            ".home.arpa",
        ]
        .iter()
        .any(|s| host.ends_with(s))
}

/// The id a link downloads under: the name of the archive in its address,
/// without its extension, or `link-<n>`. Only `[A-Za-z0-9._-]`: it becomes a
/// file name in the temp folder.
fn download_id(url: &str, index: usize) -> String {
    let stem = archive_name(url)
        .and_then(|n| n.rsplit_once('.').map(|(s, _)| s.to_string()))
        .map(|s| {
            s.chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                        c
                    } else {
                        '_'
                    }
                })
                .collect::<String>()
        })
        .filter(|s| s.chars().any(|c| c.is_ascii_alphanumeric()));
    match stem {
        Some(s) => format!("{s}-{}", index + 1),
        None => format!("link-{}", index + 1),
    }
}

/// The archive an address names in its last segment, when it names one.
fn archive_name(url: &str) -> Option<String> {
    let name = crate::archive::last_segment(url)?;
    let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
    matches!(ext.as_str(), "zip" | "7z" | "rar").then_some(name)
}

/// Every address with its state, and the name of what the library already
/// holds from an archive of the same name.
pub fn analyse(raw: Vec<RawLink>, known: &KnownArchives) -> Vec<Link> {
    raw.into_iter()
        .enumerate()
        .map(|(i, RawLink { url, label })| {
            let (state, refusal) = state_of(&url);
            let known_as = (state != LinkState::Refused)
                .then(|| archive_name(&url))
                .flatten()
                .and_then(|n| known.get(&n.to_lowercase()).cloned());
            Link {
                site: (state != LinkState::Refused)
                    .then(|| crate::archive::web_origin(&url))
                    .flatten(),
                download_id: download_id(&url, i),
                url,
                label,
                state,
                refusal,
                known_as,
            }
        })
        .collect()
}

/// Reads a list from disk: refused when it is larger than a list can be, or
/// when it holds no address.
pub fn read_file(path: &Path) -> Result<Vec<RawLink>, String> {
    let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > MAX_FILE_BYTES {
        return Err(crate::errors::LINK_LIST_TOO_LARGE.to_string());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let links = parse(&String::from_utf8_lossy(&bytes));
    if links.is_empty() {
        return Err(crate::errors::LINK_LIST_EMPTY.to_string());
    }
    Ok(links)
}

/// The archives the library was imported from, by file name: the name the
/// site served (`source_file_name`) and the one imported (`source_archive`),
/// for mods, layers, skins and sounds, apps and other mods.
pub fn known_archives(conn: &Connection) -> rusqlite::Result<KnownArchives> {
    let sql = "SELECT v.source_file_name, COALESCE(m.display_name_user, m.display_name, m.id_interne)
                 FROM versions v JOIN mods m ON m.id_interne = v.mod_id
               UNION ALL SELECT v.source_archive, COALESCE(m.display_name_user, m.display_name, m.id_interne)
                 FROM versions v JOIN mods m ON m.id_interne = v.mod_id
               UNION ALL SELECT source_archive, COALESCE(display_name_user, name) FROM layers
               UNION ALL SELECT source_archive, COALESCE(display_name_user, name) FROM sub_mods
               UNION ALL SELECT source_archive, COALESCE(display_name_user, id) FROM apps
               UNION ALL SELECT source_archive, COALESCE(display_name_user, id) FROM other_mods";
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, String>(1)?)))?;
    let mut out = KnownArchives::new();
    for row in rows {
        let (archive, name) = row?;
        // A path as well as a bare name: only the file name is compared.
        if let Some(file) = archive.as_deref().and_then(|a| a.rsplit(['/', '\\']).next()) {
            if !file.is_empty() {
                out.entry(file.to_lowercase()).or_insert(name);
            }
        }
    }
    Ok(out)
}

/// Downloads one address of a list into `temp_root` (§4.8). The state is
/// computed again here: the address comes back from the frontend, and only a
/// downloadable one is ever asked for. Past [`MAX_DOWNLOAD_BYTES`] the
/// transfer stops and its partial file is gone.
pub fn download(
    url: &str,
    id: &str,
    temp_root: &Path,
    on_progress: &mut dyn FnMut(u64, Option<u64>) -> bool,
) -> Result<DownloadOutcome, String> {
    if state_of(url).0 != LinkState::Download {
        log::warn!("linklist: refused a download of {url}");
        return Err(crate::errors::LINK_REFUSED.to_string());
    }
    // The id comes back from the frontend too, and becomes a file name in the
    // temp folder: only the characters `download_id` gives one — without a
    // separator, no id can leave the folder it is joined to.
    let safe_id = !id.is_empty()
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if !safe_id {
        log::warn!("linklist: refused the download id {id:?}");
        return Err(crate::errors::LINK_REFUSED.to_string());
    }
    let mut too_large = false;
    let outcome = {
        let mut capped = |received: u64, total: Option<u64>| {
            if received > MAX_DOWNLOAD_BYTES || total.is_some_and(|t| t > MAX_DOWNLOAD_BYTES) {
                too_large = true;
                return false;
            }
            on_progress(received, total)
        };
        crate::cup::download_archive(url, id, temp_root, &mut capped)?
    };
    if too_large {
        log::warn!("linklist: {url} stopped past {MAX_DOWNLOAD_BYTES} bytes");
        return Err(crate::errors::LINK_TOO_LARGE.to_string());
    }
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn urls(text: &str) -> Vec<String> {
        parse(text).into_iter().map(|l| l.url).collect()
    }

    /// Rule (§4.8): every address is found whatever the formatting, without
    /// the punctuation after it, each once.
    #[test]
    fn every_address_is_read_whatever_the_formatting() {
        let text = "Required mods:\n\
            1. Formula Hybrid - https://example.com/files/rss_fh.7z\n\
            See https://www.overtake.gg/downloads/spa.123/, then reload.\n\
            [Lanzo](https://cdn.example.org/lanzo.zip)\n\
            [url=https://mega.nz/file/abc#KEY]Mega mirror[/url]\n\
            \"https://example.com/quoted.rar\"\n\
            duplicate: https://example.com/files/rss_fh.7z\n\
            wiki https://en.wikipedia.org/wiki/Spa_(circuit)\n\
            ipv6 https://[fe80::1]/mod.zip here\n\
            not an address: https:// nor ftp://host/file";
        assert_eq!(
            urls(text),
            vec![
                "https://example.com/files/rss_fh.7z",
                "https://www.overtake.gg/downloads/spa.123/",
                "https://cdn.example.org/lanzo.zip",
                "https://mega.nz/file/abc#KEY",
                "https://example.com/quoted.rar",
                "https://en.wikipedia.org/wiki/Spa_(circuit)",
                "https://[fe80::1]/mod.zip",
            ]
        );
    }

    /// Rule (§4.8): the text of its line names an address.
    #[test]
    fn the_line_names_its_address() {
        let labels: Vec<Option<String>> = parse(
            "Formula Hybrid - https://example.com/a.7z\n\
             [Lanzo V10](https://example.com/b.zip)\n\
             [url=https://example.com/c.rar]Spa 2022[/url]\n\
             https://example.com/d.zip",
        )
        .into_iter()
        .map(|l| l.label)
        .collect();
        assert_eq!(
            labels,
            vec![
                Some("Formula Hybrid".into()),
                Some("Lanzo V10".into()),
                Some("Spa 2022".into()),
                None
            ]
        );
    }

    /// Rule (§4.8): an address aimed at this machine or its network is
    /// refused; plain http and a fragment go to the browser; the rest is
    /// downloaded.
    #[test]
    fn each_address_gets_its_state_from_the_address_alone() {
        use LinkState::*;
        let cases = [
            ("https://example.com/a.7z", Download),
            ("https://example.com/page", Download),
            ("http://example.com/a.7z", Page),
            ("https://mega.nz/file/abc#KEY", Page),
            ("https://localhost/x.zip", Refused),
            ("http://127.0.0.1:8080/x", Refused),
            ("https://192.168.1.1/admin", Refused),
            ("https://10.0.0.5/x.7z", Refused),
            ("https://172.20.0.1/x", Refused),
            ("https://169.254.1.1/x", Refused),
            ("https://100.64.0.1/x", Refused),
            ("https://nas/share/x.zip", Refused),
            ("https://nas.local/x.zip", Refused),
            ("https://box.lan/x", Refused),
            ("https://2130706433/x", Refused),
            ("https://0x7f.0.0.1/x.zip", Refused),
            ("https://0177.0.0.1/x.zip", Refused),
            ("https://0x1.com/x.zip", Download),
            ("https://user:pw@example.com/x.zip", Refused),
            ("https://[::1]/x", Refused),
            ("https://172.32.0.1/x.zip", Download),
        ];
        for (url, want) in cases {
            assert_eq!(state_of(url).0, want, "{url}");
        }
        assert_eq!(state_of("https://user@example.com/").1, Some(Refusal::Credentials));
    }

    /// Rule (§4.8): an address naming an archive the library was imported
    /// from is named after what came out of it; the download id is a safe
    /// file name.
    #[test]
    fn an_archive_already_imported_is_recognised() {
        let known: KnownArchives = [("rss_fh_v2.7z".to_string(), "Formula Hybrid".to_string())].into();
        let links = analyse(
            parse(
                "https://example.com/dl/RSS_FH_v2.7z?token=1\n\
                 https://example.com/dl/other%20car.zip\n\
                 https://localhost/rss_fh_v2.7z\n\
                 https://example.com/page",
            ),
            &known,
        );
        assert_eq!(
            links[0].known_as.as_deref(),
            Some("Formula Hybrid"),
            "same name, any case"
        );
        assert_eq!(links[1].known_as, None);
        assert_eq!(links[2].known_as, None, "a refused address is never matched");
        assert_eq!(links[0].download_id, "RSS_FH_v2-1");
        assert_eq!(links[1].download_id, "other_car-2", "decoded, then made safe");
        assert_eq!(links[3].download_id, "link-4", "no archive name");
        assert_eq!(links[0].site.as_deref(), Some("https://example.com/"));
    }

    /// Rule (§4.8): a file larger than a list, or without any address, is
    /// refused with its reason.
    #[test]
    fn a_file_that_is_no_list_is_refused() {
        let base = crate::testutil::temp_dir("linklist-read");
        let empty = base.join("readme.txt");
        std::fs::write(&empty, "Just some notes, no address.").unwrap();
        assert_eq!(read_file(&empty), Err(crate::errors::LINK_LIST_EMPTY.to_string()));
        let big = base.join("big.txt");
        std::fs::write(&big, vec![b'a'; MAX_FILE_BYTES as usize + 1]).unwrap();
        assert_eq!(read_file(&big), Err(crate::errors::LINK_LIST_TOO_LARGE.to_string()));
        let list = base.join("mods.txt");
        std::fs::write(&list, "https://example.com/a.7z").unwrap();
        assert_eq!(read_file(&list).unwrap().len(), 1);
    }

    /// Rule (§4.8): an address the frontend sends back is checked again, and
    /// a refused or page address is never downloaded.
    #[test]
    fn only_a_downloadable_address_is_downloaded() {
        let base = crate::testutil::temp_dir("linklist-download");
        for url in [
            "https://192.168.1.1/x.zip",
            "http://example.com/x.zip",
            "https://mega.nz/f#k",
        ] {
            let out = download(url, "x", &base, &mut |_, _| true);
            assert_eq!(out, Err(crate::errors::LINK_REFUSED.to_string()), "{url}");
        }
        for id in [r"..\..\Startup\x", "../x", "", "a b"] {
            let out = download("https://example.com/x.zip", id, &base, &mut |_, _| true);
            assert_eq!(out, Err(crate::errors::LINK_REFUSED.to_string()), "id {id:?}");
        }
        assert!(
            std::fs::read_dir(&base).unwrap().next().is_none(),
            "nothing written for a refused address"
        );
    }

    /// Rule (§4.8): the archives of a library are known by file name, from a
    /// bare name or a path, across every table that keeps one.
    #[test]
    fn the_archives_of_the_library_are_known_by_file_name() {
        let base = crate::testutil::temp_dir("linklist-known");
        let conn = crate::overlay::open(&base.join("overlay.sqlite")).unwrap();
        crate::overlay::insert_app(&conn, "Timer", "apps/Timer", Some(r"C:\dl\Timer_1.2.zip"), "now").unwrap();
        conn.execute(
            "INSERT INTO other_mods (id, library_path, source_archive, imported_at) VALUES ('Dolls', 'x', 'Dolls.7z', 'now')",
            [],
        )
        .unwrap();
        let known = known_archives(&conn).unwrap();
        assert_eq!(
            known.get("timer_1.2.zip").map(String::as_str),
            Some("Timer"),
            "from a path"
        );
        assert_eq!(known.get("dolls.7z").map(String::as_str), Some("Dolls"));
    }
}
