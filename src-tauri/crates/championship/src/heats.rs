//! The heats of a round and the races they lead to (DISC§14.4): the groups a
//! heat runs, the cars a final takes from them.

use crate::grid::{Earlier, GridRule, Key};

impl Earlier<'_> {
    /// What the heats of a round are split on, alternately (DISC§14.4): its
    /// latest qualifying before them, else the standings before the round.
    pub(crate) fn split_order(&self, key: Key) -> Vec<String> {
        let quali = self
            .before
            .iter()
            .filter(|(k, l)| k.0 == key.0 && *k < key && l.kind.is_qualifying())
            .map(|(k, _)| *k)
            .max();
        let order = match quali {
            Some(q) => self.at(q).unwrap_or_default(),
            None => self.standings_until((key.0, 0)),
        };
        self.with_every_entry(order)
    }

    /// The cars a rule lets start, when it does not let everyone (DISC§14.4):
    /// a heat its group, a final the first of the heats.
    pub(crate) fn cars_of(&self, rule: &GridRule, at: Key) -> Option<Vec<String>> {
        match rule {
            GridRule::Heat { heat, of } => {
                let of = (*of).max(1) as usize;
                let heat = (*heat as usize).clamp(1, of) - 1;
                let order = self.split_order(at);
                Some(
                    order
                        .into_iter()
                        .enumerate()
                        .filter(|(i, _)| i % of == heat)
                        .map(|(_, id)| id)
                        .collect(),
                )
            }
            GridRule::HeatsFinal { qualified } => self
                .heats_merged(at)
                .map(|o| o.into_iter().take(*qualified as usize).collect()),
            _ => None,
        }
    }

    /// The heats of the round run before `at`, by place: every heat's first,
    /// then every heat's second, heat by heat.
    pub(crate) fn heats_merged(&self, at: Key) -> Option<Vec<String>> {
        let round = &self.champ.rounds[at.0];
        let heats: Vec<Vec<String>> = (0..at.1.min(round.sessions.len()))
            .filter(|&r| matches!(round.sessions[r].grid, Some(GridRule::Heat { .. })))
            .filter_map(|r| self.at((at.0, r)))
            .collect();
        let longest = heats.iter().map(Vec::len).max()?;
        Some(
            (0..longest)
                .flat_map(|place| heats.iter().filter_map(move |h| h.get(place).cloned()))
                .collect(),
        )
    }
}
