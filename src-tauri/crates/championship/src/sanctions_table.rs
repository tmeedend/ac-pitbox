//! The table of `docs/rules/sanctions-par-saison.md`, season by season, from
//! the shipped rulesets (DISC§6.6): a test keeps the document true to the
//! data. After a change of the data, rewrite it with
//! `PITBOX_UPDATE_DOCS=1 cargo test -p pitbox-championship sanctions_table`.

use crate::stewarding::{
    sanctions, Cell, ExcludedLaps, Fine, JumpStart, PitLanePenalty, Sanctions, StopSanction, Unsourced, JUMP_HEAVY_M,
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
            max,
            dollars,
        }) => {
            let unit = if dollars { "$ US" } else { "€" };
            let most = max.map_or(String::new(), |m| format!(", {m} {unit} au plus"));
            format!("amende de {per} {unit} par km/h{most}")
        }
        Some(_) => "amende, sans montant".into(),
    }
}

fn black_flag(s: &Sanctions) -> String {
    let excluded = match s.black_flag_laps_excluded {
        None => "",
        Some(ExcludedLaps::SafetyCar) => " hors voiture de sécurité, sans purger sous elle",
        Some(ExcludedLaps::SafetyCarOrVirtual) => {
            " hors voiture de sécurité, réelle ou virtuelle, sans purger sous elle"
        }
    };
    match s.black_flag_laps {
        0 => "immédiat".into(),
        laps => format!("après {laps} tours{excluded}"),
    }
}

/// What a black flag ignored costs, where it does not disqualify.
fn black_flag_ignored(s: &Sanctions, u: Unsourced) -> String {
    if s.black_flag_stops_scoring {
        star(" ; voiture plus comptée".into(), u, Cell::BlackFlagIgnored)
    } else {
        String::new()
    }
}

