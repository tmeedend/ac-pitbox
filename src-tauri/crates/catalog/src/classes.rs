//! The closed catalogue of car classes (SPEC-classes.md section 5): what a car
//! can be classed as, and the proofs that lead there (section 6).
//!
//! A catalogue in the sense of REGLES§2, shipped as `rules/class-catalog.json`
//! next to the taxonomy and rules catalogues: embedded, never copied to the
//! user. `ClassCatalog::classify` is the engine (section 6, steps 2 and 3);
//! the application reads it through `car_classes.rs`. The tests below are the
//! checks of section 9.1, which read no mod.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::taxonomy::family_tag;

/// A class's label is the i18n key `carClasses.<id>`, in every locale.
pub const LABEL_PREFIX: &str = "carClasses.";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassCatalog {
    /// Class id → the pages its period is read from, as in the season data.
    #[serde(default)]
    pub sources: BTreeMap<String, Vec<String>>,
    pub classes: Vec<CarClass>,
    /// Tags that are no class (`endurance`, `hybrid`…): they stay tags.
    #[serde(default)]
    pub traits: BTreeSet<String>,
    /// How a road car no proof reaches is given a class "to confirm"
    /// (SPEC-classes.md section 6, step 4). Absent: no car is deduced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deduction: Option<Deduction>,
}

/// The thresholds of the deduction, measured on the road cars of the reference
/// library already classed (SPEC-classes.md section 6, step 4).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deduction {
    /// A road car of an earlier year is read on the `vintage` steps.
    pub vintage_before: u16,
    pub vintage: Vec<Step>,
    pub modern: Vec<Step>,
    /// A car of the modern ladder that outdoes its time. Absent: none is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tuned: Option<Tuned>,
}

/// What a stock road car of a given year could not reach: above it, a car that
/// the ladder would call a supercar is a tuned car (a Civic Turbo of 1998 with
/// 350 hp/t). Read on the modern ladder only: the vintage steps are not
/// measured.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuned {
    /// The class such a car is given.
    pub class: String,
    /// The classes of the ladder the ceiling applies to (not the hypercars,
    /// which no era's production capped).
    pub over: Vec<String>,
    /// Ascending by year: a year takes the last ceiling it has reached, and
    /// none before the first.
    pub ceilings: Vec<Ceiling>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ceiling {
    pub since: u16,
    pub hp_per_tonne: f64,
}

/// One rung of the ladder: the class a car reaches with at least this power
/// per tonne (and this power). The steps go from the most demanding down, the
/// first met wins, the last asks for nothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub class: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_hp_per_tonne: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_bhp: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CarClass {
    /// Stable, never renamed; the label is the i18n key `carClasses.<id>`.
    pub id: String,
    /// One family of the taxonomy catalogue.
    pub family: String,
    /// Absent for a class with no real-world period (a one-make cup, a kart).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub period: Option<Period>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<Proof>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub name_words: Vec<Proof>,
    /// Every tag of that taxonomy family is a proof (the Misc class).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags_of_family: Option<String>,
    /// Folder ids of Kunos cars, the same for every player: the surest proof,
    /// read before any tag (SPEC-classes.md section 6).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub car_ids: Vec<String>,
    /// Values of the `class` field of a car's `ui_car.json` (lowercased) that
    /// prove the class, when it holds neither `race` nor `street` (`f1`,
    /// `tcr`): read like a tag, in the order of the catalogue.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub file_class: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Period {
    pub from: u16,
    /// Inclusive; absent = still current.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<u16>,
    /// Marked '?' in the working document and confirmed by no source yet.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unsourced: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CarType {
    Race,
    Street,
}

/// One proof and its guards (SPEC-classes.md section 6). Every guard narrows it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proof {
    /// Lowercased, without `#`.
    pub alias: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<u16>,
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub car_type: Option<CarType>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_bhp: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub below_bhp: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with_family: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unless_family: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unless_class: Option<String>,
    /// Whole words of the name that refuse the proof: a tag the author puts on
    /// every car of a range, this one included (« gp » on a car that is none).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unless_name: Option<String>,
    /// A word of the name read like a tag: it competes with the tags in the
    /// order of the catalogue instead of waiting for them to prove nothing.
    /// For a word that names a model whatever its tags say ("GT3 Cup", a
    /// "Huracan ST" tagged GT3).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub as_tag: bool,
}

