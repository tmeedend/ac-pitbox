//! The one rule for a name already taken: the same name followed by the
//! first free number, from 2 (« Season (2) »). Saved grids, sessions and
//! weather plans written by the AI connector (MCP§9) name a copy this way.

/// `asked`, or `asked (n)` for the first `n` from 2 that `taken` refuses.
pub fn numbered(asked: &str, taken: impl Fn(&str) -> bool) -> String {
    let mut name = asked.to_string();
    let mut n = 2;
    while taken(&name) {
        name = format!("{asked} ({n})");
        n += 1;
    }
    name
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A free name is kept; a taken one gets the first free number.
    #[test]
    fn a_taken_name_gets_the_first_free_number() {
        assert_eq!(numbered("A", |_| false), "A", "free: unchanged");
        let taken = ["A", "A (2)"];
        assert_eq!(numbered("A", |n| taken.contains(&n)), "A (3)", "first free number");
    }
}
