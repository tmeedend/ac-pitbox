//! Classification proposals written by the AI connector (MCP§9, lot 5.2): a
//! **pending batch**, never a direct write.
//!
//! The connector reads names written by strangers (MCP§7), and a "yes" said in
//! the conversation is not visible to the server. So nothing it proposes
//! changes the library: a batch waits in `classification-proposals.json`, the
//! user accepts or ignores it line by line on the Classification screen, and
//! what he accepts becomes his own decisions (`REGLES§2`) with enough recorded
//! to undo the batch in one click (`apply`).
//!
//! - `check`: the closed vocabularies, and the effect of a line, measured.
//! - `apply`: accepting, ignoring, undoing — the only code that writes.
//!
//! The file is the application's own, written synchronously (CLAUDE.md, rule
//! 6) and read leniently: a missing or unreadable one is "no batch".

pub mod apply;
pub mod check;

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::{short, Context, ToolError};

pub const FILE: &str = "classification-proposals.json";
/// MCP§9: a batch a person can read to the end.
pub const MAX_LINES: usize = 200;

/// What one line asks. The connector sends exactly this, tagged by `type`.
///
/// A country filed under "Fictional" (TAXO§7.5) is a `country_alias` whose
/// target is that name: the same decision, the same undo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LineKind {
    /// Two spellings of one brand (TAXO§7.2).
    BrandAlias { from: String, to: String },
    /// A country spelling filed under a country of the game, or "Fictional".
    CountryAlias { from: String, to: String },
    /// A tag that belongs to a car family (TAXO§7.3).
    FamilyTag { tag: String, family: String },
    /// A correction on one mod.
    ModFix(ModFix),
    /// A name rule of the user's (REGLES§3): a car whose name contains the
    /// text gets the tags. There is no brand rule, and none for the class: a
    /// brand is corrected on the mod (`check` says why).
    NameRule {
        name_contains: String,
        #[serde(default)]
        whole_word: bool,
        add: Vec<String>,
    },
    /// A family of the user's (TAXO§3), its icon picked from the embedded set.
    NewFamily {
        /// Not `id`: the line has one, and the two flatten into one object.
        family_id: String,
        name: String,
        icon: String,
        tags: Vec<String>,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModFix {
    pub mod_id: String,
    /// A car: the brand it is filed under, one the library already has.
    pub brand: Option<String>,
    /// A country of the game, or "Fictional".
    pub country: Option<String>,
    pub year: Option<i64>,
    /// A car: the class it is filed under (an id of the catalogue), whatever
    /// the rules compute.
    pub class: Option<String>,
    /// A track: categories added to, and taken off, the computed list.
    pub add_categories: Vec<String>,
    pub remove_categories: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pending,
    Accepted,
    Ignored,
}

/// What a line measured at proposal time: shown beside it, and summed for the
/// batch ("23 corrections · 41 cars reclassified").
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Effect {
    /// Mods whose stored value or family changes.
    pub mods: usize,
    /// A few of them (ids), so the line says which cars it moves.
    pub sample: Vec<String>,
    /// Families a car of the line enters or leaves — a year corrected across
    /// the Classic threshold must say so (TAXO§7.3).
    pub enters: Vec<String>,
    pub leaves: Vec<String>,
}

/// What the line replaced, so that undoing it puts the decision back.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Undo {
    /// A `key → value` entry of the taxonomy overlay: what it held, and
    /// whether the key was a tombstone.
    Alias {
        previous: Option<String>,
        was_removed: bool,
    },
    Tag {
        previous: Option<String>,
    },
    Mod(ModUndo),
    /// The id the overlay gave a rule of the user's.
    Rule {
        id: String,
    },
    Family {
        id: String,
    },
}

/// A decision as it was before the line: `was` is `None` when there was none.
/// A wrapper because `Option<Option<_>>` does not survive JSON.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Was<T> {
    pub was: Option<T>,
}

