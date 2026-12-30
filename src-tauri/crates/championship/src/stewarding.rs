//! Stewarding (DISC§5, DISC§6): what the Pit Box app enforces during a race,
//! with the season's numbers, and what Pit Box judges on the way back from
//! the facts the app noted.
//!
//! The app notes facts; the sanctions that need the whole race, or a time,
//! are decided here, where they are tested. What the app does on its own in
//! the race (DRS kept shut, fuel put back, a drive-through called) is said in
//! `resources/csp/pitbox_referee/pitbox_referee.lua`.
//!
//! `sanctions`: the season's numbers; `journal`: the facts; `judge`: the
//! judgement.

mod journal;
mod judge;
mod sanctions;

pub use journal::*;
pub use judge::*;
pub use sanctions::*;

#[cfg(test)]
mod tests;
