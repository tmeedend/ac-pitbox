//! Classes of a multiclass season (CHAMP§7.3, DISC§4.4): the car classes a
//! ruleset declares, deduced from a car's tags and family, and the driver
//! categories, each advising a band of AI level.

use serde::{Deserialize, Serialize};

use crate::model::Entry;

/// A car class (GT3, GT4…): the tags, then the families, that put a car in it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarClass {
    pub id: String,
    /// Shown as written; `None` for a built-in class, named in the player's
    /// language from its id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub families: Vec<String>,
    /// The category of the driver who qualifies the car (DISC§12.2: the
    /// Bronze of the crew); any driver when unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qualifying_category: Option<String>,
    /// A category the crew must hold (DISC§12: a Bronze in Pro/Am), said by
    /// the validation, never blocking.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crew_requires: Option<String>,
}

/// A driver category (Pro, Gold, Silver, Bronze), and the AI levels it
/// advises: from `ai_level[0]` included to `ai_level[1]`, which belongs to the
/// category above.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriverCategory {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub ai_level: [u32; 2],
}

/// The category whose band holds AI level `level`; the top band holds its
/// own upper bound (100). The Rust twin of `categoryOfLevel` in
/// `src/lib/championship/classes.ts`.
pub fn category_of_level(categories: &[DriverCategory], level: u32) -> Option<&str> {
    let top = categories.iter().map(|c| c.ai_level[1]).max()?;
    categories
        .iter()
        .find(|c| (level >= c.ai_level[0] && level < c.ai_level[1]) || (c.ai_level[1] == top && level == top))
        .map(|c| c.id.as_str())
}

/// The game's range of AI levels (the session screen's `AI_LEVEL_MIN`/`MAX`).
pub const AI_LEVEL_MIN: i64 = 70;
pub const AI_LEVEL_MAX: i64 = 100;

/// Moves every category's band by `shift` together, within the game's range
/// (CHAMP§14.1bis). The Rust twin of `shiftedBands` in
/// `src/lib/championship/wizard.ts`.
pub fn shift_categories(categories: &mut [DriverCategory], shift: i32) {
    let moved = |n: u32| (i64::from(n) + i64::from(shift)).clamp(AI_LEVEL_MIN, AI_LEVEL_MAX) as u32;
    for c in categories {
        c.ai_level = [moved(c.ai_level[0]), moved(c.ai_level[1])];
    }
}

/// The class a car falls in, by its tags first, since one family can hold
/// several classes (GT3 and GT4 are both `gt`): among the classes whose tags it
/// carries, the most precise — matched on a tag no other class lists — else the
/// first. Without a tag, the first of its family.
pub fn deduce_car_class<'a>(classes: &'a [CarClass], family: Option<&str>, tags: &[String]) -> Option<&'a str> {
    let carried: Vec<String> = tags.iter().map(|t| compared(t)).collect();
    let carries = |t: &String| carried.contains(&compared(t));
    let listed = |t: &String| {
        let t = compared(t);
        classes
            .iter()
            .filter(|c| c.tags.iter().any(|x| compared(x) == t))
            .count()
    };
    let tagged: Vec<&CarClass> = classes.iter().filter(|c| c.tags.iter().any(carries)).collect();
    let in_family = |c: &&CarClass| family.is_some_and(|f| c.families.iter().any(|x| x.eq_ignore_ascii_case(f)));
    tagged
        .iter()
        .find(|c| c.tags.iter().any(|t| carries(t) && listed(t) == 1))
        .or_else(|| tagged.first())
        .copied()
        .or_else(|| classes.iter().find(in_family))
        .map(|c| c.id.as_str())
}

/// A tag as it is compared: the rules write theirs with a `#` and in lower
/// case, the mods' files do neither.
fn compared(tag: &str) -> String {
    tag.trim().trim_start_matches('#').to_lowercase()
}

/// One table of a multiclass season: a car class, a category, or both.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ClassKey {
    pub car_class: Option<String>,
    pub category: Option<String>,
}

impl ClassKey {
    pub fn holds(&self, e: &Entry) -> bool {
        self.car_class.as_ref().is_none_or(|c| e.car_class.as_ref() == Some(c))
            && self.category.as_ref().is_none_or(|c| e.category.as_ref() == Some(c))
    }
}

