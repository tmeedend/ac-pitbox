//! Pure's own weather plans, read where Pure Planner keeps them (METEO§4.1):
//! `extension/config-ext/PurePlanner/Plans/<Daycycle|Timed|Stamp>/<name>.json`.
//!
//! **Read only.** Pit Box lists them, sums them up for the screen and names
//! one in the launch preset (`PLAN = <Kind>/<name>`); it never converts their
//! segments into slots and never writes a plan of the user. The one file Pit
//! Box writes in that folder is its own session plan (`pure_session.rs`).
//!
//! What is read was measured on four real files (three Stamp plans shared on
//! Overtake, one Daycycle `last_used.json`): segments in `container[].data`,
//! each with its `duration` in seconds — the gap to the next segment's
//! `timestamp` — so the plan lasts the sum of them; `control.loop` and
//! `control.timemulti` beside them.

use std::path::Path;

use pitbox_weather::compile::PITBOX_SESSION_PLAN;
use pitbox_weather::plan::{PlanContent, PlanOrigin, PurePlanKind, WeatherPlan, WeatherPlanId};
use serde::Serialize;
use serde_json::Value;

/// Prefix of a Pure plan's id in a session's reference: it tells the launch
/// where to look, and never collides with Pit Box's own `wp-` ids.
pub const ID_PREFIX: &str = "pure:";

/// What the screen shows of a Pure plan.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PurePlanSummary {
    /// `pure:<Kind>/<file_stem>`, the id a session refers to it by.
    pub id: String,
    pub kind: PurePlanKind,
    pub file_stem: String,
    pub segments: usize,
    /// Sum of the segments' durations, in game minutes.
    pub total_min: u32,
    pub loops: bool,
    /// `control.timemulti`: a Pure plan runs its own clock (METEO§4).
    pub time_multiplier: Option<f64>,
}

impl PurePlanSummary {
    /// The plan as the rest of Pit Box handles it: no slots — its content
    /// stays in Pure (METEO§4).
    pub fn as_plan(&self) -> WeatherPlan {
        WeatherPlan {
            id: WeatherPlanId(self.id.clone()),
            name: self.file_stem.clone(),
            description: None,
            origin: PlanOrigin::Pure {
                kind: self.kind,
                file_stem: self.file_stem.clone(),
            },
            content: PlanContent::Fixed(Vec::new()),
            loop_at_end: self.loops,
            proposed_by: None,
        }
    }
}

pub(crate) fn plans_dir(ac_root: &Path) -> std::path::PathBuf {
    ac_root
        .join("extension")
        .join("config-ext")
        .join("PurePlanner")
        .join("Plans")
}

/// Every plan of the three kinds, sorted by kind then name. Absent folders
/// are the normal case (no Pure, or no plan saved): an empty list.
/// `last_used.json`, at the root, is Pure's own scratch copy, not a plan; the
/// session plan Pit Box writes (METEO§4.2) is a build output, not one either.
pub fn list(ac_root: &Path) -> Vec<PurePlanSummary> {
    let root = plans_dir(ac_root);
    let mut plans = Vec::new();
    for kind in [PurePlanKind::Daycycle, PurePlanKind::Timed, PurePlanKind::Stamp] {
        let Ok(entries) = std::fs::read_dir(root.join(kind.folder())) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if kind == PurePlanKind::Stamp && stem == PITBOX_SESSION_PLAN {
                continue;
            }
            match read_summary(&path, kind, stem) {
                Some(summary) => plans.push(summary),
                None => log::warn!("Pure plan {} unreadable — not listed", path.display()),
            }
        }
    }
    plans.sort_by(|a, b| (a.kind as u8, &a.file_stem).cmp(&(b.kind as u8, &b.file_stem)));
    plans
}

/// One plan by its session id, `None` when the id is not a Pure one or the
/// file is gone.
pub fn find(ac_root: &Path, id: &str) -> Option<PurePlanSummary> {
    id.strip_prefix(ID_PREFIX)?;
    list(ac_root).into_iter().find(|p| p.id == id)
}

fn read_summary(path: &Path, kind: PurePlanKind, stem: &str) -> Option<PurePlanSummary> {
    let bytes = std::fs::read(path).ok()?;
    let json: Value = serde_json::from_slice(&bytes).ok()?;
    let segments = json.get("container")?.as_array()?;
    let total_s: f64 = segments
        .iter()
        .filter_map(|s| s.get("data")?.get("duration")?.as_f64())
        .sum();
    let control = json.get("control");
    Some(PurePlanSummary {
        id: format!("{ID_PREFIX}{}/{stem}", kind.folder()),
        kind,
        file_stem: stem.to_string(),
        segments: segments.len(),
        total_min: (total_s / 60.0).round() as u32,
        loops: control
            .and_then(|c| c.get("loop"))
            .and_then(Value::as_bool)
            .unwrap_or(false),
        time_multiplier: control.and_then(|c| c.get("timemulti")).and_then(Value::as_f64),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plan shaped like the real ones: segments with a timestamp, a duration
    /// in seconds and a weather object, the control block beside them.
    fn write_plan(ac: &Path, kind: &str, stem: &str, durations: &[u64], timemulti: f64) {
        let segments: Vec<Value> = durations
            .iter()
            .scan(1_560_610_800u64, |t, d| {
                let segment = serde_json::json!({ "data": {
                    "timestamp": *t, "duration": d, "weather": { "index": 18, "temp_air": 18 }
                }});
                *t += d;
                Some(segment)
            })
            .collect();
        let json = serde_json::json!({
            "container": segments,
            "control": { "type": 3, "loop": false, "timemulti": timemulti },
        });
        let dir = plans_dir(ac).join(kind);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{stem}.json")), json.to_string()).unwrap();
    }

    /// METEO§4.1: name, segment count, total and clock are read; the plan
    /// keeps its kind and file name, which is what `PLAN` needs.
    #[test]
    fn pure_plans_are_summed_up_by_kind_and_name() {
        let ac = crate::testutil::temp_dir("pure-plans");
        assert!(list(&ac).is_empty(), "no Pure folder: nothing, silently");

        write_plan(&ac, "Stamp", "LeMans", &[7200, 3600, 3600, 1800], 17.0);
        write_plan(&ac, "Daycycle", "Sunny", &[86400], 1.0);
        let root = plans_dir(&ac);
        std::fs::write(root.join("last_used.json"), "{}").unwrap();
        std::fs::write(root.join("Stamp").join("broken.json"), "{ not json").unwrap();

        let plans = list(&ac);
        let ids: Vec<&str> = plans.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(
            ids,
            vec!["pure:Daycycle/Sunny", "pure:Stamp/LeMans"],
            "by kind, last_used and the unreadable file left out"
        );
        let le_mans = &plans[1];
        assert_eq!(le_mans.segments, 4);
        assert_eq!(le_mans.total_min, 270, "the sum of the durations: 4 h 30");
        assert_eq!(le_mans.time_multiplier, Some(17.0), "its own clock");
        assert_eq!(
            le_mans.as_plan().origin,
            PlanOrigin::Pure {
                kind: PurePlanKind::Stamp,
                file_stem: "LeMans".into()
            }
        );
        assert_eq!(find(&ac, "pure:Stamp/LeMans").map(|p| p.segments), Some(4));
        assert_eq!(find(&ac, "wp-123"), None, "not a Pure id");
        assert_eq!(find(&ac, "pure:Stamp/Gone"), None, "a file that is gone");
    }
}
