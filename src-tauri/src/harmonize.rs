//! Orchestration de l'harmonisation (§5/§5) : applique l'ontologie sur un
//! mod et persiste le résultat dans l'overlay. Utilisé à l'import et lors d'une
//! réapplication globale après édition des règles.

use std::collections::BTreeSet;

use rusqlite::Connection;

use crate::config::AppConfig;
use crate::modscan::ModKind;
use crate::overlay::{self, ModRow};
use crate::rules::{self, Harmonized, Rules};
use crate::uijson;

fn is_empty(c: Option<&str>) -> bool {
    c.is_none_or(|s| s.trim().is_empty())
}

/// What a mod itself says, besides its tags, name and class: the values the
/// rules may complete, never overwrite. The year is the best one known (the
/// user's correction, else the file's, else the game's table); the power is
/// the file's (`techsheet::ui::power_bhp`).
#[derive(Debug, Clone, Copy, Default)]
pub struct FileValues<'a> {
    /// The car's folder id (`ks_ford_gt40`): the class catalogue proves a
    /// few Kunos cars by it (SPEC-classes.md section 6).
    pub car_id: &'a str,
    pub country: Option<&'a str>,
    pub brand: Option<&'a str>,
    pub year: Option<i64>,
    pub bhp: Option<f64>,
    /// The file's weight, which with the power gives a class "to confirm" to a
    /// road car nothing proves (`techsheet::ui::weight_kg`).
    pub weight_kg: Option<f64>,
    /// A track: what each layout says (SPEC-classes.md section 10).
    pub layouts: &'a [crate::track_level::LayoutFacts],
}

/// Computes the harmonisation from the mod's raw values.
///
/// A car's brand is decided here, whole: a `brand_fix` rule's if one matched,
/// else the file's - then the user's merges and the case/accent folding
/// (`brands::canonical`, TAXO§7). So `Harmonized::brand` is the brand the car
/// is filed under, not only a rule's correction.
pub fn compute(
    rules: &Rules,
    kind: ModKind,
    raw_tags: &[String],
    name: &str,
    class: &str,
    own: FileValues,
) -> Harmonized {
    let FileValues {
        car_id,
        country: native_country,
        brand: native_brand,
        year,
        bhp,
        weight_kg,
        layouts,
    } = own;
    match kind {
        ModKind::Car => {
            let mut h = rules::apply_car(rules, raw_tags, name, class, is_empty(native_country), year);
            let class_proof = crate::car_classes::classify_why(
                rules,
                &crate::car_classes::Car {
                    id: car_id,
                    raw_tags,
                    rule_tags: &h.tags_from_rule,
                    name,
                    file_class: class,
                    car_type: h.car_class.as_deref(),
                    year,
                    bhp,
                    weight_kg,
                },
            );
            (h.class_id, h.class_why) = match class_proof {
                Some((id, why)) => (Some(id), Some(why)),
                None => (None, None),
            };
            h.class_deduced = h
                .class_why
                .as_ref()
                .is_some_and(|w| w.kind == pitbox_catalog::classes::WhyKind::Deduced);
            h.brand = h
                .brand
                .take()
                .or_else(|| native_brand.map(str::to_string))
                .and_then(|b| crate::brands::canonical(&b, &rules.brand_aliases));
            // Filed under a pack, a series, a modder: the name says the brand
            // (AER's "Ferrari 488 GTE"). Nothing found, the car has no brand -
            // "unknown brand" - and never the name of a studio or a pack: a
            // fictional car (a Formula Hybrid of RSS) has none, and the pack
            // is still where the user finds it (its own filter and sheet).
            if h.brand
                .as_deref()
                .is_some_and(|b| crate::brands::is_not_brand(b, &rules.not_brands))
            {
                h.brand = crate::brands::from_name(name, &rules.brand_aliases, &rules.not_brands);
            }
            h
        }
        ModKind::Track => {
            let mut h = rules::apply_track(rules, raw_tags, layouts);
            h.track_level = crate::track_level::layout_level(layouts).map(|l| l.id().to_string());
            h
        }
    }
}

/// Persiste l'harmonisation.
///
/// **Le seul endroit où le pays final est décidé**, et c'est ce qui rend la
/// normalisation fiable : les deux sources se rejoignent ici — le champ natif
/// du `ui_*.json` s'il est renseigné, sinon celui qu'une règle a déduit d'un
/// tag (`extraction_country`). Normaliser plus haut, à la lecture du `ui_json`,
/// aurait laissé passer le second sans y toucher.
pub fn store(
    conn: &Connection,
    id: &str,
    h: &Harmonized,
    native_country: Option<&str>,
    rules: &Rules,
) -> rusqlite::Result<()> {
    let country = final_country(rules, h, native_country);
    let is_car = is_car(conn, id)?;
    // The user's decision on the category is laid on what the rules computed,
    // here like the country: no recomputation - an import, a version change,
    // new rules - can undo it (REGLES§3 level 4). The computed result is kept
    // beside it.
    if is_car {
        overlay::convert_forced_category(conn, id, h.class_id.as_deref())?;
    }
    let decision = overlay::get_category_decision(conn, id)?;
    let (category, categories) = crate::categories::shown(
        is_car,
        h.category.as_deref(),
        &h.categories,
        decision.as_ref(),
        &rules.track.category_allowlist,
    );
    overlay::update_harmonization(
        conn,
        id,
        h.brand.as_deref(),
        h.car_class.as_deref(),
        category.as_deref(),
        &categories,
        country.as_deref(),
        &h.tags_from_rule,
    )?;
    if is_car && h.brand.is_none() {
        overlay::drop_stored_non_brand(conn, id, &rules.not_brands)?;
    }
    overlay::set_category_auto(conn, id, h.category.as_deref(), &h.categories)?;
    overlay::set_track_level(conn, id, h.track_level.as_deref())?;
    let class = crate::car_classes::shown(
        decision.as_ref().and_then(|d| d.class_forced.as_deref()),
        h.class_id.as_deref(),
    );
    overlay::set_class(conn, id, class.as_deref(), h.class_id.as_deref())?;
    overlay::set_class_deduced(conn, id, h.class_deduced)?;
    // A car's spec fields and country are one source among others on its tech
    // sheet (FICHE§6.2), which then rewrites the spec columns from all of them.
    if is_car {
        crate::techsheet::store_harmonized(conn, id, h, native_country, rules)?;
    }
    Ok(())
}

