//! Where to find what a season lacks (MCP§8): the sources an AI assistant
//! proposed with its draft, and the Content Manager registry when it knows
//! the id — as the list of links shows them (§4.8).
//!
//! Nothing here downloads: the screen hands these lines to the list of links,
//! where each download is a click, and every archive goes through the
//! ordinary import.

use std::collections::BTreeSet;

use serde::Serialize;

use crate::cup::Registry;
use crate::linklist::{self, KnownArchives, Link, RawLink};
use crate::overlay::ProposedSource;

/// Where a line comes from: said on screen, so the user knows a model wrote
/// an address (MCP§10).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    /// Content Manager's registry: the author registered the mod there.
    Cup,
    /// Written by the assistant.
    Assistant,
}

#[derive(Debug, Clone, Serialize)]
pub struct SourceLink {
    /// `car` or `track`.
    pub kind: String,
    pub id: String,
    pub name: String,
    pub origin: Origin,
    /// The assistant, for an address it wrote.
    pub client: Option<String>,
    pub link: Link,
}

/// The lines for the content still missing: a source whose content is
/// installed meanwhile drops out. For each id, the registry's line first
/// when it lists the id — a source its author registered is safer than an
/// address a model wrote — then the assistant's.
pub fn links(
    sources: &[ProposedSource],
    installed: impl Fn(&str, &str) -> bool,
    registry: Option<&Registry>,
    known: &KnownArchives,
) -> Vec<SourceLink> {
    let mut meta: Vec<(String, String, String, Origin, Option<String>)> = Vec::new();
    let mut raw: Vec<RawLink> = Vec::new();
    let mut seen_cup = BTreeSet::new();
    for s in sources.iter().filter(|s| !installed(&s.kind, &s.id)) {
        let in_registry = registry.and_then(|r| r.get(&(s.kind.clone(), s.id.to_lowercase())));
        let cup_kind = if s.kind == "car" { "Car" } else { "Track" };
        if let Some(url) = in_registry
            .filter(|l| !l.limited)
            .and_then(|_| crate::cup::download_url(cup_kind, &s.id))
        {
            if seen_cup.insert((s.kind.clone(), s.id.to_lowercase())) {
                meta.push((s.kind.clone(), s.id.clone(), s.name.clone(), Origin::Cup, None));
                raw.push(RawLink {
                    url,
                    label: Some(s.name.clone()),
                });
            }
        }
        meta.push((
            s.kind.clone(),
            s.id.clone(),
            s.name.clone(),
            Origin::Assistant,
            Some(s.client.clone()),
        ));
        raw.push(RawLink {
            url: s.url.clone(),
            label: Some(s.name.clone()),
        });
    }
    linklist::analyse(raw, known)
        .into_iter()
        .zip(meta)
        .map(|(link, (kind, id, name, origin, client))| SourceLink {
            kind,
            id,
            name,
            origin,
            client,
            link,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cup::Latest;

    fn source(kind: &str, id: &str, url: &str) -> ProposedSource {
        ProposedSource {
            kind: kind.into(),
            id: id.into(),
            name: format!("{id} name"),
            url: url.into(),
            client: "Claude".into(),
        }
    }

    /// MCP§8: the registry's line comes first when it lists the id, the
    /// assistant's after it, each said for what it is.
    #[test]
    fn the_registry_comes_before_the_assistant() {
        let mut registry = Registry::new();
        registry.insert(
            ("car".into(), "f1_1991_mclaren".into()),
            Latest {
                version: "1.0".into(),
                limited: false,
            },
        );
        let lines = links(
            &[source("car", "F1_1991_McLaren", "https://example.com/mp4-6.zip")],
            |_, _| false,
            Some(&registry),
            &KnownArchives::new(),
        );
        assert_eq!(lines.len(), 2, "the registry's line and the assistant's");
        assert_eq!(lines[0].origin, Origin::Cup, "the registry first");
        assert!(
            lines[0].link.url.contains("acstuff.club/cup/car/"),
            "{}",
            lines[0].link.url
        );
        assert_eq!(
            (lines[1].origin, lines[1].client.as_deref()),
            (Origin::Assistant, Some("Claude")),
            "then the assistant, named"
        );
    }

    /// MCP§8: an author who keeps a mod off programs (`limited`) gets no
    /// registry line, and content installed meanwhile drops out.
    #[test]
    fn limited_entries_and_installed_content_drop_out() {
        let mut registry = Registry::new();
        registry.insert(
            ("track".into(), "paid_track".into()),
            Latest {
                version: "1.0".into(),
                limited: true,
            },
        );
        let lines = links(
            &[
                source("track", "paid_track", "https://example.com/t.zip"),
                source("car", "already_here", "https://example.com/c.zip"),
            ],
            |kind, id| kind == "car" && id == "already_here",
            Some(&registry),
            &KnownArchives::new(),
        );
        assert_eq!(lines.len(), 1, "only the assistant's line of the paid track");
        assert_eq!(
            lines[0].origin,
            Origin::Assistant,
            "no registry line for a limited entry"
        );
    }

    /// §4.8: an address aimed at this machine keeps the list's refusal.
    #[test]
    fn the_list_rules_apply() {
        let lines = links(
            &[source("car", "x", "http://192.168.1.10/x.zip")],
            |_, _| false,
            None,
            &KnownArchives::new(),
        );
        assert_eq!(
            lines[0].link.state,
            linklist::LinkState::Refused,
            "the box at home is refused"
        );
    }
}