fn late_penalty(s: &Sanctions) -> String {
    let late = s.late_penalty;
    if late.drive_through == late.stop_and_go {
        format!("{} s", late.drive_through)
    } else {
        format!(
            "{} s ; {} s pour un stop-go de 10 s",
            late.drive_through, late.stop_and_go
        )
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
    let mut base = if s.restart_disqualifies {
        "voiture de sécurité ; un départ anticipé à la relance disqualifie".to_string()
    } else if let Some(car) = s.safety_car {
        let mut out = "voiture de sécurité".to_string();
        if car.pits_closed {
            out.push_str(", voie des stands fermée jusqu'au regroupement");
        }
        if car.lapped_wait {
            out.push_str(", puis ouverte au tour du leader d'abord");
        }
        out
    } else if s.yellow_flags {
        "drapeaux jaunes".into()
    } else {
        "aucune".into()
    };
    base = star(base, u, Cell::Neutralised);
    if let Some(car) = s.safety_car {
        // Sourced for the Grand Prix of the virtual safety car's years and,
        // circuit by circuit, for the stock car: the other series borrow it.
        base.push_str(&match (s.stock_car, car.virtual_first) {
            (true, _) => " ; à la vitesse publiée du circuit".to_string(),
            (_, sourced) => {
                // The series that borrow the Grand Prix's sanctions borrow its pace.
                let star = if sourced && !u.has(Cell::SafetyCarPass) {
                    ""
                } else {
                    "*"
                };
                format!(" ; tour {} % plus long{star}", car.slower_percent)
            }
        });
        if car.virtual_first {
            base.push_str(&match car.virtual_kmh {
                Some(kmh) => format!(" ; à {kmh} km/h sans regroupement pour un incident court"),
                None => " ; virtuelle pour un incident court".into(),
            });
            if car.virtual_pits_closed {
                base.push_str(", voie des stands fermée");
            }
            // How long an incident is a short one: Pit Box's own (DISC§6.4).
            base.push_str(", la vraie au-delà de 30 s*");
        }
        let pass = if s.safety_car_stop_and_go {
            "stop-go de 10 s"
        } else {
            "drive-through"
        };
        base.push_str(&format!(
            " ; dépassement : {}",
            star(pass.into(), u, Cell::SafetyCarPass)
        ));
    }
    if let Some(n) = s.stage_pits_closed_laps {
        base.push_str(&format!(
            " ; voie fermée {n} tours avant la fin d'une étape, ouverte à la pause"
        ));
    }
    if let Some(n) = s.stage_ends_at_caution_laps {
        base.push_str(&format!(
            " ; une neutralisation à {n} tours ou moins de la fin d'une étape la termine"
        ));
    }
    base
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
    let s = sanctions(&r.judged_for(None), r.season);
    let u = r.judged.period.map(|p| p.unsourced).unwrap_or_default();
    let exception = r
        .judged
        .period
        .and_then(|p| p.pit_lane_from_round)
        .map_or(String::new(), |n| format!(" (limite dès la manche {n})"));
    let row = format!(
        "{} | {}{exception} | {} | {} | {} | {}{} | {} | {}",
        star(jump_start(&s), u, Cell::JumpStart),
        star(pit_lane(&s).into(), u, Cell::PitLane),
        star(outside_race(&s), u, Cell::PitLaneFine),
        track_limits(&s, u, r.judged.period.is_some_and(|p| p.track_gain_seconds.is_some())),
        neutralised(&s, u),
        star(black_flag(&s), u, Cell::BlackFlag),
        black_flag_ignored(&s, u),
        star(late_penalty(&s), u, Cell::LatePenalty),
        mandatory_stop(&s, r.judged.params.stop_sanctions.is_some()),
    );
    // The series' own word for a drive-through (DISC§16): stock car's.
    if s.stock_car {
        row.replace("drive-through", "pass-through")
    } else {
        row
    }
}

/// A row's seasons: the years it covers, or the name of a ruleset that covers
/// no year in particular (the short oval, the 500 miles).
fn span(r: &crate::ruleset::Ruleset) -> (u16, u16, Option<String>) {
    match (r.season, r.years) {
        (Some(y), _) => (y, y, None),
        (None, Some([from, to])) => (from, to, None),
        _ => (0, 0, Some(r.name.clone())),
    }
}

fn table(title: &str, keep: impl Fn(&crate::ruleset::Ruleset) -> bool) -> String {
    let mut rulesets: Vec<_> = crate::discipline::rulesets().iter().filter(|r| keep(r)).collect();
    rulesets.sort_by_key(|r| span(r).0);
    let mut rows: Vec<(u16, u16, Option<String>, String)> = Vec::new();
    for r in rulesets {
        let (from, to, name) = span(r);
        let l = line(r);
        match rows.last_mut() {
            Some((_, last_to, None, last)) if name.is_none() && *last == l && from <= *last_to + 1 => {
                *last_to = to.max(*last_to)
            }
            _ => rows.push((from, to, name, l)),
        }
    }
    let mut out = format!(
        "### {title}\n\n| Saisons | Faux départ | Vitesse dans la voie, en course | En essais et en qualification | \
         Limites de piste, en course | Neutralisation | Drapeau noir, pénalité non purgée | Pénalité tombée trop tard | Arrêt obligatoire |\n| --- | --- | --- | --- | --- | --- | --- | --- | --- |\n"
    );
    for (from, to, name, l) in rows {
        let years = match name {
            Some(name) => name,
            None if from == to => from.to_string(),
            None => format!("{from}–{to}"),
        };
        out.push_str(&format!("| {years} | {l} |\n"));
    }
    out
}

fn by_prefix(prefix: &'static str) -> impl Fn(&crate::ruleset::Ruleset) -> bool {
    move |r| r.id.starts_with(prefix) && r.season.is_some()
}

fn generated() -> String {
    [
        table("Grand Prix", by_prefix("builtin-gp-")),
        table("Super Touring", by_prefix("builtin-touring-")),
        table("Série allemande", by_prefix("builtin-german-touring-")),
        table("GT mondial", by_prefix("builtin-gt-world-")),
        // The periods, not the 2021 season that inherits one.
        table("American open-wheel", |r| {
            r.id.starts_with("builtin-american-") && r.season.is_none()
        }),
        table("Stock car", |r| {
            r.id.starts_with("builtin-stock-car-") && r.season.is_none()
        }),
        // The FIA series with no sanctions sourced of their own: the Grand
        // Prix's period of the year, each value starred.
        table("GT européen", |r| {
            r.discipline.as_deref() == Some(crate::discipline::GT)
                && !r.id.starts_with("builtin-gt-world-")
                && r.judged.period.is_some()
        }),
        table("Prototypes d'endurance", |r| {
            r.discipline.as_deref() == Some(crate::discipline::PROTOTYPES) && r.judged.period.is_some()
        }),
        table("Sport-prototypes historiques", |r| {
            r.discipline.as_deref() == Some(crate::discipline::SPORT_PROTOTYPES) && r.judged.period.is_some()
        }),
        table("Formules de promotion", |r| {
            r.discipline.as_deref() == Some(crate::discipline::FORMULA) && r.judged.period.is_some()
        }),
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