fn is_car(conn: &Connection, id: &str) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM mods WHERE id_interne = ?1 AND kind = 'Car')",
        [id],
        |r| r.get(0),
    )
}

/// Le pays retenu : le natif s'il est renseigné, sinon celui qu'un tag a donné,
/// puis **normalisé dans les deux cas** (`rules::canonical_country`). Extrait de
/// `store` pour être testable sans base.
pub fn final_country(rules: &Rules, h: &Harmonized, native_country: Option<&str>) -> Option<String> {
    native_country
        .filter(|c| !c.trim().is_empty())
        .map(|s| s.to_string())
        .or_else(|| h.country.clone())
        .and_then(|c| rules::canonical_country(&c, &rules.country_aliases))
}

/// Re-applies the rules to one mod, from its active version's files — after
/// another version was made active, whose tags may say something else (a
/// car's tech sheet takes what they deduce, FICHE§6.2). `false` when the mod
/// or its files cannot be found: nothing is changed then.
pub fn harmonize_mod(conn: &Connection, cfg: &AppConfig, rules: &Rules, id: &str) -> rusqlite::Result<bool> {
    let Some(m) = overlay::get_mod(conn, id)? else {
        return Ok(false);
    };
    let Some((h, native_country)) = recompute_for(conn, cfg, rules, &m) else {
        return Ok(false);
    };
    store(conn, id, &h, native_country.as_deref(), rules)?;
    Ok(true)
}

/// Réapplique l'ontologie à tous les mods (après édition des règles).
/// Renvoie le nombre de mods retraités.
pub fn harmonize_all(conn: &Connection, cfg: &AppConfig, rules: &Rules) -> rusqlite::Result<usize> {
    harmonize_all_counting(conn, cfg, rules).map(|(n, _)| n)
}

/// The startup pass of a new engine version: re-harmonizes the whole library
/// **once per version**, the stamp being laid only when it succeeded, and
/// nothing is tried without an accessible library (an unmounted external disk
/// would turn an empty sweep into a catch-up done, and the base would stay
/// stale for good). `rules` is loaded only when the pass runs. `Some(n)`: the
/// mods it processed; `None`: nothing to do.
pub fn catch_up_engine(
    conn: &Connection,
    cfg: &AppConfig,
    lib_ready: bool,
    rules: impl FnOnce() -> Rules,
) -> rusqlite::Result<Option<usize>> {
    let engine = rules::ENGINE_VERSION.to_string();
    let stamped = overlay::get_meta(conn, overlay::META_ENGINE_VERSION).unwrap_or(None);
    if !lib_ready || stamped.as_deref() == Some(engine.as_str()) {
        return Ok(None);
    }
    let rules = rules();
    let n = crate::timing::step("setup.harmonize", || harmonize_all(conn, cfg, &rules))?;
    if let Err(e) = overlay::set_meta(conn, overlay::META_ENGINE_VERSION, &engine) {
        log::warn!("stamping engine version failed, catch-up will run again: {e}");
    }
    Ok(Some(n))
}

/// `harmonize_all`, which also counts, per rule id, the mods each rule acted
/// on (`Harmonized::fired`) - the effect counters of the Rules screen
/// (REGLES§8.3), measured on the pass that stores, not on a second one.
pub fn harmonize_all_counting(conn: &Connection, cfg: &AppConfig, rules: &Rules) -> rusqlite::Result<(usize, Effects)> {
    let mods = overlay::list_mods(conn)?;
    let mut n = 0;
    let mut effects = Effects::new();
    let outputs = rule_outputs(rules);
    // One transaction for the whole pass: the Rules screen re-applies on every
    // switch now, and a commit per mod is a disk sync per mod.
    let tx = conn.unchecked_transaction()?;
    for m in &mods {
        let Some((h, native_country)) = recompute_for(conn, cfg, rules, m) else {
            continue;
        };
        count(&mut effects, &h, &masked_categories(conn, m, &h), &outputs);
        match store(conn, &m.id_interne, &h, native_country.as_deref(), rules) {
            Ok(()) => n += 1,
            Err(e) => log::warn!("harmonisation of {} not stored: {e}", m.id_interne),
        }
    }
    tx.commit()?;
    Ok((n, effects))
}

/// What the Rules screen counts per rule id (REGLES§8.3): the mods the rule
/// acts on, and among them the mods where a category decision hides what it
/// produced - so a rule the user overrode does not look useless.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Effects {
    acts: std::collections::BTreeMap<String, usize>,
    masked: std::collections::BTreeMap<String, usize>,
}

impl Effects {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the number of mods a rule acts on (tests build counters by hand).
    #[cfg(test)]
    pub fn insert(&mut self, id: String, n: usize) {
        self.acts.insert(id, n);
    }

    /// The mods a rule acts on.
    pub fn get(&self, id: &str) -> Option<&usize> {
        self.acts.get(id)
    }

