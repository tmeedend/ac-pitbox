//! The table of `docs/rules/sanctions-par-saison.md`, season by season, from
//! the shipped rulesets (DISC§6.6): a test keeps the document true to the
//! data. After a change of the data, rewrite it with
//! `PITBOX_UPDATE_DOCS=1 cargo test -p pitbox-championship sanctions_table`.

use crate::stewarding::{
    sanctions, Cell, Fine, JumpStart, PitLanePenalty, Sanctions, StopSanction, Unsourced, JUMP_HEAVY_M,
};

const DOC: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../docs/rules/sanctions-par-saison.md"
);
const BEGIN: &str = "<!-- generated: begin -->";
const END: &str = "<!-- generated: end -->";

/// The jump start's sanction; the line between its light and heavy steps is
/// Pit Box's, never sourced: always marked.
fn jump_start(s: &Sanctions) -> String {
    let heavy = s.jump_heavy_m.unwrap_or(JUMP_HEAVY_M);
    match s.jump_start {
        None => "non jugé".into(),
        Some(JumpStart::MinuteAdded) => "une minute ajoutée".into(),
        Some(JumpStart::StopAndGo) => "stop-go de 10 s".into(),
        Some(JumpStart::DriveThrough) => "drive-through".into(),
        Some(JumpStart::DriveThroughOrStopAndGo) => {
            format!("drive-through, stop-go de 10 s dès {heavy} m* d'avance")
        }
        Some(JumpStart::Graduated) => format!("5 ou 10 s selon l'avance, drive-through dès {heavy} m*"),
    }
}

fn pit_lane(s: &Sanctions) -> &'static str {
    match (s.pit_lane_speed, s.pit_lane_penalty) {
        (false, _) => "aucune limite",
        (true, PitLanePenalty::DriveThrough) => "drive-through",
        (true, PitLanePenalty::StopAndGo) => "stop-go de 10 s",
        (true, PitLanePenalty::Graduated) => "selon l'excès",
    }
}

fn outside_race(s: &Sanctions) -> String {
    match s.pit_lane_fine {
        _ if !s.pit_lane_speed => "aucune limite".into(),
        None => "rien".into(),
        Some(Fine {
            per_kmh: Some(per),
            max: Some(max),
        }) => format!("amende de {per} € par km/h, {max} € au plus"),
        Some(_) => "amende, sans montant".into(),
    }
}

/// `gain_sourced`: the period sets what a place kept costs.
fn track_limits(s: &Sanctions, u: Unsourced, gain_sourced: bool) -> String {
    if s.track_gain && s.track_gain_seconds.is_none() {
        return star(
            "place gagnée à rendre, sinon la sanction du faux départ".into(),
            u,
            Cell::TrackLimits,
        );
    }
    let counted = s.track_limits.map_or("rien de compté".into(), |t| {
        format!("{} avertissements, puis {} s", t.warnings, t.seconds)
    });
    let mut counted = star(counted, u, Cell::TrackLimits);
    if let Some(g) = s.track_gain_seconds.filter(|_| s.track_gain) {
        let star = if gain_sourced { "" } else { "*" };
        counted = format!("{counted} ; place gagnée à rendre, sinon {g} s{star}");
    }
    if s.cut_stop_and_go {
        format!("{counted} ; chicane coupée : stop-go de 10 s")
    } else {
        counted
    }
}

fn neutralised(s: &Sanctions, u: Unsourced) -> String {
    let base = if s.restart_disqualifies {
        "voiture de sécurité ; un départ anticipé à la relance disqualifie"
    } else if s.safety_car.is_some() {
        "voiture de sécurité"
    } else if s.yellow_flags {
        "drapeaux jaunes"
    } else {
        "aucune"
    };
    let base = star(base.into(), u, Cell::Neutralised);
    if s.safety_car.is_none() {
        return base;
    }
    let pass = if s.safety_car_stop_and_go {
        "stop-go de 10 s"
    } else {
        "drive-through"
    };
    format!("{base} ; dépassement : {}", star(pass.into(), u, Cell::SafetyCarPass))
}

