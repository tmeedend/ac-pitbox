//! Lecture du kilométrage Content Manager (§6), source fragile mais riche.
//!
//! On lit le **journal de sessions** de CM (`Profile (Sessions).data` sous
//! `%LOCALAPPDATA%\AcTools Content Manager\Progress\`), un flux de lignes JSON
//! (une par session) avec `CarId`, `TrackId`, `Distance` (en mètres). On somme
//! `Distance` par voiture et par circuit. On évite ainsi le binaire compressé
//! `Profile.data`/`Values.data` (format « Storage » de CM, difficile à parser).
//!
//! Fragilités assumées (§6) : 0 km ≠ « jamais essayé » (resets de CM), d'où la
//! combinaison avec le marqueur propre de l'app.

use std::collections::HashMap;

use serde::Deserialize;

/// Distances cumulées par identifiant (voiture ou base de circuit).
#[derive(Debug, Clone, Default)]
pub struct CmUsage {
    /// Mètres cumulés, clé = `CarId` ou base de `TrackId` (avant le `/` de layout).
    pub distance_m: HashMap<String, f64>,
}

impl CmUsage {
    /// Distance en km pour un id de mod (voiture ou circuit), si connue de CM.
    pub fn km(&self, id: &str) -> Option<f64> {
        self.distance_m.get(id).map(|m| m / 1000.0)
    }
}

#[derive(Deserialize)]
struct Session {
    #[serde(rename = "CarId")]
    car_id: Option<String>,
    #[serde(rename = "TrackId")]
    track_id: Option<String>,
    #[serde(rename = "Distance")]
    distance: Option<f64>,
}

/// Where Content Manager keeps its journal of sessions, in its data folder.
pub fn sessions_path() -> Option<std::path::PathBuf> {
    Some(
        crate::detect::cm_data_dir()?
            .join("Progress")
            .join("Profile (Sessions).data"),
    )
}

/// Reads and sums Content Manager's distances. Empty when the journal is
/// missing or unreadable (CM never used, a data folder not where it usually is).
pub fn read() -> CmUsage {
    sessions_path().map(|p| read_from(&p)).unwrap_or_default()
}

/// [`read`], from a journal at a given place.
pub fn read_from(path: &std::path::Path) -> CmUsage {
    let mut usage = CmUsage::default();
    let Ok(bytes) = std::fs::read(path) else {
        return usage;
    };
    let text = String::from_utf8_lossy(&bytes);
    for obj in json_objects(&text) {
        let Ok(s) = serde_json::from_str::<Session>(obj) else {
            continue;
        };
        let Some(dist) = s.distance else { continue };
        if let Some(car) = s.car_id.filter(|c| !c.is_empty()) {
            *usage.distance_m.entry(car).or_insert(0.0) += dist;
        }
        if let Some(track) = s.track_id.filter(|t| !t.is_empty()) {
            // `TrackId` inclut le layout (`spa/2022`) : on agrège sur la base.
            let base = track.split('/').next().unwrap_or(&track).to_string();
            *usage.distance_m.entry(base).or_insert(0.0) += dist;
        }
    }
    usage
}

/// Extrait les objets JSON `{…}` d'un flux contenant des octets de séparation
/// non-JSON entre les enregistrements. Suit les chaînes et les échappements pour
/// ne pas couper sur une accolade littérale.
fn json_objects(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start = 0usize;
    let mut in_str = false;
    let mut escaped = false;
    for (i, &b) in bytes.iter().enumerate() {
        if in_str {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_str = false;
            }
            continue;
        }
        match b {
            b'"' => in_str = true,
            b'{' => {
                if depth == 0 {
                    start = i;
                }
                depth += 1;
            }
            b'}' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    out.push(&text[start..=i]);
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rule (§6): distances add up by car and by track, a track's layouts
    /// summed on its base id, across the non-JSON bytes between records.
    #[test]
    fn aggregates_sessions() {
        let base = crate::testutil::temp_dir("cm-stats");
        let path = base.join("Profile (Sessions).data");
        let raw = "\u{1}{\"CarId\":\"ks_porsche\",\"TrackId\":\"spa/2022\",\"Distance\":11943.3}\n\u{2}{\"CarId\":\"ks_porsche\",\"TrackId\":\"spa\",\"Distance\":2000.0}\n";
        std::fs::write(&path, raw).unwrap();
        let u = read_from(&path);
        // 11943.3 + 2000 = 13943.3 m ≈ 13.94 km.
        assert!(
            (u.km("ks_porsche").unwrap() - 13.9433).abs() < 1e-3,
            "car: both sessions"
        );
        assert!((u.km("spa").unwrap() - 13.9433).abs() < 1e-3, "track: both layouts");
        assert!(u.km("inconnu").is_none(), "never driven: unknown, not zero");
        assert!(
            read_from(&base.join("missing.data")).distance_m.is_empty(),
            "no journal: nothing"
        );
    }
}