    /// Rule id → mods it acts on.
    #[cfg(test)]
    pub fn iter(&self) -> impl Iterator<Item = (&String, &usize)> {
        self.acts.iter()
    }

    /// Among them, those where a category decision hides its result.
    pub fn masked(&self, id: &str) -> usize {
        self.masked.get(id).copied().unwrap_or(0)
    }
}

/// Rule id → the category tags it produces: what a decision can hide. A track
/// category of the allowlist has no id of its own (`track-category:#x`).
type Outputs = std::collections::BTreeMap<String, Vec<String>>;

fn rule_outputs(rules: &Rules) -> Outputs {
    let mut out = Outputs::new();
    let mut put = |id: &Option<String>, tags: &[String]| {
        if let Some(id) = id {
            out.insert(id.clone(), tags.iter().map(|t| crate::categories::key(t)).collect());
        }
    };
    for r in &rules.car.tag_merge {
        put(&r.id, &r.to);
    }
    for r in &rules.car.name_to_tag {
        put(&r.id, &r.add);
    }
    for r in &rules.car.class_fix {
        put(&r.id, &r.add);
    }
    for r in &rules.car.year_to_tag {
        put(&r.id, &r.add);
    }
    for r in &rules.track.tag_merge {
        put(&r.id, &r.to);
    }
    for c in &rules.track.category_allowlist {
        let tag = crate::categories::key(c);
        out.insert(crate::rule_overlay::category_key(c), vec![tag]);
    }
    out
}

/// The computed categories a decision of the user's hides on this mod: a
/// track's when they were taken off. A car has no category.
fn masked_categories(conn: &Connection, m: &overlay::ModRow, h: &Harmonized) -> BTreeSet<String> {
    if ModKind::from_column(&m.kind) == ModKind::Car {
        return BTreeSet::new();
    }
    let Ok(Some(d)) = overlay::get_category_decision(conn, &m.id_interne) else {
        return BTreeSet::new();
    };
    h.categories
        .iter()
        .filter(|c| {
            d.removed
                .iter()
                .any(|r| crate::categories::key(r) == crate::categories::key(c))
        })
        .map(|c| crate::categories::key(c))
        .collect()
}

fn count(effects: &mut Effects, h: &Harmonized, masked: &BTreeSet<String>, outputs: &Outputs) {
    for id in &h.fired {
        *effects.acts.entry(id.clone()).or_default() += 1;
        if outputs.get(id).is_some_and(|o| o.iter().any(|t| masked.contains(t))) {
            *effects.masked.entry(id.clone()).or_default() += 1;
        }
    }
}

/// The effect counters without storing anything: what the Rules screen shows
/// when it opens.
pub fn effects(conn: &Connection, cfg: &AppConfig, rules: &Rules) -> rusqlite::Result<Effects> {
    let mut effects = Effects::new();
    let outputs = rule_outputs(rules);
    for m in &overlay::list_mods(conn)? {
        if let Some((h, _)) = recompute_for(conn, cfg, rules, m) {
            count(&mut effects, &h, &masked_categories(conn, m, &h), &outputs);
        }
    }
    Ok(effects)
}

/// Recalcule l'harmonisation d'un mod en relisant sa version active (lecture
/// seule), **et rend le pays natif qu'il vient d'y lire**.
///
/// Les deux repartent ensemble parce qu'ils viennent du même fichier, et c'est
/// une correction : un second lecteur, à côté, appelait `read_car` quel que
/// soit le type. Un circuit n'ayant pas d'`ui_car.json`, son pays revenait
/// vide à chaque réharmonisation — et comme `apply_track` n'extrait aucun pays
/// d'un tag, la valeur posée à l'import était **effacée**, en silence, dès
/// qu'on touchait aux règles. Le bug était dans la duplication, pas dans le
/// `read_car` : un seul lecteur ne peut pas se tromper de type.
fn recompute_for(
    conn: &Connection,
    cfg: &AppConfig,
    rules: &Rules,
    m: &ModRow,
) -> Option<(Harmonized, Option<String>)> {
    read_and_compute(conn, cfg, rules, m).map(|(ui, h)| (h, ui.country))
}

/// Reads a mod's active version (read-only) and classifies it: what its file
/// says, and what the rules make of it. The survey needs both side by side.
pub fn read_and_compute(
    conn: &Connection,
    cfg: &AppConfig,
    rules: &Rules,
    m: &ModRow,
) -> Option<(uijson::UiInfo, Harmonized)> {
    let kind = ModKind::from_column(&m.kind);
    let vid = m.active_version_id.as_ref()?;
    let stored = overlay::get_version_path(conn, vid).ok().flatten()?;
    let lib = crate::libpath::resolve(cfg.library_path.as_deref(), &stored)?;
    let ui = match kind {
        ModKind::Car => uijson::read_car(&lib),
        ModKind::Track => uijson::read_track(&lib),
    }
    .unwrap_or_default();
    let class = ui.class.clone().unwrap_or_default();
    let name = ui.name.clone().unwrap_or_else(|| m.id_interne.clone());
    let h = compute(
        rules,
        kind,
        &ui.tags,
        &name,
        &class,
        FileValues {
            car_id: &m.id_interne,
            country: ui.country.as_deref(),
            brand: ui.brand.as_deref(),
            year: m.year,
            bhp: crate::techsheet::ui::power_bhp(ui.bhp.as_deref()),
            weight_kg: crate::techsheet::ui::weight_kg(ui.weight.as_deref()),
            layouts: &ui.layouts,
        },
    );
    Some((ui, h))
}

