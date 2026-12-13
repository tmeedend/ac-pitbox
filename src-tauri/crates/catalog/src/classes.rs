//! The closed catalogue of car classes (SPEC-classes.md section 5): what a car
//! can be classed as, and the proofs that lead there (section 6).
//!
//! A catalogue in the sense of REGLES§2, shipped as `rules/class-catalog.json`
//! next to the taxonomy and rules catalogues: embedded, never copied to the
//! user. Nothing reads it yet - the engine moves onto it at step 3 of the
//! SPEC-classes.md section 12 schedule. The tests below are the checks of its
//! section 9.1, which read no mod.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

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

    /// Rule outputs that are not, today, a class, a trait, a family tag or
    /// a declared technical field: the work of step 3 (SPEC-classes.md section 12).
    /// This list may only shrink - a new gap fails, and so does a gap fixed
    /// but still listed.
    const KNOWN_GAPS: &[&str] = &[
        "gt",
        "imsa gto",
        "jdm",
        "openwheeler",
        "truck",
        "utility",
        "vintage",
        "vintage gt",
        "vintage racecar",
        "wsc60",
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

    fn norm(tag: &str) -> String {
        tag.trim().trim_start_matches('#').to_lowercase()
    }

    /// Every proof of the catalogue, with its kind and class; `tags_of_family`
    /// expanded to the family's tags.
    fn all_proofs(cat: &ClassCatalog, tax: &TaxonomyTables) -> Vec<(&'static str, String, Proof)> {
        let mut out = Vec::new();
        for c in &cat.classes {
            for p in &c.tags {
                out.push(("tag", c.id.clone(), p.clone()));
            }
            for p in &c.name_words {
                out.push(("word", c.id.clone(), p.clone()));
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
                            alias: norm(t),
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
    /// class, trait, family tag or technical field - except the known gaps,
    /// which may only shrink.
    #[test]
    fn every_shipped_rule_output_is_declared_but_the_known_gaps() {
        let (cat, tax) = (catalog(), taxonomy());
        let rules: Value = serde_json::from_str(RULES).expect("default-tag-rules.json parses");
        let car = &rules["car"];
        let mut declared: BTreeSet<String> = cat.classes.iter().map(|c| c.id.clone()).collect();
        declared.extend(cat.traits.iter().cloned());
        declared.extend(tax.families.iter().flat_map(|f| f.tags.iter().map(|t| norm(t))));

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
                    if !declared.contains(&norm(out)) {
                        gaps.insert(norm(out));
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

        let known: BTreeSet<String> = KNOWN_GAPS.iter().map(|s| s.to_string()).collect();
        let new: Vec<_> = gaps.difference(&known).collect();
        let fixed: Vec<_> = known.difference(&gaps).collect();
        assert!(
            new.is_empty(),
            "rule outputs neither class, trait nor family tag: {new:?}"
        );
        assert!(fixed.is_empty(), "gaps fixed, remove them from KNOWN_GAPS: {fixed:?}");
    }
}