/// A mod's category decision, as it was.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CategoryState {
    /// Absent from a batch written before the classes.
    #[serde(default)]
    pub class_forced: Option<String>,
    pub added: Vec<String>,
    pub removed: Vec<String>,
}

/// What a `ModFix` replaced, field by field; a field the line did not touch
/// stays `None`. A tech-sheet decision holds `Value::Null` for a forced
/// "unknown".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ModUndo {
    pub brand_user: Option<Was<String>>,
    pub country: Option<Was<serde_json::Value>>,
    pub year: Option<Was<serde_json::Value>>,
    pub decision: Option<Was<CategoryState>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub id: u32,
    #[serde(flatten)]
    pub kind: LineKind,
    pub status: Status,
    #[serde(default)]
    pub effect: Effect,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undo: Option<Undo>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Batch {
    pub id: String,
    /// The assistant's application, as it named itself (MCP§7).
    pub proposed_by: String,
    pub created_at: String,
    /// Set once the user accepted or ignored a line: the connector may no
    /// longer rewrite the batch (MCP§5).
    #[serde(default)]
    pub touched: bool,
    pub lines: Vec<Line>,
}

impl Batch {
    /// Lines still waiting, and the mods they would change.
    pub fn pending(&self) -> impl Iterator<Item = &Line> {
        self.lines.iter().filter(|l| l.status == Status::Pending)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Store {
    #[serde(default)]
    pub batches: Vec<Batch>,
}

pub fn load(dir: &Path) -> Store {
    match std::fs::read_to_string(dir.join(FILE)) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|e| {
            log::warn!("{FILE} unreadable, taken as no batch ({e})");
            Store::default()
        }),
        Err(_) => Store::default(),
    }
}

pub fn save(dir: &Path, store: &Store) -> Result<(), String> {
    let text = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(FILE), text).map_err(|e| e.to_string())
}

