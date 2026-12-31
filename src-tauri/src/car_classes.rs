//! The class of a car (SPEC-classes.md sections 5 and 6): the shipped class
//! catalogue, and what the application reads through it.
//!
//! The catalogue is its own file, `rules/class-catalog.json`, embedded and read
//! on every start, never copied to the user (REGLES§2) - like the taxonomy
//! catalogue. The class lives beside the category, never in its place
//! (`mods.class_id`): `category` and `category_user` keep the meaning they had,
//! and a category the user forced is read through the catalogue's aliases, not
//! rewritten.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use pitbox_catalog::classes::{CarFacts, CarType, ClassCatalog, Why};
use pitbox_catalog::taxonomy::{family_tag, lookup};

use crate::rules::Rules;

pub(crate) const CATALOG: &str = include_str!("../rules/class-catalog.json");

pub fn catalog() -> &'static ClassCatalog {
    static CAT: OnceLock<ClassCatalog> = OnceLock::new();
    CAT.get_or_init(|| serde_json::from_str(CATALOG).expect("the embedded class catalogue must be valid"))
}

/// What a car says, as `harmonize::compute` hands it over.
pub struct Car<'a> {
    /// The car's folder id, for the Kunos cars the catalogue knows by it.
    pub id: &'a str,
    pub raw_tags: &'a [String],
    pub rule_tags: &'a [String],
    pub name: &'a str,
    /// The `class` field of the file, as it came.
    pub file_class: &'a str,
    /// `race` or `street`, as the rules settled it.
    pub car_type: Option<&'a str>,
    pub year: Option<i64>,
    pub bhp: Option<f64>,
    pub weight_kg: Option<f64>,
}

/// The class the catalogue gives a car from its tags (its file's and the
/// rules') and its name - steps 2 and 3 of SPEC-classes.md section 6 - and the
/// proof that decided.
pub fn classify_why(rules: &Rules, car: &Car) -> Option<(String, Why)> {
    let tag_family = lookup(&rules.car.category_families);
    let tags: BTreeSet<String> = car
        .raw_tags
        .iter()
        .chain(car.rule_tags)
        .map(|t| family_tag(t))
        .collect();
    let car_type = match car.car_type {
        Some("race") => Some(CarType::Race),
        Some("street") => Some(CarType::Street),
        _ => None,
    };
    let file_class = car.file_class.trim().to_lowercase();
    let facts = CarFacts {
        id: car.id,
        tags,
        name: car.name,
        file_class: &file_class,
        car_type,
        year: car.year,
        bhp: car.bhp,
        weight_kg: car.weight_kg,
        tag_family: &tag_family,
    };
    let cat = catalog();
    cat.classify_why(&facts)
        .or_else(|| cat.deduce(&facts))
        .map(|(id, why)| (id.to_string(), why))
}

/// The class a car shows: the class the user filed it under, else the
/// computed one.
pub fn shown(class_forced: Option<&str>, computed: Option<&str>) -> Option<String> {
    class_forced.or(computed).map(str::to_string)
}

/// A class's name in English, for what is read by a model rather than shown on
/// a screen (the connector). A class of the user's, which has no translation,
/// reads as its id.
pub fn english_label(id: &str) -> String {
    static EN: OnceLock<std::collections::BTreeMap<String, String>> = OnceLock::new();
    let labels = EN.get_or_init(|| {
        let en: serde_json::Value = serde_json::from_str(include_str!("../../src/lib/i18n/locales/en.json"))
            .expect("the embedded English locale must be valid");
        en.get("carClasses")
            .and_then(|c| c.as_object())
            .map(|c| {
                c.iter()
                    .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_string())))
                    .collect()
            })
            .unwrap_or_default()
    });
    labels.get(id).cloned().unwrap_or_else(|| id.replace('_', " "))
}

/// Every tag the catalogue knows and the class it leads to - what turns a tag
/// remembered by an old filter, grid or session into a class
/// (SPEC-classes.md section 6, step 1): a class's own tags, guards aside, and
/// its id. The first class listing a tag wins, as for a category forced before
/// the classes.
pub fn aliases() -> std::collections::BTreeMap<String, String> {
    let cat = catalog();
    let mut out = std::collections::BTreeMap::new();
    for c in &cat.classes {
        for alias in c.tags.iter().map(|p| p.alias.as_str()).chain([c.id.as_str()]) {
            out.entry(alias.to_string())
                .or_insert_with(|| cat.of_decision(alias, None));
        }
    }
    out
}

/// A tag the class catalogue reads - a proof (an alias, a class id) or a trait:
/// the rules no longer rewrite it, so it is no "unknown tag" for the survey.
pub fn is_known_tag(tag: &str) -> bool {
    static TAGS: OnceLock<BTreeSet<String>> = OnceLock::new();
    TAGS.get_or_init(|| {
        let cat = catalog();
        cat.classes
            .iter()
            .flat_map(|c| c.tags.iter().map(|p| p.alias.clone()).chain([c.id.clone()]))
            .chain(cat.traits.iter().cloned())
            .collect()
    })
    .contains(&family_tag(tag))
}

/// The family a class adds to a car's own (SPEC-classes.md section 6): none
/// for a class the user made up, and never Classic, which is read on the year
/// alone (TAXO§7.3) - the vintage road classes belong to it in the catalogue,
/// they do not make a car Classic.
pub fn family_of(class_id: &str) -> Option<&'static str> {
    catalog().family_of(class_id).filter(|f| *f != "classic")
}

/// `family_of`, when the families table in force has it: a family the user
/// deleted - or one an older catalogue did not have yet - reaches no car,
/// as `familiesOfTags` reads it on the front.
pub fn family_in(rules: &Rules, class_id: Option<&str>) -> Option<String> {
    let f = family_of(class_id?)?;
    rules
        .car
        .category_families
        .iter()
        .any(|x| x.id == f)
        .then(|| f.to_string())
}

