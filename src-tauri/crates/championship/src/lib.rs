//! Championships of Pit Box (docs/SPEC-championnats.md, CHAMP§).
//!
//! A season is run round by round; a round is an event (a place and a date),
//! made of ordered sessions over the days of a weekend, which make one or more
//! launches of the game (CHAMP§2). This crate holds everything that can be decided without the
//! disk or the base:
//!
//! - `model`: the entities, as the application stores them.
//! - `ballast`: success ballast, computed from the results.
//! - `format`: the weekend templates and what a launch can be in Quick Drive.
//! - `weekend`: a round's sessions, and the launches of the game they make.
//! - `conditions`: season settings, round overrides, and where a value comes from.
//! - `ruleset`: the points scales and what a ruleset advises and judges.
//! - `discipline`: the built-in rulesets, one per real season (DISC§).
//! - `real_weekend`: the weekend a real season ran, over the advised one.
//! - `recommended`: a ruleset's advice copied into a season, and the drift.
//! - `stewarding`: what the Pit Box app enforces, and the sanctions judged on return.
//! - `classify`: a session's order once its penalties are applied.
//! - `standings`: drivers' and teams' standings, computed, never stored.
//! - `playoffs`: the final phase of a season, applied to the standings.
//! - `grid`: the starting grid of a race whose grid Pit Box builds.
//! - `knockout`: knockout qualifying, its stages, who runs each, its grid.
//! - `hierarchy`: ballast and restrictor spread over the teams.
//! - `validate`: what keeps a round from running, as data rather than sentences.
//! - `classes`: car classes and driver categories of a multiclass season.
//! - `champ`: reading a Content Manager `.champ` and its sidecar.
//! - `copy`: a season duplicated into a new draft.
//! - `lock`: what a launched season no longer lets change.
//! - `calendar`: every round dated, the rounds in the order of their dates.
//! - `simulate`: a race the player left, completed by a draw on their choice.
//! - `session_rules`: what a session's rules say to the player before it runs.

pub mod ballast;
pub mod calendar;
pub mod caution_speeds;
pub mod champ;
pub mod classes;
pub mod classify;
pub mod conditions;
pub mod copy;
pub mod crew;
pub mod discipline;
pub mod fits;
pub mod format;
pub mod grid;
mod heats;
pub mod hierarchy;
pub mod knockout;
pub mod laps;
pub mod lock;
pub mod model;
pub mod one_lap;
pub mod playoffs;
pub mod real_weekend;
pub mod recommended;
pub mod ruleset;
#[cfg(test)]
mod sanctions_table;
pub mod scoring;
pub mod session_rules;
pub mod simulate;
pub mod standings;
pub mod stewarding;
pub mod track_aliases;
pub mod validate;
pub mod weekend;