// --- propose_classification / update_classification_proposal -------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct ProposalInput {
    pub lines: Vec<LineKind>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Refusal {
    /// Position in the `lines` sent.
    pub index: usize,
    pub code: &'static str,
    pub subject: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Proposed {
    /// `None` when no line survived: nothing was saved.
    pub id: Option<String>,
    pub accepted: usize,
    pub refused: Vec<Refusal>,
    /// The mods the kept lines would change, summed.
    pub mods: usize,
}

/// Checks each line against the library and the lines already waiting; the
/// ones that hold become the batch, the others are told with their code so the
/// assistant corrects them.
fn build(
    ctx: &Context,
    input: &ProposalInput,
    id: &str,
    store: &Store,
) -> Result<(Vec<Line>, Vec<Refusal>), ToolError> {
    if input.lines.len() > MAX_LINES {
        return Err(ToolError::about("TooManyLines", MAX_LINES.to_string()));
    }
    let env = check::Env::new(ctx)?;
    // What is already waiting elsewhere: a line twice is noise to read.
    let mut seen: std::collections::BTreeSet<String> = store
        .batches
        .iter()
        .filter(|b| b.id != id)
        .flat_map(|b| b.pending())
        .map(|l| check::key(&l.kind))
        .collect();
    // What the user ignored does not come back (TAXO§7.2).
    let ignored: std::collections::BTreeSet<String> = store
        .batches
        .iter()
        .flat_map(|b| &b.lines)
        .filter(|l| l.status == Status::Ignored)
        .map(|l| check::key(&l.kind))
        .collect();
    let (mut lines, mut refused) = (Vec::new(), Vec::new());
    for (index, kind) in input.lines.iter().enumerate() {
        let outcome = check::check(&env, kind).and_then(|(kind, effect)| {
            if ignored.contains(&check::key(&kind)) {
                Err(ToolError::about("Ignored", short(&check::key(&kind))))
            } else if seen.insert(check::key(&kind)) {
                Ok((kind, effect))
            } else {
                Err(ToolError::new("Duplicate"))
            }
        });
        match outcome {
            Ok((kind, effect)) => lines.push(Line {
                id: lines.len() as u32 + 1,
                kind,
                status: Status::Pending,
                effect,
                undo: None,
            }),
            Err(e) => refused.push(Refusal {
                index,
                code: e.code,
                subject: e.subject,
            }),
        }
    }
    Ok((lines, refused))
}

fn proposed(id: Option<String>, lines: &[Line], refused: Vec<Refusal>) -> Proposed {
    Proposed {
        id,
        accepted: lines.len(),
        refused,
        mods: lines.iter().map(|l| l.effect.mods).sum(),
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct RulePreviewInput {
    pub name_contains: String,
    #[serde(default)]
    pub whole_word: bool,
    pub add: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RulePreview {
    /// The rule as it would be stored.
    pub name_contains: String,
    pub whole_word: bool,
    pub add: Vec<String>,
    #[serde(flatten)]
    pub effect: Effect,
}

/// MCP§9 (5.3): what a name rule would do, without writing anything — the
/// effect counter of the Rules screen (REGLES§8.3), asked before the rule is
/// proposed. Refused for the reasons a proposed rule is.
pub fn preview_rule(ctx: &Context, input: &RulePreviewInput) -> Result<RulePreview, ToolError> {
    let env = check::Env::new(ctx)?;
    let kind = LineKind::NameRule {
        name_contains: input.name_contains.clone(),
        whole_word: input.whole_word,
        add: input.add.clone(),
    };
    match check::check(&env, &kind)? {
        (
            LineKind::NameRule {
                name_contains,
                whole_word,
                add,
            },
            effect,
        ) => Ok(RulePreview {
            name_contains,
            whole_word,
            add,
            effect,
        }),
        _ => Err(ToolError::new("Internal")),
    }
}

/// MCP§9: files a batch of corrections for the user to accept line by line.
pub fn propose_classification(ctx: &Context, client: &str, input: &ProposalInput) -> Result<Proposed, ToolError> {
    let mut store = load(ctx.config_dir);
    let id = uuid_like(&store);
    let (lines, refused) = build(ctx, input, &id, &store)?;
    if lines.is_empty() {
        return Ok(proposed(None, &lines, refused));
    }
    let out = proposed(Some(id.clone()), &lines, refused);
    store.batches.push(Batch {
        id,
        proposed_by: short(client),
        created_at: chrono::Local::now().to_rfc3339(),
        touched: false,
        lines,
    });
    save(ctx.config_dir, &store).map_err(ToolError::internal)?;
    Ok(out)
}

/// MCP§9: replaces a batch the connector filed, as long as the user has not
/// answered any of its lines.
pub fn update_classification_proposal(ctx: &Context, id: &str, input: &ProposalInput) -> Result<Proposed, ToolError> {
    let mut store = load(ctx.config_dir);
    let at = store
        .batches
        .iter()
        .position(|b| b.id == id)
        .ok_or_else(|| ToolError::about("ProposalNotFound", short(id)))?;
    if store.batches[at].touched {
        return Err(ToolError::about("NotEditableByConnector", short(id)));
    }
    let (lines, refused) = build(ctx, input, id, &store)?;
    if lines.is_empty() {
        return Ok(proposed(None, &lines, refused));
    }
    let out = proposed(Some(id.to_string()), &lines, refused);
    store.batches[at].lines = lines;
    save(ctx.config_dir, &store).map_err(ToolError::internal)?;
    Ok(out)
}

/// A batch id no other batch of the file carries.
fn uuid_like(store: &Store) -> String {
    let mut n = store.batches.len() + 1;
    loop {
        let id = format!("cp-{}-{n}", chrono::Local::now().format("%Y%m%d%H%M%S"));
        if store.batches.iter().all(|b| b.id != id) {
            return id;
        }
        n += 1;
    }
}

#[cfg(test)]
mod tests;