impl Proof {
    /// No car can satisfy both: their years, their types or their powers
    /// exclude each other. The only way two classes may share a proof
    /// (SPEC-classes.md section 9.1).
    pub fn excludes(&self, other: &Proof) -> bool {
        let years = self.until.zip(other.since).is_some_and(|(u, s)| u < s)
            || other.until.zip(self.since).is_some_and(|(u, s)| u < s);
        let types = self.car_type.zip(other.car_type).is_some_and(|(a, b)| a != b);
        let power = self.below_bhp.zip(other.min_bhp).is_some_and(|(b, m)| b <= m)
            || other.below_bhp.zip(self.min_bhp).is_some_and(|(b, m)| b <= m);
        years || types || power
    }

    /// The car meets every guard. A guard on what the car does not say (its
    /// year, type or power unknown) is not met: such a car is never classed
    /// on a guess (SPEC-classes.md section 6).
    fn holds(&self, car: &CarFacts, cat: &ClassCatalog) -> bool {
        let year = |f: fn(i64, i64) -> bool, bound: Option<u16>| {
            bound.is_none_or(|b| car.year.is_some_and(|y| f(y, i64::from(b))))
        };
        // The proof's own tag does not count: `gra` is both a Group A proof and
        // a tag of the Rally family, and "no rally proof" means no OTHER one.
        let in_family = |f: &str| {
            car.tags
                .iter()
                .any(|t| *t != self.alias && car.tag_family.get(t).is_some_and(|x| x == f))
        };
        // A `race` tag lets a car into a RACE class when its file says street
        // (Kunos ships its Evora GTC as street, a GT4). It never keeps a car out
        // of a ROAD class: the Corvette ZR-1 and the Impreza 22B are street cars
        // that carry the tag, and a road class is what they are. Tags that say
        // both (the road X-Bow R: street, race, gt4) leave the file's word.
        let race_by_tag = car.tags.contains("race") && !car.tags.contains("street");
        year(|y, b| y >= b, self.since)
            && year(|y, b| y <= b, self.until)
            // `street` keeps race cars out of the road classes - by their type,
            // not by a tag; a car whose type is unknown stays in.
            && self.car_type.is_none_or(|t| match t {
                CarType::Race => car.car_type == Some(CarType::Race) || race_by_tag,
                CarType::Street => car.car_type != Some(CarType::Race),
            })
            && self.min_bhp.is_none_or(|m| car.bhp.is_some_and(|p| p >= f64::from(m)))
            && self.below_bhp.is_none_or(|m| car.bhp.is_some_and(|p| p < f64::from(m)))
            && self.with_family.as_deref().is_none_or(in_family)
            && !self.unless_family.as_deref().is_some_and(in_family)
            && !self.unless_class.as_deref().is_some_and(|c| cat.proven(c, car))
            && !self.unless_name.as_deref().is_some_and(|w| has_word(car.name, w))
    }
}

/// What decided a car's class: which kind of proof, its value, and its guards
/// when it has some.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Why {
    pub kind: WhyKind,
    /// The Kunos folder id, the tag, the file's class or the word of the name.
    pub value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof: Option<Proof>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WhyKind {
    Kunos,
    Tag,
    FileClass,
    NameWord,
    /// No proof: the class was deduced from power, weight and year, and waits
    /// for the player to confirm it. `value` is the power per tonne.
    Deduced,
}