/// The class tables of a season (CHAMP§9.3), coarsest first: each car class,
/// then each category within it. A single car class has no table of its own —
/// it would repeat its categories' sum, or the overall table. Only the classes
/// some entry is in.
pub fn tables(car_classes: &[CarClass], categories: &[DriverCategory], entries: &[Entry]) -> Vec<ClassKey> {
    let used = |k: &ClassKey| entries.iter().any(|e| k.holds(e));
    let cars: Vec<Option<String>> = match car_classes.len() {
        0 => vec![None],
        _ => car_classes.iter().map(|c| Some(c.id.clone())).collect(),
    };
    let mut out = Vec::new();
    for car in &cars {
        if car_classes.len() > 1 {
            out.push(ClassKey {
                car_class: car.clone(),
                category: None,
            });
        }
        for cat in categories {
            out.push(ClassKey {
                car_class: car.clone(),
                category: Some(cat.id.clone()),
            });
        }
    }
    out.retain(used);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn class(id: &str, tags: &[&str], families: &[&str]) -> CarClass {
        CarClass {
            id: id.into(),
            name: None,
            tags: tags.iter().map(|s| s.to_string()).collect(),
            families: families.iter().map(|s| s.to_string()).collect(),
            qualifying_category: None,
            crew_requires: None,
        }
    }

    fn tags(of: &[&str]) -> Vec<String> {
        of.iter().map(|s| s.to_string()).collect()
    }

    /// DISC§12: a Group C car is a C1 unless a tag says C2 — among the classes
    /// that take it, the most precise wins, not the first listed.
    #[test]
    fn a_group_c_car_tagged_c2_goes_to_c2_and_to_c1_otherwise() {
        let rules = crate::ruleset::builtin_by_id("builtin-group-c-1985").unwrap();
        // As the Kunos 962C reads: its file's tags, then the rules'.
        let car = |extra: &[&str]| {
            let mut t = tags(&["#Proto C", "prototype C", "#prototypes group c", "prototype"]);
            t.extend(tags(extra));
            deduce_car_class(&rules.car_classes, None, &t).map(str::to_string)
        };
        assert_eq!(car(&[]).as_deref(), Some("c1"), "by default");
        for c2 in ["c2", "#C2", "group c2", "#Group C2"] {
            assert_eq!(car(&[c2]).as_deref(), Some("c2"), "{c2}");
        }
        let first = crate::ruleset::builtin_by_id("builtin-group-c-1982").unwrap();
        assert_eq!(
            deduce_car_class(&first.car_classes, None, &tags(&["c2", "group c"])),
            Some("c1"),
            "1982 has no C2"
        );
    }

    /// CHAMP§7.3: tags first, since GT3 and GT4 share the family gt; the
    /// family only when no tag says.
    #[test]
    fn a_car_class_is_deduced_from_tags_then_family() {
        let classes = [class("gt3", &["gt3"], &["gt"]), class("gt4", &["gt4"], &["gt"])];
        let tags = |t: &[&str]| t.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            deduce_car_class(&classes, Some("gt"), &tags(&["GT4"])),
            Some("gt4"),
            "the tag wins"
        );
        assert_eq!(
            deduce_car_class(&classes, Some("gt"), &[]),
            Some("gt3"),
            "the family alone: the first"
        );
        assert_eq!(
            deduce_car_class(&classes, Some("cup"), &[]),
            None,
            "outside every class"
        );
    }

    /// CHAMP§14.1bis: the bands move together and stay in the game's range.
    #[test]
    fn shifting_the_categories_moves_every_band_within_the_game_range() {
        let mut cats = vec![
            DriverCategory {
                id: "pro".into(),
                name: None,
                ai_level: [95, 100],
            },
            DriverCategory {
                id: "bronze".into(),
                name: None,
                ai_level: [72, 85],
            },
        ];
        shift_categories(&mut cats, -4);
        assert_eq!(cats[0].ai_level, [91, 96], "moved down by 4");
        assert_eq!(cats[1].ai_level, [70, 81], "held at the game's lowest level");
        shift_categories(&mut cats, 10);
        assert_eq!(cats[0].ai_level, [100, 100], "held at the game's highest level");
    }

    /// A season saved before the shift existed reads with its bands as the
    /// ruleset gives them.
    #[test]
    fn a_season_saved_before_the_shift_reads_it_as_zero() {
        let s: crate::model::SeasonSettings =
            serde_json::from_value(serde_json::json!({ "ai_level": 90, "aggression": 20 })).unwrap();
        assert_eq!(s.category_shift, 0, "no shift");
        assert_eq!(s.ai_level, 90, "the rest as saved");
    }
}