fn seconds_of(s: StopSanction) -> String {
    match s {
        StopSanction::None => "rien".into(),
        StopSanction::Seconds { seconds } => format!("+{seconds} s"),
        StopSanction::SecondsPlusMissing { seconds } => format!("+{seconds} s et le temps manquant"),
        StopSanction::StopAndGo { seconds } => format!("stop-go de {seconds} s"),
        StopSanction::StopAndGoOfMissing => "stop-go du temps manquant".into(),
    }
}

/// The mandatory stop's sanctions; those the ruleset does not set are the
/// one-make cup's (DISC§6.1), not the season's: marked.
fn mandatory_stop(s: &Sanctions, sourced: bool) -> String {
    let Some(stop) = &s.mandatory_stop else {
        return "aucun".into();
    };
    let mark = if sourced { "" } else { "*" };
    format!(
        "hors fenêtre {}{mark}, trop court {}{mark}",
        seconds_of(stop.sanctions.outside),
        seconds_of(stop.sanctions.short)
    )
}

/// A value not found in the season's sources, marked.
fn star(value: String, u: Unsourced, cell: Cell) -> String {
    if u.has(cell) {
        format!("{value}*")
    } else {
        value
    }
}

/// One line of a season, its name apart: the same line for consecutive
/// seasons groups them.
fn line(r: &crate::ruleset::Ruleset) -> String {
    let s = sanctions(&r.judged, r.season);
    let u = r.judged.period.map(|p| p.unsourced).unwrap_or_default();
    let exception = r
        .judged
        .period
        .and_then(|p| p.pit_lane_from_round)
        .map_or(String::new(), |n| format!(" (limite dès la manche {n})"));
    format!(
        "{} | {}{exception} | {} | {} | {} | {} | {}",
        star(jump_start(&s), u, Cell::JumpStart),
        star(pit_lane(&s).into(), u, Cell::PitLane),
        star(outside_race(&s), u, Cell::PitLaneFine),
        track_limits(&s, u, r.judged.period.is_some_and(|p| p.track_gain_seconds.is_some())),
        neutralised(&s, u),
        star("20 s ; 30 s pour un stop-go de 10 s".into(), u, Cell::LatePenalty),
        mandatory_stop(&s, r.judged.params.stop_sanctions.is_some()),
    )
}

fn table(title: &str, prefix: &str) -> String {
    let mut seasons: Vec<_> = crate::discipline::rulesets()
        .iter()
        .filter(|r| r.id.starts_with(prefix) && r.season.is_some())
        .collect();
    seasons.sort_by_key(|r| r.season);
    let mut rows: Vec<(u16, u16, String)> = Vec::new();
    for r in seasons {
        let (year, l) = (r.season.unwrap_or_default(), line(r));
        match rows.last_mut() {
            Some((_, to, last)) if *last == l && *to + 1 == year => *to = year,
            _ => rows.push((year, year, l)),
        }
    }
    let mut out = format!(
        "### {title}\n\n| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | \
         Limites de piste, en course | Neutralisation | Pénalité tombée trop tard | Arrêt obligatoire |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n"
    );
    for (from, to, l) in rows {
        let years = if from == to {
            from.to_string()
        } else {
            format!("{from}–{to}")
        };
        out.push_str(&format!("| {years} | {l} |\n"));
    }
    out
}

fn generated() -> String {
    [
        table("Grand Prix", "builtin-gp-"),
        table("Super Touring", "builtin-touring-"),
        table("Série allemande", "builtin-german-touring-"),
    ]
    .join("\n")
}

/// The document's table is the shipped data's (DISC§6.6).
#[test]
fn the_sanctions_table_in_the_docs_is_the_data() {
    let doc = std::fs::read_to_string(DOC).expect("docs/rules/sanctions-par-saison.md");
    let (head, rest) = doc.split_once(BEGIN).expect("its begin marker");
    let (_, tail) = rest.split_once(END).expect("its end marker");
    let want = format!("{head}{BEGIN}\n{}{END}{tail}", generated());
    if std::env::var("PITBOX_UPDATE_DOCS").is_ok() {
        std::fs::write(DOC, &want).expect("rewritten");
        return;
    }
    assert!(
        doc == want,
        "docs/rules/sanctions-par-saison.md is not the data: rewrite it (see the head of sanctions_table.rs)"
    );
}