/// What the harmonisation would store for every mod under `rules`, computed
/// and NEVER stored: `mod id → classification` (rule tags, category, class,
/// final country, spec fields), serialised so two runs compare as strings.
///
/// **Plus a car's category families**, which are not stored at all - the
/// library derives them from the tags when it displays them (`families.ts`) -
/// but which the user sees change in the index. Left out, a catalogue update
/// that only moved tags between families reported "0 mods reclassified" while
/// the index had changed: measured on the dev install with `tuned` added to
/// Street.
///
/// The "diff nul" bench of REGLES§13.5: restructuring how rules are stored
/// must classify the library exactly as before, and the only proof is to
/// classify it twice and compare. A mod whose files cannot be read is left
/// out on both sides.
// The benches compare classifications; the application also needs the rules
// that acted, and calls `snapshot_fired`.
#[cfg(test)]
pub fn snapshot(
    conn: &Connection,
    cfg: &AppConfig,
    rules: &Rules,
) -> rusqlite::Result<std::collections::BTreeMap<String, String>> {
    snapshot_fired(conn, cfg, rules).map(|(lines, _, _)| lines)
}

/// What a car's families are read from - the Rust twin of `familyTagsOf`
/// (`families.ts`), minus the category the user forced: this serves the
/// reports on what the RULES change (the catalogue update, the survey), where
/// a decision of the user's is not the rules' doing. It reads: its file's tags,
/// the rules' tags and the user's - **not its class**: `street` and `race` are
/// the two values of the class filter, no longer families (TAXO§7.3). A car no
/// family reaches is told apart by its class instead, in the three computed
/// entries that close the families (TAXO§6.1).
pub fn family_tags<'a>(
    from_mod: &'a [String],
    h: &'a Harmonized,
    manual: &'a [String],
) -> impl Iterator<Item = &'a String> {
    from_mod.iter().chain(&h.tags_from_rule).chain(manual)
}

/// Mod id → ids of the families it reaches, from its tags alone.
pub type FamiliesOf = std::collections::BTreeMap<String, std::collections::BTreeSet<String>>;

/// Mod id → ids of the rules that acted on it (`Harmonized::fired`).
pub type Fired = std::collections::BTreeMap<String, Vec<String>>;

/// `snapshot`, plus which rules acted on each mod - what lets a catalogue
/// update say which rule reclassified what (REGLES§6.3), from the same pass.
pub fn snapshot_fired(
    conn: &Connection,
    cfg: &AppConfig,
    rules: &Rules,
) -> rusqlite::Result<(std::collections::BTreeMap<String, String>, Fired, FamiliesOf)> {
    let mut out = std::collections::BTreeMap::new();
    let mut fired = Fired::new();
    let mut of_families = FamiliesOf::new();
    for m in overlay::list_mods(conn)? {
        let Some((mut h, native)) = recompute_for(conn, cfg, rules, &m) else {
            continue;
        };
        let country = final_country(rules, &h, native.as_deref());
        h.tags_from_rule.sort();
        // What the library reads a car's families from (`familiesOfTags`), as
        // it does: its tags, and its class (SPEC-classes.md section 6).
        let families: std::collections::BTreeSet<String> = if m.kind == "Car" {
            // A class "to confirm" adds no family until the player files it.
            let class = crate::car_classes::shown(m.class_forced.as_deref(), h.class_id.as_deref())
                .filter(|_| m.class_forced.is_some() || !h.class_deduced);
            crate::car_classes::families(
                rules,
                family_tags(&m.tags_from_mod, &h, &m.tags_manual),
                class.as_deref(),
            )
            .into_iter()
            .collect()
        } else {
            Default::default()
        };
        let line = serde_json::to_string(&(&h, country, &families)).unwrap_or_default();
        of_families.insert(m.id_interne.clone(), families);
        fired.insert(m.id_interne.clone(), std::mem::take(&mut h.fired));
        out.insert(m.id_interne, line);
    }
    Ok((out, fired, of_families))
}