/// What a car says, as the classification reads it.
pub struct CarFacts<'a> {
    /// The car's folder id (`ks_ford_gt40`), for the `car_ids` proofs.
    pub id: &'a str,
    /// Every tag of the car - its file's and what the rules made of them -
    /// as [`family_tag`] spells them.
    pub tags: BTreeSet<String>,
    pub name: &'a str,
    /// The `class` field of the car's file, lowercased and trimmed.
    pub file_class: &'a str,
    pub car_type: Option<CarType>,
    /// The best year known (the user's correction, the file's, the game's).
    pub year: Option<i64>,
    pub bhp: Option<f64>,
    pub weight_kg: Option<f64>,
    /// A tag ([`family_tag`]) → the taxonomy family it belongs to, for the family
    /// guards and the Misc class.
    pub tag_family: &'a BTreeMap<String, String>,
}

/// `word` stands in `name` as a word of its own: "GT1" is in "MC12 GT1" and
/// "911 GT1-98", never in "GT100".
fn has_word(name: &str, word: &str) -> bool {
    let (name, word) = (name.to_lowercase(), word.to_lowercase());
    name.match_indices(&word).any(|(i, m)| {
        let before = name[..i].chars().next_back();
        let after = name[i + m.len()..].chars().next();
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(char::is_alphanumeric)
    })
}

impl ClassCatalog {
    pub fn class(&self, id: &str) -> Option<&CarClass> {
        self.classes.iter().find(|c| c.id == id)
    }

    /// The family a class files a car under - none for a class the user made
    /// up, which the catalogue does not know.
    pub fn family_of(&self, id: &str) -> Option<&str> {
        self.class(id).map(|c| c.family.as_str())
    }

