//! Weather plans of Pit Box (docs/SPEC-meteo.md, METEO§).
//!
//! A plan describes the weather of ONE launch of the game (METEO§1): either
//! explicit slots, or an intent whose slots are drawn just before the launch
//! (METEO§5). This crate holds everything that can be decided without touching
//! the disk:
//!
//! - `condition`: the closed vocabulary, keyed by CSP's `ac.WeatherType`.
//! - `plan`: the persisted entity and the reference a launch holds to it.
//! - `controller`: the seven known CSP weather controllers (METEO§3).
//! - `preset`: the `WeatherId` of a Content Manager Quick Drive preset, the
//!   only channel through which a plan reaches the game (METEO§11.1).
//! - `compile`: which controller plays a plan, and with which settings.
//! - `generate`: the deterministic draw of a generated plan, and its seeds.
//! - `timeline`: the sessions of a launch on the minutes axis.
//! - `laptime`: a lap time simulated on the AI spline, where none was driven.
//! - `pure_plan`: Pit Box's slots as a Pure Planner stamp plan, for pureCtrl.
//! - `live`: real weather through base-live — a setting, not a plan.
//! - `archive`: a past day's real weather at a track, made into a plan (CHAMP§5.5).
//! - `validate`: what will not play as asked, as data rather than sentences.
//! - `run`: what weather a session ran under, told back from what was sent.
//!
//! The application reads the disk and hands a `WeatherContext` in.

pub mod archive;
pub mod compile;
pub mod condition;
pub mod controller;
pub mod generate;
pub mod laptime;
pub mod live;
pub mod plan;
pub mod preset;
pub mod pure_plan;
pub mod run;
pub mod timeline;
pub mod validate;