/// The mods two snapshots classify differently.
pub fn snapshot_diff(
    a: &std::collections::BTreeMap<String, String>,
    b: &std::collections::BTreeMap<String, String>,
) -> Vec<String> {
    a.keys()
        .chain(b.keys().filter(|k| !a.contains_key(*k)))
        .filter(|k| a.get(*k) != b.get(*k))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A country reaches the overlay by one of TWO paths, and they must not
    /// disagree: the `country` field of the mod's `ui_*.json`, or, when that
    /// field is empty, a tag the rules recognise (`extraction_country`). This
    /// is why the normalisation lives in `store` and nowhere else — done at
    /// `ui_json` read time, it would have left the second path untouched, and
    /// a car tagged `usa` would have been filed apart from a car declaring
    /// `U.S.A.` while both mean the same country.
    #[test]
    fn both_paths_to_a_country_land_on_the_same_spelling() {
        let rules = rules::default_rules();

        // 1. Déclaré dans le fichier, orthographe non canonique.
        let declared = compute(
            &rules,
            ModKind::Car,
            &[],
            "Any Car",
            "street",
            FileValues {
                country: Some("U.S.A."),
                ..Default::default()
            },
        );
        let from_file = super::final_country(&rules, &declared, Some("U.S.A."));

        // 2. Champ natif vide : c'est le tag qui parle.
        let tagged = compute(
            &rules,
            ModKind::Car,
            &["usa".into()],
            "Any Car",
            "street",
            FileValues::default(),
        );
        let from_tag = super::final_country(&rules, &tagged, None);

        assert_eq!(from_file.as_deref(), Some("United States"), "declared in the file");
        assert_eq!(from_tag.as_deref(), Some("United States"), "deduced from a tag");
        assert_eq!(from_file, from_tag, "the two paths file the car under one country");
    }

    /// A declared country always wins over a tag: the author took the trouble
    /// to write it. The alias table normalises it, it never overrides it.
    /// TAXO§7: a car filed under something that is no brand takes the brand
    /// its name gives; one whose name gives none has no brand.
    #[test]
    fn a_car_of_a_pack_is_filed_under_the_brand_in_its_name() {
        let mut rules = rules::default_rules();
        rules.not_brands.insert("aer".into());
        // A merged spelling is part of what a name is searched for - and
        // needs no library to be known, unlike the elected brands.
        rules.brand_aliases.insert("ferrari".into(), "Ferrari".into());
        let car = |name: &str| {
            let own = FileValues {
                brand: Some("AER"),
                ..Default::default()
            };
            compute(&rules, ModKind::Car, &[], name, "race", own).brand
        };
        assert_eq!(car("Ferrari 488 GTE").as_deref(), Some("Ferrari"));
        assert_eq!(
            car("Benetton B191").as_deref(),
            None,
            "nothing found, the car has no brand and keeps no pack's name"
        );
    }

    /// A fictional car of a studio (a Formula Hybrid of "Race Sim Studio") has
    /// no brand: the studio the first import stored is dropped when the rules
    /// are applied again, a real brand never is (`COALESCE` alone would keep it).
    #[test]
    fn a_studio_stored_as_the_brand_is_dropped_and_a_real_brand_is_kept() {
        let base = crate::testutil::temp_dir("harmo-nonbrand");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        let mut rules = rules::default_rules();
        rules.not_brands.insert("race sim studio".into());
        rules.brand_aliases.insert("ferrari".into(), "Ferrari".into());
        let store_as = |id: &str, stored: &str, file_brand: &str, name: &str| {
            overlay::upsert_mod(&conn, id, "Car", Some(stored), Some(name), "h", None, &now).unwrap();
            let own = FileValues {
                brand: Some(file_brand),
                ..Default::default()
            };
            let h = compute(&rules, ModKind::Car, &[], name, "race", own);
            store(&conn, id, &h, None, &rules).unwrap();
            overlay::get_mod(&conn, id).unwrap().unwrap().brand
        };
        assert_eq!(
            store_as(
                "rss_hybrid",
                "Race Sim Studio",
                "Race Sim Studio",
                "Formula Hybrid 2018"
            ),
            None,
            "no real brand in the name: unknown brand, not the studio"
        );
        assert_eq!(
            store_as("rss_ferrari", "Race Sim Studio", "Race Sim Studio", "Ferrari 488 GTE").as_deref(),
            Some("Ferrari"),
            "the name still gives a real brand"
        );
        assert_eq!(
            store_as("plain", "Lotus", "Lotus", "Exige").as_deref(),
            Some("Lotus"),
            "a real brand is kept"
        );
    }

    #[test]
    fn a_declared_country_is_normalised_not_replaced_by_a_tag() {
        let rules = rules::default_rules();
        let h = compute(
            &rules,
            ModKind::Car,
            &["germany".into()],
            "Any Car",
            "street",
            FileValues {
                country: Some("U.S.A."),
                ..Default::default()
            },
        );
        assert_eq!(
            super::final_country(&rules, &h, Some("U.S.A.")).as_deref(),
            Some("United States"),
            "the file said the United States, the tag does not get to say Germany"
        );
    }

    /// **A track keeps its country when the rules are re-applied.**
    ///
    /// Real bug, and a silent one: re-harmonising read the native country
    /// through `read_car` whatever the kind. A track has no `ui_car.json`, so
    /// its country came back empty — and `apply_track` extracts none from a
    /// tag — which blanked in the overlay what the import had read correctly.
    /// Nothing said so: the country simply left the sheet and the filter, the
    /// next time the rules were touched.
    ///
    /// The test goes through the whole path (library on disk, overlay, active
    /// version) because that is where the bug was: the two readers were each
    /// right on their own, and only disagreed once assembled.
    /// The bench itself: a change of rules that reclassifies a mod is seen,
    /// one that changes nothing is not.
    #[test]
    fn a_snapshot_sees_a_reclassification_and_nothing_else() {
        let base = crate::testutil::temp_dir("harmo-snapshot");
        let lib = base.join("lib");
        let dir = lib.join("cars").join("rss_car").join("v");
        std::fs::create_dir_all(dir.join("ui")).unwrap();
        std::fs::write(
            dir.join("ui").join("ui_car.json"),
            r#"{"name":"RSS Formula","class":"race","tags":["singleseater","rwd"]}"#,
        )
        .unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(&conn, "rss_car", "Car", None, Some("RSS Formula"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "rss_car_v",
            "rss_car",
            Some("1.0"),
            None,
            &now,
            &dir.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &["singleseater".to_string(), "rwd".to_string()],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "rss_car", "rss_car_v").unwrap();
        let cfg = AppConfig {
            library_path: Some(lib.clone()),
            ..Default::default()
        };
        let rules = rules::default_rules();
        let before = snapshot(&conn, &cfg, &rules).unwrap();
        assert_eq!(before.len(), 1, "the mod is classified");
        assert!(
            snapshot_diff(&before, &snapshot(&conn, &cfg, &rules.clone()).unwrap()).is_empty(),
            "same rules, same classification"
        );
        let mut changed = rules.clone();
        changed.car.extraction_specs.drivetrain.clear();
        assert_eq!(
            snapshot_diff(&before, &snapshot(&conn, &cfg, &changed).unwrap()),
            vec!["rss_car".to_string()],
            "losing the drivetrain extraction reclassifies the car"
        );
        // A family is derived, never stored - and still a reclassification.
        let mut refamilied = rules.clone();
        for f in &mut refamilied.car.category_families {
            f.tags.retain(|t| t != "singleseater");
        }
        assert_eq!(
            snapshot_diff(&before, &snapshot(&conn, &cfg, &refamilied).unwrap()),
            vec!["rss_car".to_string()],
            "leaving Open-wheel is a change the index shows"
        );
    }

    /// ESPACE§3: a showcase mod keeps its `ui/` files, which is all the rules
    /// read - so a rule added later still reaches it, and no mod is left out of
    /// a catalogue update for being in the showcase.
    #[test]
    fn a_showcase_mod_is_reclassified_by_a_new_rule_like_any_other() {
        let base = crate::testutil::temp_dir("harmo-showcase");
        let lib = base.join("lib");
        let dir = lib.join("cars").join("honda_civic").join("v");
        std::fs::create_dir_all(dir.join("ui")).unwrap();
        std::fs::write(
            dir.join("ui").join("ui_car.json"),
            r#"{"name":"Honda Civic EK Cup","class":"street","tags":["fwd"]}"#,
        )
        .unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(
            &conn,
            "honda_civic",
            "Car",
            None,
            Some("Honda Civic EK Cup"),
            "h",
            None,
            &now,
        )
        .unwrap();
        overlay::insert_version(
            &conn,
            "honda_civic_v",
            "honda_civic",
            Some("1.0"),
            None,
            &now,
            &dir.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "honda_civic", "honda_civic_v").unwrap();
        conn.execute("UPDATE versions SET content_state = 'skeleton'", [])
            .unwrap();
        let cfg = AppConfig {
            library_path: Some(lib),
            ..Default::default()
        };
        let mut rules = rules::default_rules();
        rules.car.name_to_tag.push(pitbox_catalog::rules::NameToTag {
            id: Some("t".into()),
            name_contains: "cup".into(),
            whole_word: true,
            add: vec!["#cup".into()],
        });
        assert!(
            harmonize_mod(&conn, &cfg, &rules, "honda_civic").unwrap(),
            "the skeleton is read"
        );
        let m = overlay::get_mod(&conn, "honda_civic").unwrap().unwrap();
        assert!(
            m.tags_from_rule.iter().any(|t| t.trim_start_matches('#') == "cup"),
            "the new rule tagged the showcase car: {:?}",
            m.tags_from_rule
        );
    }

    /// TAXO§7.3: the year the rules read is the best the app knows - the user's
    /// correction on the tech sheet before the file's - and a forced "unknown"
    /// is an unknown year: only then does a vintage tag make a car Classic.
    #[test]
    fn the_year_a_user_corrects_is_the_one_that_makes_a_car_classic() {
        let base = crate::testutil::temp_dir("harmo-year");
        let lib = base.join("lib");
        let dir = lib.join("cars").join("old_car").join("v");
        std::fs::create_dir_all(dir.join("ui")).unwrap();
        std::fs::write(
            dir.join("ui").join("ui_car.json"),
            r#"{"name":"Old Car","class":"street","tags":["vintage"],"year":2005}"#,
        )
        .unwrap();
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(&conn, "old_car", "Car", None, Some("Old Car"), "h", Some(2005), &now).unwrap();
        overlay::insert_version(
            &conn,
            "old_car_v",
            "old_car",
            Some("1.0"),
            None,
            &now,
            &dir.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "old_car", "old_car_v").unwrap();
        let cfg = AppConfig {
            library_path: Some(lib),
            ..Default::default()
        };
        let rules = rules::default_rules();
        let classic = |conn: &Connection| {
            harmonize_mod(conn, &cfg, &rules, "old_car").unwrap();
            let m = overlay::get_mod(conn, "old_car").unwrap().unwrap();
            m.tags_from_rule.iter().any(|t| t == "#classic")
        };
        let edit = |value: serde_json::Value| crate::techsheet::Edit {
            field: "year".into(),
            value,
            revert: false,
        };
        assert!(
            !classic(&conn),
            "2005 is known: the vintage tag does not make it Classic"
        );
        crate::techsheet::save_user(&conn, "old_car", vec![edit(serde_json::json!(1967))]).unwrap();
        assert!(classic(&conn), "corrected to 1967 by hand");
        crate::techsheet::save_user(&conn, "old_car", vec![edit(serde_json::Value::Null)]).unwrap();
        assert!(classic(&conn), "forced unknown: the vintage tag decides");
        crate::techsheet::save_user(&conn, "old_car", vec![edit(serde_json::json!(1995))]).unwrap();
        assert!(!classic(&conn), "corrected to 1995: known and recent again");
    }

    /// REGLES§13.5 on a REAL install: the rules as the legacy `tag-rules.json`
    /// held them, against the rules after the migration to catalogue +
    /// overlays - the library must be classified exactly the same. Works on
    /// COPIES of the config files; the install itself is only read.
    ///
    /// ```text
    /// cargo test --lib harmonize::tests::real_install_diff_nul -- --ignored --nocapture
    /// ```
    /// `PITBOX_CONFIG_DIR` overrides `%APPDATA%\com.pitbox.app`. Without a
    /// legacy file there (already migrated), the retired copy is used.
    /// What the Rules screen costs on a real library (REGLES§8.3): the
    /// counters when it opens, then a re-application as every switch does -
    /// on a copy, the real base is never written. Prints the timings and the
    /// busiest rules; `--nocapture` to read them.
    #[test]
    #[ignore = "reads the Pit Box configuration and library of this machine"]
    fn real_install_effect_counters() {
        let src = std::env::var_os("PITBOX_CONFIG_DIR")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("APPDATA").map(|d| std::path::Path::new(&d).join("com.pitbox.app")))
            .expect("PITBOX_CONFIG_DIR or APPDATA");
        let work = crate::testutil::temp_dir("real-effects");
        for f in ["config.json", "overlay.sqlite", "taxonomy.json", "rules-overlay.json"] {
            if src.join(f).is_file() {
                std::fs::copy(src.join(f), work.join(f)).unwrap();
            }
        }
        let cfg: AppConfig = serde_json::from_str(&std::fs::read_to_string(work.join("config.json")).unwrap()).unwrap();
        let conn = overlay::open(&work.join("overlay.sqlite")).unwrap();
        let rules = rules::load_from_dir(&work);

        let t = std::time::Instant::now();
        let fx = effects(&conn, &cfg, &rules).unwrap();
        println!("counters: {} rules acting, {:?}", fx.iter().count(), t.elapsed());
        let t = std::time::Instant::now();
        let (n, fx2) = harmonize_all_counting(&conn, &cfg, &rules).unwrap();
        println!("re-application: {n} mods, {:?}", t.elapsed());
        assert_eq!(fx, fx2, "the stored pass counts what the read-only one does");
        let mut top: Vec<_> = fx.iter().collect();
        top.sort_by(|a, b| b.1.cmp(a.1));
        for (id, n) in top.iter().take(10) {
            println!("  {n:>4}  {id}");
        }
    }

    #[test]
    #[ignore = "reads the Pit Box configuration and library of this machine"]
    fn real_install_diff_nul() {
        let src = std::env::var_os("PITBOX_CONFIG_DIR")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("APPDATA").map(|d| std::path::Path::new(&d).join("com.pitbox.app")))
            .expect("PITBOX_CONFIG_DIR or APPDATA");
        let work = crate::testutil::temp_dir("real-diff-nul");
        for f in ["config.json", "overlay.sqlite", "taxonomy.json"] {
            if src.join(f).is_file() {
                std::fs::copy(src.join(f), work.join(f)).unwrap();
            }
        }
        let legacy = ["tag-rules.json", "tag-rules.pre-overlay.json"]
            .iter()
            .map(|f| src.join(f))
            .find(|p| p.is_file())
            .expect("a legacy rules file to compare against");
        std::fs::copy(&legacy, work.join("tag-rules.json")).unwrap();

        let cfg: AppConfig = serde_json::from_str(&std::fs::read_to_string(work.join("config.json")).unwrap()).unwrap();
        let conn = overlay::open(&work.join("overlay.sqlite")).unwrap();

        // Before: the legacy file as the pre-layer load used it - its lists
        // as written, the allowlist refilled when missing, the taxonomy
        // tables from the (already migrated) taxonomy overlay.
        let mut before: Rules =
            serde_json::from_str(&std::fs::read_to_string(work.join("tag-rules.json")).unwrap()).unwrap();
        let tax = crate::taxonomy::load_or_migrate(&work.join("taxonomy.json"), &before.clone());
        crate::taxonomy::apply(&mut before, &crate::taxonomy::catalog(), &tax);
        if before.track.category_allowlist.is_empty() {
            before.track.category_allowlist = rules::default_rules().track.category_allowlist;
        }

        let after = rules::load_from_dir(&work);
        let migrated: pitbox_catalog::rules::RulesOverlay =
            serde_json::from_str(&std::fs::read_to_string(work.join("rules-overlay.json")).unwrap()).unwrap();
        println!("migrated overlay: {}", serde_json::to_string(&migrated).unwrap());
        assert!(
            work.join("tag-rules.pre-overlay.json").is_file(),
            "legacy file set aside"
        );

        let a = snapshot(&conn, &cfg, &before).unwrap();
        let b = snapshot(&conn, &cfg, &after).unwrap();
        let diff = snapshot_diff(&a, &b);
        println!("{} mods classified, {} classified differently", a.len(), diff.len());
        for id in diff.iter().take(20) {
            println!("  {id}");
        }
        assert!(diff.is_empty(), "diff nul: the migration must not reclassify anything");
    }

    #[test]
    fn re_applying_the_rules_leaves_a_track_its_country() {
        let base = crate::testutil::temp_dir("harmo-track-country");
        let lib = base.join("lib");
        let dir = lib.join("tracks").join("le_lancone").join("v");
        std::fs::create_dir_all(dir.join("ui")).unwrap();
        // Verbatim du mod réel : l'auteur a voulu écrire deux entrées.
        std::fs::write(
            dir.join("ui").join("ui_track.json"),
            r#"{"name":"Le Lancone","country":"France\", \"Corsica","tags":["rally"]}"#,
        )
        .unwrap();

        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        overlay::upsert_mod(&conn, "le_lancone", "Track", None, Some("Le Lancone"), "h", None, &now).unwrap();
        overlay::insert_version(
            &conn,
            "le_lancone_v",
            "le_lancone",
            Some("1.0"),
            None,
            &now,
            &dir.to_string_lossy(),
            None,
            "sig",
            &[],
            &[],
            &[],
            &[],
            None,
        )
        .unwrap();
        overlay::set_active_version(&conn, "le_lancone", "le_lancone_v").unwrap();

        let cfg = AppConfig {
            library_path: Some(lib.clone()),
            ..Default::default()
        };
        let rules = rules::default_rules();
        harmonize_all(&conn, &cfg, &rules).unwrap();

        let row = overlay::list_mods(&conn)
            .unwrap()
            .into_iter()
            .find(|m| m.id_interne == "le_lancone")
            .expect("the track is listed");
        assert_eq!(
            row.country.as_deref(),
            Some("France"),
            "a track keeps the country of its own ui_track.json, read up to the quote"
        );
    }

    /// SPEC-classes.md section 10: the layouts of a track are read from its
    /// folders - a mountain road tagged `circuit` by its author is not a
    /// circuit, a circuit has the level its largest layout gives.
    #[test]
    fn a_track_is_typed_and_graded_from_its_layouts() {
        let base = crate::testutil::temp_dir("harmo-track-level");
        let lib = base.join("lib");
        let conn = overlay::open(&base.join("overlay.sqlite")).unwrap();
        let now = chrono::Local::now().to_rfc3339();
        // (id, [(layout folder, ui_track.json)]): `ui/<layout>/ui_track.json`.
        let tracks: [(&str, &[(&str, &str)]); 3] = [
            (
                "wicklow",
                &[(
                    "full",
                    r#"{"name":"Wicklow Full","length":"50km","pitboxes":60,"tags":["road"]}"#,
                )],
            ),
            (
                "mulholland",
                &[(
                    "east",
                    r#"{"name":"Mulholland Drive","length":"1900","pitboxes":21,"tags":["hillclimb","circuit"]}"#,
                )],
            ),
            (
                "spa_like",
                &[
                    (
                        "short",
                        r#"{"name":"Spa Short","length":"2100m","pitboxes":"24","tags":["circuit"]}"#,
                    ),
                    (
                        "gp",
                        r#"{"name":"Spa GP","length":"7.004m","pitboxes":24,"tags":["circuit"]}"#,
                    ),
                ],
            ),
        ];
        for (id, layouts) in tracks {
            let dir = lib.join("tracks").join(id).join("v");
            for (layout, json) in layouts {
                std::fs::create_dir_all(dir.join("ui").join(layout)).unwrap();
                std::fs::write(dir.join("ui").join(layout).join("ui_track.json"), json).unwrap();
            }
            overlay::upsert_mod(&conn, id, "Track", None, Some(id), "h", None, &now).unwrap();
            let vid = format!("{id}_v");
            overlay::insert_version(
                &conn,
                &vid,
                id,
                Some("1.0"),
                None,
                &now,
                &dir.to_string_lossy(),
                None,
                "sig",
                &[],
                &[],
                &[],
                &[],
                None,
            )
            .unwrap();
            overlay::set_active_version(&conn, id, &vid).unwrap();
        }
        let cfg = AppConfig {
            library_path: Some(lib.clone()),
            ..Default::default()
        };
        harmonize_all(&conn, &cfg, &rules::default_rules()).unwrap();

        let row = |id: &str| {
            overlay::list_mods(&conn)
                .unwrap()
                .into_iter()
                .find(|m| m.id_interne == id)
                .unwrap()
        };
        let road = row("mulholland");
        assert!(
            !road.categories.contains(&"#circuit".to_string()),
            "no layout proves it: {:?}",
            road.categories
        );
        assert!(
            road.categories.contains(&"#hillclimb".to_string()),
            "the type that excludes it stays"
        );
        assert_eq!(road.track_level, None, "a hillclimb has no grade");
        let circuit = row("spa_like");
        assert!(
            circuit.categories.contains(&"#circuit".to_string()),
            "nothing excludes it"
        );
        assert_eq!(
            circuit.track_level.as_deref(),
            Some("international"),
            "the largest layout: 7 km, 24 places"
        );
        // A track with no type is not graded: its length says nothing of a circuit.
        assert_eq!(row("wicklow").track_level, None, "no type, no level");

        // The user's decision counts: a circuit filed under freeroam loses its
        // level, and gets it back when the category is taken off.
        let rules = rules::default_rules();
        let ids = ["spa_like".to_string()];
        crate::categories::apply(
            &conn,
            &rules,
            &ids,
            &crate::categories::CategoryOp::Add("#freeroam".into()),
        )
        .unwrap();
        assert_eq!(row("spa_like").track_level, None, "filed under freeroam by the user");
        crate::categories::apply(
            &conn,
            &rules,
            &ids,
            &crate::categories::CategoryOp::Remove("#freeroam".into()),
        )
        .unwrap();
        assert_eq!(
            row("spa_like").track_level.as_deref(),
            Some("international"),
            "the level was only hidden"
        );
    }

    /// A base from before the level column reads without it, and the column
    /// is added on open: nothing is lost, the level comes at the next
    /// harmonisation.
    #[test]
    fn a_base_from_before_the_track_level_reads_its_tracks() {
        let base = crate::testutil::temp_dir("harmo-old-level");
        let path = base.join("overlay.sqlite");
        let now = chrono::Local::now().to_rfc3339();
        {
            let conn = overlay::open(&path).unwrap();
            overlay::upsert_mod(&conn, "old_track", "Track", None, Some("Old"), "h", None, &now).unwrap();
            conn.execute("ALTER TABLE mods DROP COLUMN track_level", []).unwrap();
        }
        let conn = overlay::open(&path).unwrap();
        let row = overlay::list_mods(&conn)
            .unwrap()
            .into_iter()
            .next()
            .expect("the track is still listed");
        assert_eq!(row.track_level, None, "no level until the next harmonisation");
    }

    /// A track declares a country like a car does, and writes it just as
    /// freely — hence a table shared by both families rather than one filed
    /// under `car`.
    #[test]
    fn a_track_country_goes_through_the_same_table() {
        let rules = rules::default_rules();
        let h = compute(
            &rules,
            ModKind::Track,
            &[],
            "Any Track",
            "",
            FileValues {
                country: Some("Great Britain"),
                ..Default::default()
            },
        );
        assert_eq!(
            super::final_country(&rules, &h, Some("Great Britain")).as_deref(),
            Some("United Kingdom")
        );
    }
}