    /// The tag proofs of a class: its own, its id when it does not list it
    /// itself (what lets a rule name a class outright), and its family's tags.
    fn tag_proofs<'a>(&'a self, c: &'a CarClass, car: &CarFacts) -> Vec<Proof> {
        let mut out = c.tags.clone();
        if !c.tags.iter().any(|p| p.alias == c.id) {
            out.push(Proof {
                alias: c.id.clone(),
                ..Default::default()
            });
        }
        if let Some(f) = &c.tags_of_family {
            out.extend(
                car.tags
                    .iter()
                    .filter(|t| car.tag_family.get(*t) == Some(f))
                    .map(|t| Proof {
                        alias: t.clone(),
                        ..Default::default()
                    }),
            );
        }
        out
    }

    /// Some proof of `class` holds on the car, ignoring that class's own
    /// `unless_class` (one level is all the catalogue uses).
    fn proven(&self, class: &str, car: &CarFacts) -> bool {
        let Some(c) = self.class(class) else { return false };
        let plain = |p: &Proof| Proof {
            unless_class: None,
            ..p.clone()
        };
        c.car_ids.iter().any(|i| i == car.id)
            || self
                .tag_proofs(c, car)
                .iter()
                .any(|p| car.tags.contains(&p.alias) && plain(p).holds(car, self))
            || c.file_class.iter().any(|v| v == car.file_class)
            || c.name_words
                .iter()
                .any(|p| has_word(car.name, &p.alias) && plain(p).holds(car, self))
    }

    /// The class of a car from what it says (SPEC-classes.md section 6, steps
    /// 2 and 3): its Kunos folder id, else a recognised tag - or the class of
    /// its file, or a word of its name that reads as one - with its guards,
    /// else a word of its name with its guards, else none. When several
    /// classes are proven, **the first in the catalogue wins**: its order is a
    /// priority (the one-make cup first - a "GT3 Cup" tagged `gt3` is a cup
    /// car -, the road classes last - the content categories every mod copies).
    pub fn classify(&self, car: &CarFacts) -> Option<&str> {
        self.classify_why(car).map(|(id, _)| id)
    }

    /// `classify`, and the proof that decided (SPEC-classes.md section 6: the
    /// "Why this class?" line of the sheet).
    pub fn classify_why(&self, car: &CarFacts) -> Option<(&str, Why)> {
        let by_id = self.classes.iter().find(|c| c.car_ids.iter().any(|i| i == car.id));
        if let Some(c) = by_id {
            let why = Why {
                kind: WhyKind::Kunos,
                value: car.id.to_string(),
                proof: None,
            };
            return Some((&c.id, why));
        }
        let by_tag = self.classes.iter().find_map(|c| {
            let tag = self
                .tag_proofs(c, car)
                .into_iter()
                .find(|p| car.tags.contains(&p.alias) && p.holds(car, self))
                .map(|p| Why {
                    kind: WhyKind::Tag,
                    value: p.alias.clone(),
                    proof: Some(p),
                });
            let file = || {
                c.file_class.iter().find(|v| *v == car.file_class).map(|v| Why {
                    kind: WhyKind::FileClass,
                    value: v.clone(),
                    proof: None,
                })
            };
            let word = || self.name_word(c, car, true);
            tag.or_else(file).or_else(word).map(|w| (c.id.as_str(), w))
        });
        by_tag.or_else(|| {
            self.classes
                .iter()
                .find_map(|c| self.name_word(c, car, false).map(|w| (c.id.as_str(), w)))
        })
    }

    /// A class "to confirm" for a road car nothing proves, from its power per
    /// tonne and its year (SPEC-classes.md section 6, step 4). A race car, or a
    /// car whose type, power or weight is not known, is never deduced.
    pub fn deduce(&self, car: &CarFacts) -> Option<(&str, Why)> {
        let d = self.deduction.as_ref()?;
        // A road car by its type: a `race` tag lets a car into a race class, it
        // does not take a street car out of the deduction.
        let road = car.car_type == Some(CarType::Street);
        let (bhp, kg) = (car.bhp.filter(|b| *b > 0.0)?, car.weight_kg.filter(|k| *k > 0.0)?);
        if !road {
            return None;
        }
        let per_tonne = bhp / kg * 1000.0;
        let steps = if car.year.is_some_and(|y| y < i64::from(d.vintage_before)) {
            &d.vintage
        } else {
            &d.modern
        };
        let step = steps
            .iter()
            .find(|s| s.min_hp_per_tonne.is_none_or(|m| per_tonne >= m) && s.min_bhp.is_none_or(|m| bhp >= m))?;
        let why = Why {
            kind: WhyKind::Deduced,
            value: format!("{per_tonne:.0}"),
            proof: None,
        };
        let outdoes_its_time = |t: &Tuned| {
            car.year.is_some_and(|y| {
                t.over.contains(&step.class)
                    && t.ceilings
                        .iter()
                        .rev()
                        .find(|c| y >= i64::from(c.since))
                        .is_some_and(|c| per_tonne > c.hp_per_tonne)
            })
        };
        match d.tuned.as_ref().filter(|t| outdoes_its_time(t)) {
            Some(t) => Some((&t.class, why)),
            None => Some((&step.class, why)),
        }
    }

    /// A word of the name that proves the class; `as_tag_only` keeps those
    /// that compete with the tags.
    fn name_word(&self, c: &CarClass, car: &CarFacts, as_tag_only: bool) -> Option<Why> {
        c.name_words
            .iter()
            .find(|p| (p.as_tag || !as_tag_only) && has_word(car.name, &p.alias) && p.holds(car, self))
            .map(|p| Why {
                kind: WhyKind::NameWord,
                value: p.alias.clone(),
                proof: Some(p.clone()),
            })
    }

    /// The class a category the user forced means (SPEC-classes.md section 6,
    /// step 1), read through the catalogue without rewriting it: the class
    /// `computed` for the car when it lists the tag as a proof - `#gt2`, the
    /// old category of every GTE, forced on a GTE car stays GTE -, else a
    /// class id, else the first class that lists it - guards aside, a
    /// decision is not second-guessed on the car's year -, else a class the
    /// user made up, named by the tag itself.
    pub fn of_decision(&self, forced: &str, computed: Option<&str>) -> String {
        let t = family_tag(forced);
        let lists = |c: &&CarClass| c.tags.iter().any(|p| p.alias == t);
        computed
            .and_then(|id| self.class(id))
            .filter(lists)
            .or_else(|| self.class(&t))
            .or_else(|| self.classes.iter().find(lists))
            .map_or(t, |c| c.id.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::taxonomy::TaxonomyTables;
    use serde_json::Value;

    const CATALOG: &str = include_str!("../../../rules/class-catalog.json");
    const TAXONOMY: &str = include_str!("../../../rules/taxonomy-catalog.json");
    const RULES: &str = include_str!("../../../rules/default-tag-rules.json");
    const FR: &str = include_str!("../../../../src/lib/i18n/locales/fr.json");
    const EN: &str = include_str!("../../../../src/lib/i18n/locales/en.json");
    /// The closed lists of the technical fields (FICHE§8) live on the front.
    const TECH: &str = include_str!("../../../../src/lib/detail/techSheet.ts");

    /// SPEC-classes.md section 6, step 4: the deduction names only classes of
    /// the catalogue, from the most demanding step down to one that asks for
    /// nothing, so every road car with a known power and weight lands somewhere.
    #[test]
    fn the_deduction_ladders_are_sound() {
        let cat: ClassCatalog = serde_json::from_str(CATALOG).unwrap();
        let d = cat.deduction.as_ref().expect("the catalogue ships a deduction");
        for (name, steps) in [("vintage", &d.vintage), ("modern", &d.modern)] {
            assert!(!steps.is_empty(), "{name} has steps");
            for s in steps.iter() {
                assert!(cat.class(&s.class).is_some(), "{name}: class {} exists", s.class);
            }
            let last = steps.last().unwrap();
            assert!(
                last.min_hp_per_tonne.is_none() && last.min_bhp.is_none(),
                "{name}: the last step asks for nothing"
            );
            let asks: Vec<f64> = steps.iter().filter_map(|s| s.min_hp_per_tonne).collect();
            assert!(
                asks.windows(2).all(|w| w[0] > w[1]),
                "{name}: steps go from the most demanding down"
            );
        }
        let t = d.tuned.as_ref().expect("the catalogue ships a tuned ceiling");
        assert!(cat.class(&t.class).is_some(), "the tuned class exists");
        for c in &t.over {
            assert!(
                d.modern.iter().any(|s| &s.class == c),
                "{c}: a step of the modern ladder"
            );
        }
        assert!(
            t.ceilings
                .windows(2)
                .all(|w| w[0].since < w[1].since && w[0].hp_per_tonne < w[1].hp_per_tonne),
            "the ceilings rise with the years"
        );
        assert!(
            t.ceilings.first().is_some_and(|c| c.since >= d.vintage_before),
            "no ceiling on the vintage ladder"
        );
    }

    /// Series, championships, organisers and makes no shipped label may
    /// carry (SPEC-classes.md section 4). Matched as whole words, case ignored. Technical
    /// homologation names (GT3, Group C, LMP2…) are allowed and absent here.
    const PROTECTED_NAMES: &[&str] = &[
        "formula 1",
        "formula one",
        "f1",
        "formula 2",
        "f2",
        "formula 3",
        "f3",
        "formula 4",
        "f4",
        "formula 3000",
        "f3000",
        "gp2",
        "gp3",
        "formula ford",
        "formula regional",
        "skip barber",
        "skipbarber",
        "indycar",
        "indy",
        "champ car",
        "champcar",
        "cart",
        "nascar",
        "arca",
        "dtm",
        "itc",
        "btcc",
        "stw",
        "drm",
        "tcr",
        "wtcr",
        "wtcc",
        "trans am",
        "trans-am",
        "ta2",
        "imsa",
        "gto",
        "can-am",
        "can am",
        "super gt",
        "jgtc",
        "gt500",
        "gt300",
        "le mans",
        "wec",
        "elms",
        "fia",
        "aco",
        "porsche",
        "ferrari",
        "lamborghini",
        "audi",
        "ford",
        "bmw",
        "mercedes",
        "chevrolet",
    ];

    fn catalog() -> ClassCatalog {
        serde_json::from_str(CATALOG).expect("class-catalog.json parses")
    }

    fn taxonomy() -> TaxonomyTables {
        serde_json::from_str(TAXONOMY).expect("taxonomy-catalog.json parses")
    }

    fn label(locale: &str, id: &str) -> Option<String> {
        let v: Value = serde_json::from_str(locale).expect("locale parses");
        let key = format!("{LABEL_PREFIX}{id}");
        key.split('.').fold(&v, |v, k| &v[k]).as_str().map(str::to_owned)
    }

    /// Every proof of the catalogue, with its kind and class; `tags_of_family`
    /// expanded to the family's tags.
    fn all_proofs(cat: &ClassCatalog, tax: &TaxonomyTables) -> Vec<(&'static str, String, Proof)> {
        let mut out = Vec::new();
        for c in &cat.classes {
            for p in &c.tags {
                out.push(("tag", c.id.clone(), p.clone()));
            }
            // Its id, which proves a class that does not list it (`classify`).
            if !c.tags.iter().any(|p| p.alias == c.id) {
                let alias = c.id.clone();
                out.push((
                    "tag",
                    c.id.clone(),
                    Proof {
                        alias,
                        ..Default::default()
                    },
                ));
            }
            for p in &c.name_words {
                out.push(("word", c.id.clone(), p.clone()));
            }
            for v in &c.file_class {
                out.push((
                    "file",
                    c.id.clone(),
                    Proof {
                        alias: v.clone(),
                        ..Default::default()
                    },
                ));
            }
            for id in &c.car_ids {
                out.push((
                    "id",
                    c.id.clone(),
                    Proof {
                        alias: id.clone(),
                        ..Default::default()
                    },
                ));
            }
            if let Some(f) = &c.tags_of_family {
                let fam = tax
                    .families
                    .iter()
                    .find(|x| &x.id == f)
                    .expect("tags_of_family names a family");
                for t in &fam.tags {
                    out.push((
                        "tag",
                        c.id.clone(),
                        Proof {
                            alias: family_tag(t),
                            ..Default::default()
                        },
                    ));
                }
            }
        }
        out
    }

    /// The values of one technical field's closed list in `techSheet.ts`.
    fn tech_choices(field: &str) -> BTreeSet<String> {
        let start = TECH
            .find(&format!("  {field}: ["))
            .unwrap_or_else(|| panic!("{field} in CHOICES"));
        let line = &TECH[start..start + TECH[start..].find(']').expect("closed list")];
        line.split('"').skip(1).step_by(2).map(str::to_owned).collect()
    }

    /// SPEC-classes.md section 9.1: every class has a unique id, a family of the
    /// taxonomy catalogue and a label in the reference locales.
    #[test]
    fn every_class_has_a_unique_id_a_family_and_a_label_in_fr_and_en() {
        let cat = catalog();
        let families: BTreeSet<String> = taxonomy().families.into_iter().map(|f| f.id).collect();
        let mut seen = BTreeSet::new();
        for c in &cat.classes {
            assert!(seen.insert(&c.id), "class id {} appears twice", c.id);
            assert!(
                families.contains(&c.family),
                "class {} names unknown family {}",
                c.id,
                c.family
            );
            for (name, locale) in [("fr", FR), ("en", EN)] {
                let l = label(locale, &c.id);
                assert!(l.is_some_and(|l| !l.is_empty()), "class {} has no {name} label", c.id);
            }
            if let Some(p) = &c.period {
                assert!(
                    p.to.is_none_or(|to| to >= p.from),
                    "class {} ends before it starts",
                    c.id
                );
            }
        }
        for id in cat.sources.keys() {
            assert!(seen.contains(id), "sources name unknown class {id}");
        }
    }

    /// SPEC-classes.md section 9.1: two classes share a proof only when a year, type or
    /// power guard separates them.
    #[test]
    fn two_classes_share_a_proof_only_when_a_guard_separates_them() {
        let (cat, tax) = (catalog(), taxonomy());
        let proofs = all_proofs(&cat, &tax);
        for (i, (kind_a, class_a, a)) in proofs.iter().enumerate() {
            for (kind_b, class_b, b) in &proofs[i + 1..] {
                if kind_a == kind_b && class_a != class_b && a.alias == b.alias {
                    assert!(
                        a.excludes(b),
                        "{kind_a} `{}` leads to both {class_a} and {class_b} with nothing to tell them apart",
                        a.alias
                    );
                }
            }
        }
    }

    /// The guard of the check above: overlapping years do not separate.
    #[test]
    fn proofs_overlapping_in_years_do_not_exclude_each_other() {
        let p = |since, until| Proof {
            alias: "gt2".into(),
            since,
            until,
            ..Default::default()
        };
        assert!(
            p(None, Some(2010)).excludes(&p(Some(2011), None)),
            "2010 and 2011 are apart"
        );
        assert!(!p(None, Some(2011)).excludes(&p(Some(2011), None)), "2011 is in both");
        let bhp = |min_bhp, below_bhp| Proof {
            alias: "gt2".into(),
            min_bhp,
            below_bhp,
            ..Default::default()
        };
        assert!(
            bhp(Some(600), None).excludes(&bhp(None, Some(600))),
            "600 bhp is one side only"
        );
    }

    /// SPEC-classes.md section 4: no shipped label of a class, a family or a
    /// track type carries a protected name.
    #[test]
    fn no_shipped_label_carries_a_protected_name() {
        let words = |s: &str| {
            format!(
                " {} ",
                s.to_lowercase()
                    .replace(|c: char| !c.is_alphanumeric() && c != '-', " ")
            )
        };
        for (name, locale) in [("fr", FR), ("en", EN)] {
            let v: Value = serde_json::from_str(locale).expect("locale parses");
            for group in ["carClasses", "families", "trackCategories"] {
                let labels = v[group].as_object().unwrap_or_else(|| panic!("{name} has {group}"));
                for (key, l) in labels {
                    let l = words(l.as_str().unwrap_or_default());
                    for p in PROTECTED_NAMES {
                        assert!(
                            !l.contains(&format!(" {p} ")),
                            "{name} label {group}.{key} carries `{p}`"
                        );
                    }
                }
            }
        }
    }

    /// SPEC-classes.md section 9.1: every output of a shipped car rule is a declared
    /// class, trait, family tag or technical field.
    #[test]
    fn every_shipped_rule_output_is_declared() {
        let (cat, tax) = (catalog(), taxonomy());
        let rules: Value = serde_json::from_str(RULES).expect("default-tag-rules.json parses");
        let car = &rules["car"];
        let mut declared: BTreeSet<String> = cat.classes.iter().map(|c| c.id.clone()).collect();
        declared.extend(cat.traits.iter().cloned());
        declared.extend(tax.families.iter().flat_map(|f| f.tags.iter().map(|t| family_tag(t))));

        let mut gaps = BTreeSet::new();
        let list = |k: &str| car[k].as_array().cloned().unwrap_or_default();
        for (kind, field) in [
            ("name_to_tag", "add"),
            ("class_fix", "add"),
            ("year_to_tag", "add"),
            ("tag_merge", "to"),
        ] {
            for rule in list(kind) {
                for out in rule[field].as_array().into_iter().flatten().filter_map(Value::as_str) {
                    if !declared.contains(&family_tag(out)) {
                        gaps.insert(family_tag(out));
                    }
                }
            }
        }
        for rule in list("class_fix") {
            let t = rule["set_class"].as_str();
            assert!(
                matches!(t, None | Some("race" | "street")),
                "class_fix {} sets type {t:?}",
                rule["id"]
            );
        }
        for (field, rules) in car["extraction_specs"].as_object().expect("extraction_specs") {
            let Some(rules) = rules.as_array() else { continue };
            let choices = tech_choices(field);
            for rule in rules {
                let set = rule["set"].as_str().unwrap_or_default();
                assert!(choices.contains(set), "{} sets {field} to undeclared {set}", rule["id"]);
            }
        }

        assert!(
            gaps.is_empty(),
            "rule outputs neither class, trait nor family tag: {gaps:?}"
        );
    }
}