/// A car's families (SPEC-classes.md section 6): those its tags reach and the
/// one its class adds, each once, in the families table's order - the twin of
/// `familiesOfTags` (`families.ts`). Which tags count is the caller's: the
/// library also reads the category the user forced, the survey never the tags
/// the user typed.
pub fn families<'a>(rules: &Rules, tags: impl IntoIterator<Item = &'a String>, class: Option<&str>) -> Vec<String> {
    let owner = lookup(&rules.car.category_families);
    let mut hit: BTreeSet<String> = tags
        .into_iter()
        .filter_map(|t| owner.get(&family_tag(t)).cloned())
        .collect();
    hit.extend(family_in(rules, class));
    rules
        .car
        .category_families
        .iter()
        .filter(|f| hit.contains(&f.id))
        .map(|f| f.id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::harmonize::{compute, family_tags, FileValues};
    use crate::modscan::ModKind;
    use crate::rules::default_rules;

    /// The class the shipped rules and catalogue give a car, from what its
    /// `ui_car.json` says - every case below copies a real one of the library
    /// (its folder name in the comment), never made-up metadata.
    fn class_of(tags: &str, name: &str, class: &str, year: Option<i64>, bhp: &str) -> Option<String> {
        kunos_class_of("", tags, name, class, year, bhp)
    }

    /// The class and "to confirm" flag of a street car from its file, power and
    /// weight - the cases below are cars of the reference library.
    fn deduction_of(tags: &str, name: &str, year: i64, bhp: f64, kg: f64) -> (Option<String>, bool) {
        let tags: Vec<String> = tags.split(',').map(str::to_string).collect();
        let own = FileValues {
            year: Some(year),
            bhp: Some(bhp),
            weight_kg: Some(kg),
            ..Default::default()
        };
        let h = compute(&default_rules(), ModKind::Car, &tags, name, "street", own);
        (h.class_id, h.class_deduced)
    }

    /// `class_of` for a car known by its folder id too (a Kunos car).
    fn kunos_class_of(id: &str, tags: &str, name: &str, class: &str, year: Option<i64>, bhp: &str) -> Option<String> {
        let tags: Vec<String> = tags.split(',').map(str::to_string).collect();
        let own = FileValues {
            car_id: id,
            year,
            bhp: crate::techsheet::ui::power_bhp(Some(bhp)),
            layouts: &[],
            ..Default::default()
        };
        compute(&default_rules(), ModKind::Car, &tags, name, class, own).class_id
    }

    /// SPEC-classes.md section 6, step 4: a road car no proof reaches is given a
    /// class "to confirm" from its power per tonne and its year; a race car, a
    /// car whose power or weight is unknown, or one a proof reaches never is.
    #[test]
    fn a_road_car_nothing_proves_is_deduced_from_power_and_weight() {
        let deduce = |tags: &str, class: &str, year: Option<i64>, bhp: f64, kg: f64| {
            let tags: Vec<String> = tags.split(',').map(str::to_string).collect();
            let own = FileValues {
                car_id: "",
                year,
                bhp: Some(bhp),
                weight_kg: Some(kg),
                ..Default::default()
            };
            let h = compute(&default_rules(), ModKind::Car, &tags, "Test car", class, own);
            (h.class_id, h.class_deduced)
        };
        for (bhp, kg, year, class) in [
            (60.0, 900.0, 1995, "everyday"),
            (150.0, 1000.0, 1995, "road_small_sports"),
            (300.0, 1200.0, 1995, "road_sports"),
            (500.0, 1400.0, 2005, "road_super"),
            (800.0, 1400.0, 2015, "road_hyper"),
            (200.0, 1000.0, 1955, "road_vintage_gt"),
            (80.0, 1200.0, 1935, "road_vintage_touring"),
        ] {
            let (id, deduced) = deduce("rwd", "street", Some(year), bhp, kg);
            assert_eq!(id.as_deref(), Some(class), "{bhp} bhp, {kg} kg, {year}");
            assert!(deduced, "{class} is to confirm");
        }
        assert_eq!(
            deduce("rwd,race", "race", Some(2000), 500.0, 1000.0),
            (None, false),
            "a race car is never deduced"
        );
        assert_eq!(
            deduce("rwd,race", "street", Some(2000), 350.0, 1000.0),
            (Some("road_super".into()), true),
            "a race tag lets a car into a race class, it keeps no street car out of the deduction"
        );
        assert_eq!(
            deduce("hot hatch,rwd", "street", Some(2000), 500.0, 1000.0),
            (Some("road_hot_hatch".into()), false),
            "a proof is not a deduction"
        );
        let own = FileValues {
            bhp: Some(300.0),
            ..Default::default()
        };
        let h = compute(
            &default_rules(),
            ModKind::Car,
            &["rwd".to_string()],
            "Test car",
            "street",
            own,
        );
        assert_eq!(h.class_id, None, "no weight, no guess");
    }

    /// The proof that decided is kept with the class (the sheet's "Why this
    /// class?" line): a tag with the guard that played, a word of the name, a
    /// Kunos folder id, the class of the file.
    #[test]
    fn the_class_comes_with_the_proof_that_decided() {
        use pitbox_catalog::classes::WhyKind;
        let why = |id: &str, tags: &str, name: &str, class: &str, year: Option<i64>| {
            let tags: Vec<String> = tags.split(',').map(str::to_string).collect();
            let own = FileValues {
                car_id: id,
                year,
                ..Default::default()
            };
            compute(&default_rules(), ModKind::Car, &tags, name, class, own).class_why
        };
        let w = why("", "gt2,race", "Test car", "race", Some(2015)).expect("a GT2 of 2015 has a proof");
        assert_eq!((w.kind, w.value.as_str()), (WhyKind::Tag, "gt2"), "the tag decides");
        assert_eq!(w.proof.and_then(|p| p.since), Some(2011), "with the guard that played");
        let w = why("", "race", "Test GT1", "race", Some(2000)).expect("a word of the name");
        assert_eq!(
            (w.kind, w.value.as_str()),
            (WhyKind::NameWord, "gt1"),
            "the name decides"
        );
        let w = why("", "rwd", "Test car", "f1", Some(2000)).expect("the class of the file");
        assert_eq!(
            (w.kind, w.value.as_str()),
            (WhyKind::FileClass, "f1"),
            "the file decides"
        );
        let w = why("ks_ford_gt40", "", "GT40", "race", None).expect("a Kunos car");
        assert_eq!(w.kind, WhyKind::Kunos, "the folder id decides");
        assert!(
            why("", "rwd", "Test car", "street", Some(2000)).is_none(),
            "no proof, no why"
        );
    }

    /// SPEC-classes.md section 9.1: a class a shipped ruleset or `fits.json`
    /// designates is one of the catalogue's - a misspelt id would take no car.
    #[test]
    fn every_class_a_ruleset_or_the_fits_designates_exists() {
        let known = |id: &str| super::catalog().classes.iter().any(|c| c.id == id);
        for r in pitbox_championship::ruleset::builtins() {
            for k in &r.car_classes {
                for id in &k.classes {
                    assert!(known(id), "ruleset {} class {} designates unknown {id}", r.id, k.id);
                }
            }
        }
        for (d, fit) in &pitbox_championship::fits::fits().disciplines {
            for id in &fit.classes {
                assert!(known(id), "fits.json: {d} designates unknown {id}");
            }
        }
    }

    /// SPEC-classes.md section 1: the Hypercar class of the endurance
    /// championship no longer takes the 2003 closed barquette (`lmgtp`), and
    /// GTE Pro no longer takes every GT3 filed under `#GTE-GT3`.
    #[test]
    fn the_endurance_classes_take_their_own_cars_only() {
        use pitbox_championship::classes::{deduce_car_class, CarFacts};
        let in_class = |ruleset: &str, class_id: &str, year: i64| {
            let r = pitbox_championship::ruleset::builtin_by_id(ruleset).expect(ruleset);
            let car = CarFacts {
                class_id: Some(class_id),
                year: Some(year),
                family: None,
                tags: &[],
            };
            deduce_car_class(&r.car_classes, &car).map(str::to_string)
        };
        let world = "builtin-proto-world";
        assert_eq!(in_class(world, "hypercar", 2024).as_deref(), Some("hypercar"));
        assert_eq!(in_class(world, "lmgtp", 2003), None, "a 2003 LMGTP is no Hypercar");
        assert_eq!(in_class(world, "gt3", 2024).as_deref(), Some("gt3"));
        let gte = "builtin-proto-world_2014_2016";
        assert_eq!(in_class(gte, "gte", 2015).as_deref(), Some("gte_pro"));
        assert_eq!(in_class(gte, "gt3", 2015), None, "a GT3 is no GTE Pro");
        let imsa = "builtin-proto-north_american";
        assert_eq!(in_class(imsa, "lmgtp", 2003), None, "a 2003 LMGTP is no GTP");
        assert_eq!(in_class(imsa, "hypercar", 2024).as_deref(), Some("gtp"));
    }

    /// SPEC-classes.md section 1: a GT2 of 2011 races in GTE, the class the
    /// ACO renamed GT2 to that year - not in GT2, and not in the `#GTE-GT3`
    /// mix its author filed it under.
    #[test]
    fn a_gt2_of_2011_races_in_gte() {
        // ferrari_458_gt2
        let c = class_of(
            "#GTE-GT3,rwd,race,sequential,gt,gt2,italy",
            "Ferrari 458 GT2",
            "race",
            Some(2011),
            "470bhp",
        );
        assert_eq!(c.as_deref(), Some("gte"), "458 GT2");
        // ks_corvette_c7r
        let c = class_of(
            "#GTE-GT3,rwd,sequential,race,gt,gt2,usa",
            "Chevrolet Corvette C7R",
            "race",
            Some(2014),
            "495+bhp",
        );
        assert_eq!(c.as_deref(), Some("gte"), "Corvette C7R");
        // ks_porsche_911_rsr_2017
        let c = class_of(
            "#GTE-GT3,rwd,race,sequential,gt,gt2,germany",
            "Porsche 911 RSR 2017",
            "race",
            Some(2017),
            "510hp",
        );
        assert_eq!(c.as_deref(), Some("gte"), "911 RSR");
    }

    /// SPEC-classes.md section 1: the Huracán Super Trofeo races in its
    /// one-make cup, not with the GT3 its `#GTE-GT3` tag puts it beside.
    #[test]
    fn the_huracan_super_trofeo_races_in_a_one_make_cup() {
        // ks_lamborghini_huracan_st
        let c = class_of(
            "#GTE-GT3,sequential,rwd,race,gt,italy",
            "Lamborghini Huracan ST",
            "race",
            Some(2015),
            "620bhp",
        );
        assert_eq!(c.as_deref(), Some("one_make_cup"));
        // ks_porsche_911_gt3_cup_2017
        let c = class_of(
            "#Porsche Cup,rwd,race,sequential,germany",
            "Porsche 911 GT3 Cup 2017",
            "race",
            Some(2017),
            "485hp",
        );
        assert_eq!(
            c.as_deref(),
            Some("one_make_cup"),
            "a Porsche Cup is a one-make cup too"
        );
    }

    /// SPEC-classes.md section 1: a road car whose name says GT3 is no GT3 -
    /// a name word only proves a class of its own type.
    #[test]
    fn a_road_911_gt3_rs_is_no_gt3() {
        // ks_porsche_911_gt3_rs
        let c = class_of(
            "#Supercars,rwd,semiautomatic,street,trackday,supercar,germany",
            "Porsche 911 GT3 RS",
            "street",
            Some(2015),
            "500hp",
        );
        assert_eq!(c.as_deref(), Some("road_super"));
        // ferrari_458_s3: `#458challenge` is a race proof, the road car keeps its class.
        let c = class_of(
            "#458challenge,rwd,semiautomatic,street,supercar,italy",
            "Ferrari 458 Italia Stage 3",
            "street",
            Some(2009),
            "570bhp",
        );
        assert_eq!(c.as_deref(), Some("road_super"), "a road 458 is no cup car");
    }

    /// SPEC-classes.md section 1: the GT1 cars are found by their name, when
    /// their author filed them under `#Vintage GT` with the Group 5 and Can-Am
    /// cars.
    #[test]
    fn the_gt1_cars_are_found_by_their_name() {
        // ks_maserati_mc12_gt1
        let c = class_of(
            "#Vintage GT,rwd,race,sequential,gt,vintage,italy",
            "Maserati MC12 GT1",
            "race",
            Some(2004),
            "580bhp",
        );
        assert_eq!(c.as_deref(), Some("gt1"), "MC12 GT1");
        // ks_porsche_911_gt1
        let c = class_of(
            "#Vintage GT,rwd,race,sequential,gt,vintage,germany",
            "Porsche 911 GT1-98",
            "race",
            Some(1997),
            "600hp",
        );
        assert_eq!(c.as_deref(), Some("gt1"), "911 GT1-98");
        // ks_mclaren_f1_gtr: no "GT1" in its name, a rule of its own.
        let c = class_of(
            "#Vintage GT,rwd,race,manual,gt,vintage,great britain",
            "McLaren F1 GTR",
            "race",
            Some(1997),
            "595bhp",
        );
        assert_eq!(c.as_deref(), Some("gt1"), "F1 GTR");
        // rss_gt_lanzo_v12: a fictional GT1 with no year.
        let c = class_of(
            "rwd,sequential,race,GT,Italy,#Vintage GT,RSS,vintage",
            "GT Lanzo V12",
            "race",
            None,
            "603 bhp",
        );
        assert_eq!(c.as_deref(), Some("gt1"), "GT Lanzo V12");
    }

    /// SPEC-regles.md 11.1: the RSS GT cars are GT1 by a word of their name,
    /// no rule adding a tag any more.
    #[test]
    fn the_rss_gt_cars_are_gt1_by_their_name() {
        // rss_gt_ferruccio_55, rss_gt_shadow_v8, rss_gt_tornado_v12, rss_gt_vortex_v10
        for name in ["GT Ferruccio 55 V12", "GT Shadow V8", "GT Tornado V12", "GT Vortex V10"] {
            let c = class_of("#Vintage GT,rwd,race,sequential,gt,vintage,RSS", name, "race", None, "");
            assert_eq!(c.as_deref(), Some("gt1"), "{name}");
        }
        // No installed mod bears this name: the Auriel 90 of VRC, a GTO.
        let c = class_of("rwd,race,vintage", "VRC Auriel 90", "race", Some(1990), "");
        assert_eq!(c.as_deref(), Some("gto_north_america"), "Auriel 90");
    }

    /// SPEC-regles.md 11.1: the `class` field of a file, when it holds
    /// neither `race` nor `street`, proves a class like a tag does - no
    /// series name added as a tag. No car of the reference library has such a
    /// field: the cases are made up.
    #[test]
    fn the_class_field_of_a_file_proves_a_class() {
        for (value, class) in [
            ("f1", "grand_prix"),
            ("f2", "formula_tier2"),
            ("Formula 3", "formula_tier3"),
            ("tcr", "touring_modern"),
            ("wtcr", "touring_modern"),
            ("gt500", "gt_japan_500"),
            ("lmp3", "lmp3"),
        ] {
            let c = class_of("rwd", "Test car", value, Some(2020), "");
            assert_eq!(c.as_deref(), Some(class), "class field {value}");
        }
    }

    /// SPEC-regles.md 11.1: a file whose class is `gt2` is no Japanese GT -
    /// the rule that said so was a defect - and still a race car.
    #[test]
    fn a_gt2_class_field_is_no_japanese_gt() {
        let c = class_of("rwd", "Test car", "gt2", Some(2005), "");
        assert_eq!(c.as_deref(), Some("gt2"), "a GT2 of 2005");
        let h = compute(
            &default_rules(),
            ModKind::Car,
            &["rwd".to_string()],
            "Test car",
            "gt2",
            FileValues::default(),
        );
        assert_eq!(h.car_class.as_deref(), Some("race"), "still a race car");
        assert!(
            !h.tags_from_rule.iter().any(|t| t.contains("500")),
            "no #gt500 tag: {:?}",
            h.tags_from_rule
        );
    }

    /// SPEC-classes.md section 1: the tags the rules produced and no table
    /// knew (`openwheeler`) - an F1 of 1968 reaches its class through them.
    #[test]
    fn a_tag_the_rules_produce_leads_to_a_class() {
        // gpl68_honda_ra301
        let c = class_of(
            "rwd,race,manual,F1,singleseater,vintage,Japan,gpl68",
            "GPC68 Honda RA301",
            "race",
            Some(1968),
            "420 bhp",
        );
        assert_eq!(c.as_deref(), Some("grand_prix"));
        // vrc_pt_project8: a tag that is a class id is a proof of it.
        let c = class_of(
            "rwd,race,lmgtp",
            "VRC Prototype - Bradley Project 8",
            "race",
            Some(2003),
            "615bhp",
        );
        assert_eq!(c.as_deref(), Some("lmgtp"));
    }

    /// SPEC-classes.md section 5: a prototype of 2025 its author tagged both
    /// `lmp1` and `lmdh` is a Hypercar - LMP1 ended in 2020.
    #[test]
    fn an_lmp1_tag_proves_nothing_after_2020() {
        // rss_mph_bayer_hybrid_v8
        let c = class_of(
            "rwd,race,sequential,lmp1,lmdh,germany,RSS,prototype,hybrid",
            "MP-H Bayer Hybrid V8",
            "race",
            Some(2025),
            "695bhp",
        );
        assert_eq!(c.as_deref(), Some("hypercar"));
    }

    /// SPEC-classes.md section 6: `#gt2`, the old category of every GTE, forced
    /// on a GTE car means GTE; on a car the catalogue does not class, the first
    /// class listing it. This is what converts a category forced before the
    /// classes (`overlay::schema`).
    #[test]
    fn a_category_forced_before_the_classes_means_the_computed_class_that_accepts_it() {
        let of = |forced: &str, computed: Option<&str>| super::catalog().of_decision(forced, computed);
        assert_eq!(of("#gt2", Some("gte")), "gte");
        assert_eq!(of("#gt2", None), "gt2");
        assert_eq!(
            of("#formula 1", Some("gte")),
            "grand_prix",
            "a class that does not accept the tag gives way"
        );
    }

    /// The class the user filed a car under wins over the computed one.
    #[test]
    fn the_class_filed_wins_over_the_computed_one() {
        assert_eq!(super::shown(Some("gt3"), Some("gte")).as_deref(), Some("gt3"));
        assert_eq!(super::shown(None, Some("gte")).as_deref(), Some("gte"));
        assert_eq!(super::shown(None, None), None);
    }

    /// SPEC-classes.md section 5.4: a race car its author only tagged
    /// `touring`, of the Super Touring years, is a Super Touring - the cars
    /// the Super Touring ruleset proposes.
    #[test]
    fn a_touring_race_car_of_the_nineties_is_a_super_touring() {
        // vrc_erc_1998_auriel
        let c = class_of("race,fwd,touring", "VRC ERC - Auriel 4", "race", Some(1998), "316 bhp");
        assert_eq!(c.as_deref(), Some("super_touring"));
    }

    /// SPEC-classes.md section 5.4: `90s touring` proves nothing before 1993,
    /// and "Gr.A" in the name of a race car - a whole word - is Group A.
    #[test]
    fn a_group_a_car_of_1992_is_no_super_touring() {
        // bmw_m3_e30_dtm
        let c = class_of(
            "#90s touring,rwd,manual,race,touring,germany,vintage",
            "BMW M3 E30 Gr.A 92",
            "race",
            Some(1992),
            "350+bhp",
        );
        assert_eq!(c.as_deref(), Some("touring_group_a"));
    }

    /// SPEC-classes.md section 5.4: a touring race car of 1982 to 1992 races
    /// in Group A, even when nothing in its name says so.
    #[test]
    fn a_touring_race_car_of_1990_is_a_group_a() {
        // ks_mercedes_190_evo2
        let c = class_of(
            "#90s touring,rwd,manual,race,touring,germany,vintage",
            "Mercedes-Benz 190E EVO II",
            "race",
            Some(1990),
            "370+bhp",
        );
        assert_eq!(c.as_deref(), Some("touring_group_a"), "190E EVO II");
    }

    /// SPEC-classes.md section 5.4: the 155 V6 TI of 1993 is a Class 1 car,
    /// though its tags only say `90s touring` - its id tells, before any tag.
    #[test]
    fn the_kunos_alfa_155_is_a_class_1_touring_car() {
        let c = kunos_class_of(
            "ks_alfa_romeo_155_v6",
            "#90s touring,awd,race,manual,touring,vintage,italy",
            "Alfa Romeo 155 TI V6",
            "race",
            Some(1993),
            "420bhp",
        );
        assert_eq!(c.as_deref(), Some("touring_class1"));
    }

    /// SPEC-classes.md section 5.4: a BTCC car of 1991 stays a Super Touring
    /// though its `touring` tag would make it a Group A - no installed car has
    /// this shape, hence a made-up one.
    #[test]
    fn a_btcc_touring_car_of_1991_is_a_super_touring() {
        let c = class_of("btcc,touring,race", "Saloon 1991", "race", Some(1991), "270bhp");
        assert_eq!(c.as_deref(), Some("super_touring"), "got {c:?}");
    }

    /// SPEC-classes.md section 6: a `race` tag passes the type guard on a car
    /// its file calls street - Kunos ships its Evora GT4 cars as street.
    #[test]
    fn a_street_file_tagged_race_passes_the_race_guard() {
        // lotus_evora_gtc, lotus_evora_gx
        for (name, bhp) in [("Lotus Evora GTC", "450bhp"), ("Lotus Evora GX", "440bhp")] {
            let c = class_of(
                "#GT4,rwd,semiautomatic,compressor,race,great britain",
                name,
                "street",
                Some(2011),
                bhp,
            );
            assert_eq!(c.as_deref(), Some("gt4"), "{name}");
        }
        // ktm_xbow_r: its tags say street as well, so its file has the last word
        let c = class_of(
            "#Supercars,rwd,manual,turbo,lightweight,street,race,trackday,gt4,austria",
            "KTM X-Bow R",
            "street",
            Some(2013),
            "300bhp",
        );
        assert_ne!(c.as_deref(), Some("gt4"), "X-Bow R: got {c:?}");
    }

    /// SPEC-classes.md section 6, step 4: a road car whose power per tonne is
    /// above what its time allowed is a tuned car, to confirm - not a supercar.
    /// amy_honda_ek9_turbo: a Civic Type R with a turbo, 345 hp/t in 1998.
    #[test]
    fn a_turbo_civic_of_1998_is_tuned() {
        let (id, deduced) = deduction_of(
            "japan,fwd,manual,street",
            "Honda Civic Type R (EK9) Turbo ver. 2",
            1998,
            380.0,
            1100.0,
        );
        assert_eq!((id.as_deref(), deduced), (Some("road_tuned"), true));
    }

    /// amy_honda_dc2_turbo: 348 hp/t in 1998.
    #[test]
    fn a_turbo_integra_of_1998_is_tuned() {
        let (id, deduced) = deduction_of(
            "japan,fwd,manual,street",
            "Honda Integra Type R (DC2) Turbo",
            1998,
            390.0,
            1120.0,
        );
        assert_eq!((id.as_deref(), deduced), (Some("road_tuned"), true));
    }

    /// ltkaeri_honda_s2000_gt1_amuse: its GT1 tag proves nothing on a street
    /// car (the type guard), 454 hp/t in 2004.
    #[test]
    fn an_amuse_s2000_is_tuned_whatever_its_gt1_tag() {
        let (id, deduced) = deduction_of(
            "japan,manual,rwd,turbo,amuse,GT1,s2k",
            "Honda S2000 Turbo GT1 Amuse (AP1)",
            2004,
            509.0,
            1120.0,
        );
        assert_eq!((id.as_deref(), deduced), (Some("road_tuned"), true));
    }

    /// art_mazda_fd3s_rx7_black_eagle: 409 hp/t in 1991.
    #[test]
    fn a_black_eagle_rx7_of_1991_is_tuned() {
        let (id, deduced) = deduction_of(
            "rwd,manual,street,japan,rotary,turbo,fd3s,rx7,mazda",
            "Mazda RX-7 FD3S BLACK EAGLE",
            1991,
            511.0,
            1250.0,
        );
        assert_eq!((id.as_deref(), deduced), (Some("road_tuned"), true));
    }

    /// art_porsche_911_gt3_996: a 996 GT3 with 585 hp, 433 hp/t in 2001; its
    /// `gt3` tag is no proof on a street car.
    #[test]
    fn a_tonkatsu_996_gt3_is_tuned() {
        let (id, deduced) = deduction_of(
            "porsche,911,rwd,rear engine,germany,AFTERSHOCK,996,sequential,shutoko,gt3",
            "Porsche 911 (996) GT3 \"Tonkatsu\"",
            2001,
            585.0,
            1350.0,
        );
        assert_eq!((id.as_deref(), deduced), (Some("road_tuned"), true));
    }

    /// some1_corvette_c4_zr1_1990_s1: 380 hp/t in 1990, the first ceiling.
    #[test]
    fn a_canyon_spec_zr1_of_1990_is_tuned() {
        let (id, deduced) = deduction_of(
            "rwd,manual,usa,vintage,race,trackday,Canyon Spec",
            "Chevrolet Corvette C4 ZR-1 Canyon Spec",
            1990,
            544.0,
            1430.0,
        );
        assert_eq!((id.as_deref(), deduced), (Some("road_tuned"), true));
    }

    /// mnba_dodge_challenger_hellcat: 358 hp/t in 2020 is what a factory car
    /// reaches by then - a supercar, not a tuned one; and no ceiling before 1990
    /// (nothing measured there), none on a car of unknown year.
    #[test]
    fn a_factory_hellcat_stays_a_supercar() {
        let (id, deduced) = deduction_of(
            "rwd,Auto,race,USA,street",
            "Dodge Challenger SRT Hellcat",
            2020,
            717.0,
            2003.0,
        );
        assert_eq!((id.as_deref(), deduced), (Some("road_super"), true), "Hellcat");
        let (id, _) = deduction_of("rwd,street", "Dodge Challenger SRT Demon", 2020, 797.0, 2012.0);
        assert_eq!(id.as_deref(), Some("road_super"), "Demon");
        let (id, _) = deduction_of("rwd,street", "Old fast car", 1985, 500.0, 1100.0);
        assert_eq!(id.as_deref(), Some("road_super"), "no ceiling before 1990");
    }

    /// SPEC-classes.md section 6: a `race` tag lets a car into a race class, and
    /// never keeps a street car out of a road class or out of the deduction.
    #[test]
    fn a_race_tag_never_keeps_a_street_car_out_of_a_road_class() {
        let read = deduction_of;
        // some1_corvette_c4_zr1_1990: a street file tagged race, nothing proves a class
        let (id, deduced) = read(
            "rwd,manual,usa,vintage,race,trackday,TNFS,TNFS Class B",
            "Chevrolet Corvette C4 ZR-1",
            1990,
            375.0,
            1521.0,
        );
        assert_eq!(
            (id.as_deref(), deduced),
            (Some("road_sports"), true),
            "ZR-1: to confirm"
        );
        // ddm_subaru_22b
        let (id, deduced) = read(
            "rwd,sequential,race,Germany",
            "Subaru Impreza 22B STi-Version",
            1998,
            289.0,
            1270.0,
        );
        assert_eq!((id.as_deref(), deduced), (Some("road_sports"), true), "22B: to confirm");
        // A road tag still proves its class beside the race tag.
        let (id, deduced) = read("supercars,rwd,race", "Test car", 2010, 600.0, 1400.0);
        assert_eq!(
            (id.as_deref(), deduced),
            (Some("road_super"), false),
            "a proof, not a guess"
        );
    }

    /// SPEC-classes.md section 5.2: the type guard holds for the `gt1` to
    /// `gt4` tags as for the words of the name - a road car tagged GT1 is no
    /// GT1.
    #[test]
    fn a_road_car_tagged_gt1_is_no_gt1() {
        // ltkaeri_honda_s2000_gt1_amuse
        let c = class_of(
            "japan,manual,rwd,turbo,amuse,GT1,s2k",
            "Honda S2000 Turbo GT1 Amuse (AP1)",
            "street",
            Some(2004),
            "509 bhp",
        );
        assert_ne!(c.as_deref(), Some("gt1"), "got {c:?}");
    }

    /// SPEC-classes.md section 5: the cars the survey of the reference library
    /// left without a class - two Kunos cars by their id, three mods by a word
    /// of their name (their tags are the author's, none leads anywhere).
    #[test]
    fn the_cars_of_the_v12_survey_are_classed() {
        // tatuusfa1: Kunos' Formula Abarth, a tier-4 formula
        let c = kunos_class_of(
            "tatuusfa1",
            "#Fabarth,rwd,sequential,race,singleseater,turbo,italy",
            "Tatuus FA01",
            "race",
            Some(2016),
            "198bhp",
        );
        assert_eq!(c.as_deref(), Some("formula_tier4"), "Tatuus FA01");
        // ks_abarth500_assetto_corse: a one-make cup
        let c = kunos_class_of(
            "ks_abarth500_assetto_corse",
            "#500AbarthAC,fwd,manual,turbo,race,italy",
            "Abarth 500 Assetto Corse",
            "race",
            Some(2007),
            "195bhp",
        );
        assert_eq!(c.as_deref(), Some("one_make_cup"), "Abarth 500 AC");
        // rss_formula_americas_2020
        let c = class_of(
            "rwd,sequential,race,singleseater,turbo,RSS",
            "Formula Americas 2020",
            "race",
            Some(2020),
            "660hp",
        );
        assert_eq!(c.as_deref(), Some("american_openwheel"), "Formula Americas");
        // vrc_formula_alpha_2023
        let c = class_of(
            "rwd,race,sequential,singleseater,VRC,open wheeler",
            "VRC Formula Alpha 2023",
            "race",
            Some(2023),
            "1012hp",
        );
        assert_eq!(c.as_deref(), Some("grand_prix"), "Formula Alpha");
        // The RSS junior formulas, all tagged `gp` by their author.
        for (name, year, class) in [
            ("Formula RSS 2 V6 2020", 2020, Some("formula_tier2")),
            ("Formula RSS 3 2026 V6", 2026, Some("formula_tier3")),
            ("Formula RSS 4 2024", 2024, Some("formula_tier4")),
            ("Formula RSS 2000 V10", 2000, Some("grand_prix")),
            ("Formula RSS 2013 V8", 2013, Some("grand_prix")),
            ("Formula RSS 1990 V12", 1990, Some("grand_prix")),
            ("Formula RSS Supreme 25", 2025, None),
        ] {
            let c = class_of(
                "Formula,rwd,race,sequential,gp,singleseater,RSS",
                name,
                "race",
                Some(year),
                "550bhp",
            );
            assert_eq!(c.as_deref(), class, "{name}");
        }
        // legends_cars_2026: no year, a short-oval car
        let c = class_of(
            "rwd,manual sequential,race,single seater,USA,singleseater",
            "Legends Car 2026",
            "race",
            None,
            "150hp",
        );
        assert_eq!(c.as_deref(), Some("stock_car_short_oval"), "Legends Car");
    }

    /// SPEC-classes.md section 6, step 1: a tag an old filter remembers leads to
    /// the first class listing it, and a class id leads to itself.
    #[test]
    fn a_remembered_tag_leads_to_its_class() {
        let a = super::aliases();
        assert_eq!(a.get("formula 1").map(String::as_str), Some("grand_prix"));
        assert_eq!(a.get("gt2").map(String::as_str), Some("gt2"), "the first listing it");
        assert_eq!(a.get("gte-gt3").map(String::as_str), Some("gt3"));
        assert_eq!(a.get("road_super").map(String::as_str), Some("road_super"));
        assert_eq!(a.get("sportscars").map(String::as_str), Some("road_sports"));
        assert_eq!(a.get("hot rods"), None, "a tag no class lists");
    }

    /// SPEC-regles.md 11.1: retiring the car rules the catalogue
    /// reads itself changed no car - not its class, not its type, not its
    /// families. Every synonym a retired merge took in (spelt both ways) and
    /// every name a retired name rule read, alone and beside ordinary tags, on
    /// every kind of car and every era, goes through today's rules and through
    /// today's rules with the retired ones put back
    /// (`rules/manifests/retired-car-rules.json`).
    #[test]
    fn retiring_the_car_rules_changes_no_class_and_no_family() {
        let retired = retired_rules();
        let now = default_rules();
        let mut before = now.clone();
        before.car.tag_merge.extend(retired.tag_merge.iter().cloned());
        before.car.name_to_tag.extend(retired.name_to_tag.iter().cloned());
        for old in &retired.class_fix_before {
            let slot = before
                .car
                .class_fix
                .iter_mut()
                .find(|r| r.id == old.id)
                .expect("the rule still stands");
            *slot = old.clone();
        }

        let read = |rules: &crate::rules::Rules,
                    tags: &[String],
                    name: &str,
                    class: &str,
                    year: Option<i64>,
                    bhp: Option<f64>| {
            let own = FileValues {
                year,
                bhp,
                layouts: &[],
                ..Default::default()
            };
            let h = compute(rules, ModKind::Car, tags, name, class, own);
            let families = super::families(rules, family_tags(tags, &h, &[]), h.class_id.as_deref());
            (h.class_id.clone(), h.car_class.clone(), families)
        };
        // Every case: tags, name, the file's class.
        let mut cases: Vec<(Vec<String>, String, String)> = Vec::new();
        let tag_companions: [&[&str]; 5] = [&[], &["race"], &["street"], &["vintage"], &["race", "gt"]];
        // What the cars the name rules read really carry: nothing, a type, the
        // tags of the RSS GT cars and of the Huracan ST.
        let name_companions: [&[&str]; 6] = [
            &[],
            &["race"],
            &["street"],
            &["#Vintage GT", "race", "gt", "vintage"],
            &["#GTE-GT3", "race", "gt"],
            &["race", "gt"],
        ];
        let mut synonyms: BTreeSet<String> = BTreeSet::new();
        for r in &retired.tag_merge {
            for f in &r.from {
                synonyms.insert(f.clone());
                synonyms.insert(format!("#{}", f.trim_start_matches('#')));
                synonyms.insert(f.trim_start_matches('#').to_string());
            }
        }
        for s in &synonyms {
            for with in tag_companions {
                for class in ["", "race", "street"] {
                    let tags = std::iter::once(s.as_str())
                        .chain(with.iter().copied())
                        .map(String::from)
                        .collect();
                    cases.push((tags, "Test car".into(), class.into()));
                }
            }
        }
        // The class values of a file the class rules used to read (not `gt2`:
        // it used to give `#gt500`, the defect fixed by the same lot).
        for v in retired
            .class_fix_before
            .iter()
            .flat_map(|r| r.from.iter())
            .filter(|v| *v != "gt2")
        {
            for with in tag_companions {
                let tags = with.iter().map(|t| t.to_string()).collect();
                cases.push((tags, "Test car".into(), v.clone()));
            }
        }
        let mut names: BTreeSet<String> = BTreeSet::new();
        for r in &retired.name_to_tag {
            let w = &r.name_contains;
            names.extend([w.clone(), format!("Test {w} 2")]);
        }
        for n in &names {
            for with in name_companions {
                for class in ["", "race", "street"] {
                    // The one accepted difference: the GT1 names prove the class
                    // of a race car only, as the `gt1` tag always did - a car
                    // that does not say it is a race car no longer gets the `gt`
                    // family from its name (a road car named "GT Lanzo" is no GT).
                    let says_race = class == "race" || with.contains(&"race");
                    if !says_race && (n.contains("gt ") || n.contains("f1 gtr")) {
                        continue;
                    }
                    cases.push((with.iter().map(|t| t.to_string()).collect(), n.clone(), class.into()));
                }
            }
        }
        let years = [None, Some(1970), Some(1995), Some(2015)];
        let mut changed: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
        let mut checked = 0;
        for (tags, name, class) in &cases {
            for year in years {
                for bhp in [None, Some(700.0)] {
                    checked += 1;
                    let (a, b) = (
                        read(&now, tags, name, class, year, bhp),
                        read(&before, tags, name, class, year, bhp),
                    );
                    if a != b {
                        changed.entry(format!("{tags:?} {name:?}")).or_insert_with(|| {
                            format!("{tags:?} {name:?} file class {class:?} year {year:?} bhp {bhp:?}: now {a:?}, before {b:?}")
                        });
                    }
                }
            }
        }
        assert!(
            changed.is_empty(),
            "retiring the rules changed {} cases:\n{}",
            changed.len(),
            changed.values().cloned().collect::<Vec<_>>().join("\n")
        );
        assert!(checked > 10_000, "the whole grid ran: {checked}");
    }

    /// The car rules retired when the classes took over their proofs.
    #[derive(serde::Deserialize)]
    struct RetiredRules {
        tag_merge: Vec<pitbox_catalog::rules::TagMerge>,
        name_to_tag: Vec<pitbox_catalog::rules::NameToTag>,
        class_fix_before: Vec<pitbox_catalog::rules::ClassFix>,
    }

    fn retired_rules() -> RetiredRules {
        serde_json::from_str(include_str!("../rules/manifests/retired-car-rules.json")).expect("manifest parses")
    }

    /// SPEC-classes.md section 6: a car nothing proves has no class - the
    /// deduction to confirm is not made (yet).
    #[test]
    fn a_car_nothing_proves_has_no_class() {
        // ks_audi_tt_vln
        let c = class_of(
            "sequential,fwd,gt,race,germany",
            "Audi TT RS (VLN)",
            "race",
            Some(2015),
            "390bhp",
        );
        assert_eq!(c, None);
        // ddm_toyota_mrs_c_one, ddm_toyota_mrs_haru: "class a" is their author's own scale
        for (name, year) in [("C-One Motorsport MR-S", 1999), ("Toyota MR-S Haru•Spec", 2003)] {
            let c = class_of(
                "ddm,toyota,mrs,zzw30,rwd,MR,N/A,touge,jdm,class a",
                name,
                "race",
                Some(year),
                "",
            );
            assert_eq!(c, None, "{name}");
        }
    }

    /// SPEC-classes.md section 5.5: a race Caterham and the Spec Racer Ford
    /// race in a one-make cup; a road Caterham does not.
    #[test]
    fn the_caterhams_and_the_spec_racer_ford_race_in_a_one_make_cup() {
        for (tags, name, class, expected) in [
            // bo_caterham_roadster500: the name alone
            (
                "rwd,street,lightweight,trackday,great britain",
                "Caterham Roadster500",
                "race",
                Some("one_make_cup"),
            ),
            // bo_caterham_420r
            (
                "rwd,lightweight,trackday,great britain,sequential,caterham motorsport,race",
                "Caterham 420R 2020",
                "race",
                Some("one_make_cup"),
            ),
            // dj_spec_racer_ford_gen2
            (
                "rwd,manual,race,singleseater,spec,usa,#SpecRacerFord,#SRF",
                "Spec Racer Ford SRF",
                "race",
                Some("one_make_cup"),
            ),
            // bo_caterham_165_lhd
            (
                "rwd,trackday,street,turbo,lightweight,manual,great britain,3 cylinders",
                "Caterham 165 LHD",
                "street",
                None,
            ),
        ] {
            let c = class_of(tags, name, class, Some(2018), "");
            assert_eq!(c.as_deref(), expected, "{name}");
        }
    }

    /// SPEC-classes.md sections 5.5 and 5.6: the Kunos track-day and rally
    /// cars are known by their id.
    #[test]
    fn the_kunos_track_day_and_rally_cars_are_known_by_their_id() {
        for (id, tags, name, year, class) in [
            (
                "ks_lotus_3_eleven",
                "#Supercars,rwd,sequential,lightweight,race,great britain",
                "Lotus 3-Eleven",
                2016,
                "track_day",
            ),
            (
                "ks_audi_sport_quattro_rally",
                "#rally,awd,manual,race,turbo,germany",
                "Audi Sport quattro S1 E2",
                1985,
                "rally_group_b",
            ),
            (
                "ks_toyota_celica_st185",
                "#rally,awd,manual,race,turbo,japan",
                "Toyota Celica ST185 4WD Turbo",
                1993,
                "rally_group_a",
            ),
        ] {
            let c = kunos_class_of(id, tags, name, "race", Some(year), "");
            assert_eq!(c.as_deref(), Some(class), "{name}");
        }
    }

    /// SPEC-classes.md section 5.7: road cars tagged `drift` or `van` have a
    /// class of their own.
    #[test]
    fn drift_cars_and_vans_have_a_road_class() {
        for (tags, name, year, class) in [
            // ks_toyota_ae86_drift
            (
                "#drift,rwd,manual,street,vintage,japan",
                "Toyota AE86 Drift",
                1986,
                "drift",
            ),
            // lk_nissan_180sx_96
            ("rwd,drift,turbo,Japan", "Nissan 180SX Type-X", 1996, "drift"),
            // ms_citroen_berlingo_2003_hdi
            (
                "fwd,manual,street,diesel,France,Van",
                "Citroen Berlingo 2003 2.0 HDI",
                2003,
                "everyday",
            ),
        ] {
            let c = class_of(tags, name, "street", Some(year), "");
            assert_eq!(c.as_deref(), Some(class), "{name}");
        }
    }

    /// TAXO§7.3: Classic is read on the year, never on a class - a vintage
    /// road class adds no family.
    #[test]
    fn a_class_never_makes_a_car_classic() {
        assert_eq!(super::catalog().family_of("road_vintage_gt"), Some("classic"));
        assert_eq!(super::family_of("road_vintage_gt"), None);
        assert_eq!(super::family_of("gt3"), Some("gt"));
        assert_eq!(
            super::family_of("my own class"),
            None,
            "a class of the user's has no family"
        );
    }

    /// SPEC-classes.md section 6: a Kunos car the same for every player is
    /// known by its folder id - the historic sports-prototypes whose tags
    /// prove nothing.
    #[test]
    fn a_kunos_historic_prototype_is_known_by_its_id() {
        for (id, tags, name, year, bhp, class) in [
            (
                "ks_ford_gt40",
                "#Vintage GT,vintage,race,usa",
                "Ford GT40",
                1966,
                "430bhp",
                "sports_prototype_historic",
            ),
            (
                "ks_ferrari_330_p4",
                "rwd,manual,lightweight,vintage,race,trackday,historic",
                "Ferrari 330 P4",
                1967,
                "450bhp",
                "sports_prototype_historic",
            ),
            (
                "ks_porsche_908_lh",
                "#Vintage GT,rwd,manual,vintage,race,germany",
                "Porsche 908 LH",
                1968,
                "350bhp",
                "sports_prototype_historic",
            ),
            (
                "ks_porsche_917_k",
                "#Vintage GT,rwd,manual,vintage,race,germany",
                "Porsche 917 K",
                1970,
                "600hp",
                "sports_prototype_historic",
            ),
            (
                "ks_porsche_917_30",
                "#Vintage Can Am,manual,turbo,vintage,race,germany",
                "Porsche 917/30 Spyder",
                1973,
                "1200bhp",
                "group7_north_america",
            ),
            (
                "ks_porsche_935_78_moby_dick",
                "#Vintage GT,manual,turbo,vintage,race,germany",
                "Porsche 935/78 'Moby Dick'",
                1978,
                "845bhp",
                "touring_group5",
            ),
        ] {
            let c = kunos_class_of(id, tags, name, "race", Some(year), bhp);
            assert_eq!(c.as_deref(), Some(class), "{name}");
        }
    }

    /// SPEC-classes.md section 5.3: the sports cars of 1953 to 1961 have a
    /// class of their own.
    #[test]
    fn the_718_rs_60_is_a_sports_car_of_its_era() {
        let c = kunos_class_of(
            "ks_porsche_718_spyder_rs",
            "#Vintage Touring,rwd,manual,race,vintage,germany",
            "Porsche 718 RS 60 Spyder",
            "race",
            Some(1960),
            "150hp",
        );
        assert_eq!(c.as_deref(), Some("sports_car_historic"));
    }

    /// SPEC-classes.md section 5.3: a mod has no stable id, its name proves
    /// the DBR1 - a race car only, whose file gives no type. Names as the user
    /// described the two mods (`aston_martin_dbr1_'58`, `_us`), not installed
    /// in the library surveyed.
    #[test]
    fn the_dbr1_is_known_by_its_name() {
        for name in ["Aston Martin DBR1/3 Early", "Aston Martin DBR1/3 Late"] {
            let c = class_of("", name, "", None, "");
            assert_eq!(c.as_deref(), Some("sports_car_historic"), "{name}");
        }
    }

    /// SPEC-classes.md section 5.7: a race car never lands in a road class -
    /// it goes where its proofs lead, or nowhere.
    #[test]
    fn a_race_car_never_lands_in_a_road_class() {
        let rsr = kunos_class_of(
            "ks_porsche_911_carrera_rsr",
            "#Vintage Touring,rwd,manual,race,vintage,germany",
            "Porsche 911 Carrera RSR 3.0",
            "race",
            Some(1974),
            "330bhp",
        );
        assert_eq!(rsr.as_deref(), Some("gt_historic"), "911 Carrera RSR 3.0");
        let gta = kunos_class_of(
            "ks_alfa_romeo_gta",
            "#Vintage Touring,rwd,manual,race,italy,vintage",
            "Alfa Romeo GTA",
            "race",
            Some(1965),
            "170bhp",
        );
        assert_eq!(gta.as_deref(), Some("touring_group2"), "Alfa Romeo GTA");
        // A real Group 2 car whose tags prove nothing: known by its Kunos id.
        let escort = kunos_class_of(
            "ks_ford_escort_mk1",
            "#Vintage Touring,vintage,rwd,race,gt,great britain",
            "Ford Escort RS1600",
            "race",
            Some(1968),
            "260+bhp",
        );
        assert_eq!(escort.as_deref(), Some("touring_group2"), "Ford Escort RS1600");
        let cobra = kunos_class_of(
            "shelby_cobra_427sc",
            "#Vintage Supercars,rwd,manual,lightweight,vintage,race,usa",
            "Shelby Cobra 427 S/C",
            "race",
            Some(1965),
            "500bhp",
        );
        assert_eq!(cobra.as_deref(), Some("gt_historic"), "Shelby Cobra 427 S/C");
    }

    /// SPEC-classes.md section 5.7: the road guard keeps race cars out, not
    /// cars whose file gives no type; and the track hypercars, race cars in
    /// their files, keep the class made for them.
    #[test]
    fn a_car_of_unknown_type_and_a_track_hypercar_keep_their_road_class() {
        // ddm_mazda_fc3s_re: no "class" in its file
        let fc = class_of(
            "ddm,mazda,re amemiya,rx7,fc3s,turbo,sport,street,jdm,rotor,r class",
            "RE Amemiya Furinkazan μ FC",
            "",
            Some(1990),
            "460 bhp",
        );
        assert_eq!(fc.as_deref(), Some("road_sports"), "FC3S");
        let fxx = kunos_class_of(
            "ks_ferrari_fxx_k",
            "#Hypercars R,rwd,race,sequential,italy",
            "Ferrari FXX K",
            "race",
            Some(2015),
            "1050bhp",
        );
        assert_eq!(fxx.as_deref(), Some("road_hyper_track"), "FXX K");
    }
}
