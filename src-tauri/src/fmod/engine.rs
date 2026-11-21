//! The thread that owns the FMOD system, and the only one allowed to touch it.
//!
//! `FMOD_Studio_System_Update` has to be called regularly — mixing bookkeeping
//! and the freeing of stopped instances both happen there — so the system needs
//! a thread of its own rather than a call site. The project already has this
//! shape in `music/engine.rs`, and this follows it: one thread, one channel,
//! commands in, nothing shared out. See `docs/SPEC-engine-sound-fmod.md` FMOD§4.3.
//!
//! The FMOD types make that discipline structural rather than a convention:
//! `System` holds raw pointers, so it is not `Send`, and the compiler refuses
//! any attempt to reach it from elsewhere.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Mutex;
use std::time::Duration;

pub use super::drive::HOLD_THROTTLE;
use super::drive::{Showcase, SilenceWatch, Startup, Throttle, SILENCE_WINDOW};
use super::guids::Guid;
pub use super::listener::{Ear, HeadListener, Listener};
use super::params::{self, Roles};
use super::sys::{Attributes3d, Bank, Fmod, Meter, PlaybackState, Reverb, System};

/// How often the system is pumped while idle or playing.
///
/// 20 ms is the cadence lot 0 drove a rev sweep at, and it was smooth to the
/// ear. It also bounds how long a `Stop` waits before being acted on.
pub(super) const TICK: Duration = Duration::from_millis(20);

/// A play taking longer than this is worth a line in the log.
///
/// The ignition key spins while it waits, so nothing looks broken — which is
/// exactly why a slow one goes unnoticed until someone complains about it.
const SLOW_PLAY: Duration = Duration::from_millis(600);

/// How long to wait for an event's samples before playing anyway.
///
/// Sample data is **not** loaded by `LoadBankFile`; without waiting, playback
/// starts on silence and fades in as FMOD streams. A large bank on a cold cache
/// is the slow case, hence seconds rather than milliseconds — but this is a
/// ceiling, not a delay: the wait ends as soon as FMOD says loaded.
const SAMPLE_WAIT: Duration = Duration::from_secs(10);

/// How much of the room to mix in, in decibels.
///
/// The one number here that is a matter of taste rather than of physics, and it
/// wants to stay timid: the engine samples already carry the acoustics of
/// wherever they were recorded, so a room laid generously on top of that gives
/// a bathroom rather than a showroom.
pub const DEFAULT_REVERB_WET_DB: f32 = -14.0;

/// Where the engine event sits: the car's centre, facing -Z — see the comment
/// above its use in `start` for why the tail and not the nose.
const CAR_ATTRIBUTES: Attributes3d = Attributes3d {
    position: [0.0; 3],
    velocity: [0.0; 3],
    forward: [0.0, 0.0, -1.0],
    up: [0.0, 1.0, 0.0],
};

/// What the caller wants played. Everything here is resolved **before** the
/// message is sent, by pure code that needs no DLL — the thread does no lookup.
#[derive(Debug, Clone)]
pub struct PlayRequest {
    /// The Assetto Corsa install, source of the DLLs and of the master bank.
    pub ac_root: PathBuf,
    /// The `.bank` to load — in the library for a mod, in the game for stock.
    pub bank: PathBuf,
    pub guid: Guid,
    pub event_path: String,
    pub rev: f32,
    pub throttle: f32,
    /// Top of this car's rev range. Not decoration: the showcase routine needs
    /// it to know what "a good blip" means on *this* engine — the same 5000 rpm
    /// is the redline of a diesel van and half throttle on a Ferrari.
    pub rev_ceiling: f32,
    /// How much room to mix in. Carried per play rather than fixed at build
    /// time so that a dosage can be compared by ear without a rebuild — and so
    /// that it can become a setting later without moving anything.
    pub reverb_wet_db: f32,
    /// `event:/cars/<id>/limiter`, when the car has one. AC keeps the limiter
    /// out of the engine event entirely — it is its own sound, and the reason a
    /// rev-out is instantly recognisable.
    pub limiter_guid: Option<Guid>,
    /// Where that sound belongs, from the car's own physics. `None` means the
    /// limiter stays silent rather than being guessed at.
    pub limiter_rev: Option<f32>,
    /// `event:/cars/<id>/ign_ext` or `ign_int`, when the car has one — CSP
    /// builds do, Kunos cars do not. Its presence is what turns the audition
    /// into a **start** rather than an engine already running (FMOD§6sexies).
    pub ignition_guid: Option<Guid>,
    /// Where the engine settles once it has caught. Also the speed the slider
    /// starts at, so the two cannot disagree.
    pub idle_rev: f32,
    /// The engine event of the other view, played when the one asked for
    /// cannot be (see [`open_engine`]). `None`, or the same event, when the
    /// bank has a single engine event.
    pub other_view: Option<SwitchRequest>,
}

/// The other view of the engine already playing: same bank, another event.
#[derive(Debug, Clone)]
pub struct SwitchRequest {
    pub guid: Guid,
    pub event_path: String,
}

/// What actually happened, so the interface can show it and the caller can fall
/// back to the in-house decoder when it did not work.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayReport {
    pub event_path: String,
    /// Name and range of the rev parameter, when one was recognised. This is
    /// what the slider of FMOD§4.4 binds to — never a hardcoded range.
    pub rev_param: Option<String>,
    pub rev_min: Option<f32>,
    pub rev_max: Option<f32>,
    pub throttle_param: Option<String>,
}

impl PlayReport {
    fn new(event_path: String, roles: &Roles) -> Self {
        PlayReport {
            event_path,
            rev_param: roles.rev.as_ref().map(|p| p.name.clone()),
            rev_min: roles.rev.as_ref().map(|p| p.min),
            rev_max: roles.rev.as_ref().map(|p| p.max),
            throttle_param: roles.throttle.as_ref().map(|p| p.name.clone()),
        }
    }
}

pub enum Command {
    Play(PlayRequest, Sender<Result<PlayReport, String>>),
    SetRev(f32),
    /// The pointer took hold of the rev slider, or let go of it (FMOD§6septies).
    Pedal(bool),
    SetListener(Ear),
    /// Swap the engine event under the running audition, exterior for
    /// interior or back (FMOD§6octies).
    SwitchEvent(SwitchRequest, Sender<Result<PlayReport, String>>),
    /// Start or stop the "showing off the engine" routine (FMOD§6bis).
    Showcase(bool),
    Stop,
}

/// Managed as Tauri state. The `Mutex` guarantees `Sync` without depending on
/// which std version made `Sender` `Sync` — same reasoning as the music engine.
pub struct FmodEngineHandle(Mutex<Sender<Command>>);

impl FmodEngineHandle {
    fn send(&self, cmd: Command) {
        if let Ok(tx) = self.0.lock() {
            // The thread only exits when the channel closes, which only happens
            // as the app shuts down.
            let _ = tx.send(cmd);
        }
    }

    /// Starts playback and waits for the verdict.
    ///
    /// Blocking on purpose: the caller has to know whether the native path
    /// worked in order to fall back to the WAV decoder (FMOD§4.1), and the answer
    /// costs a bank load, not a user-visible wait.
    pub fn play(&self, request: PlayRequest) -> Result<PlayReport, String> {
        let (tx, rx) = mpsc::channel();
        self.send(Command::Play(request, tx));
        rx.recv().map_err(|_| "the FMOD thread is gone".to_string())?
    }

    pub fn set_rev(&self, value: f32) {
        self.send(Command::SetRev(value));
    }

    /// Holding the mouse button down on the rev slider is holding the pedal
    /// down; letting go is lifting off.
    pub fn set_pedal(&self, down: bool) {
        self.send(Command::Pedal(down));
    }

    /// Moves the ear. Sent without waiting: this follows a camera being
    /// dragged, so it must never make the drag stutter.
    pub fn set_listener(&self, ear: impl Into<Ear>) {
        self.send(Command::SetListener(ear.into()));
    }

    /// Plays the other view of the engine under way, and waits for the
    /// verdict. An error leaves the audition as it was: still playing, on the
    /// event it had.
    pub fn switch_event(&self, request: SwitchRequest) -> Result<PlayReport, String> {
        let (tx, rx) = mpsc::channel();
        self.send(Command::SwitchEvent(request, tx));
        rx.recv().map_err(|_| "the FMOD thread is gone".to_string())?
    }

    pub fn set_showcase(&self, on: bool) {
        self.send(Command::Showcase(on));
    }

    pub fn stop(&self) {
        self.send(Command::Stop);
    }
}

/// Told the path of an engine event that plays in silence (see
/// [`SilenceWatch`]), so that the interface can say so. A closure rather than
/// an `AppHandle`: a domain module importing Tauri's emitter makes the test
/// binary unrunnable (CLAUDE.md), so the façade does the emitting.
pub type SilenceSink = Box<dyn Fn(&str) + Send>;

/// Starts the thread. Nothing is loaded yet: the DLLs are only touched on the
/// first `Play`, so an install without Assetto Corsa never pays for this.
pub fn spawn(on_silent: SilenceSink) -> FmodEngineHandle {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || run(rx, on_silent));
    FmodEngineHandle(Mutex::new(tx))
}

/// What is loaded right now. Rebuilt when the game path changes, which in
/// practice means "never, after the first play".
struct Loaded {
    ac_root: PathBuf,
    system: System,
    /// The car bank currently loaded, if any. Exactly one at a time: two sound
    /// mods for the same car declare the **same event GUIDs**, so leaving the
    /// previous one loaded would make `GetEventByID` return the wrong bank's
    /// event — and it would look like the mod simply sounds identical.
    bank: Option<(PathBuf, Bank)>,
    /// `None` when the room could not be installed — the engine then plays dry,
    /// which is worse but perfectly usable.
    reverb: Option<Reverb>,
    /// What leaves for the sound card, read to catch an engine that plays in
    /// silence. `None` when it could not be installed: nothing is then said
    /// about silence either way.
    meter: Option<Meter>,
}

struct Playing {
    instance: super::sys::EventInstance,
    /// The engine event `instance` plays, so that switching to the view
    /// already playing is a no-op rather than a restart.
    guid: Guid,
    /// Its path, for what the log says about it.
    event_path: String,
    roles: Roles,
    /// The limiter, ready to be struck. Its description is kept rather than an
    /// instance: it only exists while the engine is actually against the stop.
    limiter: Option<Limiter>,
    rev_ceiling: f32,
    /// The engine speed the manual slider last asked for. The showcase borrows
    /// the engine while it runs and hands it back to this on the way out.
    manual_rev: f32,
    /// The throttle the slider's direction implies, while the showcase is not
    /// the one driving.
    throttle: Throttle,
    /// The start sequence, while it runs. `None` for a car with no ignition
    /// event, and from the moment the engine has settled.
    startup: Option<Startup>,
    /// The starter itself, kept like the limiter is: a description ready to be
    /// struck, and an instance only while it sounds.
    ignition: Option<Ignition>,
    showcase: Option<Showcase>,
    /// Listens to the output for the first seconds of this event.
    silence: SilenceWatch,
}

/// The ignition event, and the instance of it that is turning right now.
struct Ignition {
    description: super::sys::EventDesc,
    instance: Option<super::sys::EventInstance>,
}

/// The limiter event, and the speed at which it belongs.
struct Limiter {
    description: super::sys::EventDesc,
    at_rev: f32,
    /// Playing right now. Started when the engine reaches the stop, stopped
    /// when it leaves — the same thing the game does.
    instance: Option<super::sys::EventInstance>,
    roles: Roles,
}

/// How far below the limit the sound still belongs.
///
/// Not zero: an engine held against its limiter oscillates around it rather
/// than sitting exactly on it, and a threshold with no width would make the
/// sound stutter on and off across that oscillation.
pub(super) const LIMITER_MARGIN: f32 = 60.0;

fn run(rx: Receiver<Command>, on_silent: SilenceSink) {
    let mut loaded: Option<Loaded> = None;
    let mut playing: Option<Playing> = None;
    // Kept across plays: moving the camera, switching sound mod and listening
    // again should not silently put the ear back in front of the car.
    let mut listener = Ear::default();

    loop {
        match rx.recv_timeout(TICK) {
            Ok(Command::Play(request, reply)) => {
                let _ = reply.send(play(&mut loaded, &mut playing, request, listener));
            }
            Ok(Command::SetRev(value)) => {
                if let Some(p) = &mut playing {
                    // The direction of the move is the throttle: read it before
                    // `manual_rev` is overwritten, or there is nothing to
                    // compare against (FMOD§6quater).
                    p.throttle.slider_moved(p.manual_rev, value);
                    p.manual_rev = value;
                    // Touching the slider is a takeover: the starter falls
                    // silent rather than turning under an engine the user has
                    // already revved, and the routine stops rather than
                    // fighting the hand that moved it.
                    p.end_startup(&loaded);
                    p.end_showcase();
                }
                set_role(&loaded, &playing, |roles| roles.rev.as_ref(), value);
            }
            Ok(Command::Pedal(down)) => {
                if let Some(p) = &mut playing {
                    // Taking the slider in hand is a takeover, exactly like
                    // moving it: the starter and the showcase both let go.
                    p.end_startup(&loaded);
                    p.end_showcase();
                    // After `take_over`, which clears the pedal it just set.
                    p.throttle.pedal_set(down);
                }
            }
            Ok(Command::SetListener(next)) => {
                listener = next;
                if let Some(l) = &loaded {
                    if let Err(e) = l.system.set_listener(&listener.attributes()) {
                        log::warn!("fmod: could not move the listener: {e}");
                    }
                }
            }
            Ok(Command::Showcase(on)) => set_showcase(&loaded, &mut playing, on),
            Ok(Command::SwitchEvent(request, reply)) => {
                let _ = reply.send(switch(&loaded, &mut playing, &request, &listener));
            }
            Ok(Command::Stop) => stop_current(&loaded, &mut playing),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }

        if let Some(p) = &mut playing {
            advance(&loaded, p);
        }

        // Every tick, whether or not anything is playing: this is where FMOD
        // mixes and where a stopped instance is actually freed.
        if let Some(l) = &loaded {
            if let Err(e) = l.system.update() {
                log::warn!("fmod: update failed: {e}");
            }
            if let (Some(meter), Some(p)) = (l.meter, &mut playing) {
                if watch_silence(l, meter, p) {
                    on_silent(&p.event_path);
                }
            }
        }
    }

    // Dropping the system releases banks and instances with it.
    stop_current(&loaded, &mut playing);
}

/// `Play`: whatever plays stops, and the new audition starts.
fn play(
    loaded: &mut Option<Loaded>,
    playing: &mut Option<Playing>,
    request: PlayRequest,
    listener: Ear,
) -> Result<PlayReport, String> {
    stop_current(loaded, playing);
    let outcome = start(loaded, playing, request, listener);
    if let Err(e) = &outcome {
        // Not an error the user sees: it is the switch to the in-house decoder
        // (FMOD§4.2). But an install packaged as an .exe has no console, so
        // without this line a bug report carries nothing at all.
        log::warn!("fmod: native audition unavailable, falling back to the decoder: {e}");
    }
    outcome
}

/// `SwitchEvent`: the other view under the audition under way.
fn switch(
    loaded: &Option<Loaded>,
    playing: &mut Option<Playing>,
    request: &SwitchRequest,
    listener: &Ear,
) -> Result<PlayReport, String> {
    let outcome = match (loaded, playing) {
        (Some(l), Some(p)) => switch_event(l, p, request, listener),
        _ => Err("nothing is playing".to_string()),
    };
    if let Err(e) = &outcome {
        log::warn!("fmod: could not switch to {}: {e}", request.event_path);
    }
    outcome
}

impl Playing {
    /// Ends the start sequence, if one runs, with the starter falling silent.
    fn end_startup(&mut self, loaded: &Option<Loaded>) {
        if self.startup.take().is_some() {
            if let Some(l) = loaded {
                drive_starter(l, &mut self.ignition, false);
            }
        }
    }

    /// Ends the showcase, if it runs, and takes the throttle back from it.
    fn end_showcase(&mut self) {
        if self.showcase.take().is_some() {
            self.throttle.take_over();
        }
    }
}

/// Starts or stops the showcase (FMOD§6bis). A start under way gives way to it.
fn set_showcase(loaded: &Option<Loaded>, playing: &mut Option<Playing>, on: bool) {
    let Some(p) = playing else { return };
    p.end_startup(loaded);
    p.showcase = on.then(|| Showcase::new(p.manual_rev, p.rev_ceiling, p.limiter.as_ref().map(|l| l.at_rev)));
    if !on {
        // Hand the engine back to the slider where it left it, rather than
        // wherever the last blip happened to stop. The throttle goes back to
        // its resting value the same way — the next tick is what actually
        // sends it.
        p.throttle.take_over();
        let manual = p.manual_rev;
        set_role(loaded, playing, |r| r.rev.as_ref(), manual);
    }
}

/// One tick of whoever drives the engine right now.
///
/// The showcase advances here, which is why it lives on this thread and not in
/// the interface: a blip is a couple of hundred milliseconds of rising engine
/// speed, sampled every 20 ms.
fn advance(loaded: &Option<Loaded>, p: &mut Playing) {
    // The start owns the engine while it runs — before the showcase and before
    // the slider's throttle, both of which would be arguing with it about the
    // same two parameters.
    if let Some(startup) = &mut p.startup {
        let step = startup.tick(TICK);
        if step.done {
            p.startup = None;
            p.manual_rev = step.rev;
            // Hand back where the engine actually is, not where the slider was
            // told it would be.
            p.throttle.take_over();
        }
        if let Some(l) = loaded {
            drive_starter(l, &mut p.ignition, step.starter);
            drive_instance(l, p, Some(step.rev), Some(step.throttle));
        }
    } else if let Some(showcase) = &mut p.showcase {
        let (rev, throttle) = showcase.tick(TICK);
        if let Some(l) = loaded {
            drive_limiter(l, &mut p.limiter, rev);
            drive_instance(l, p, Some(rev), Some(throttle));
        }
    // Nobody is showing off: the throttle follows the slider's own direction,
    // which is the only thing that tells accelerating from lifting off at a
    // given engine speed (FMOD§6quater).
    } else if let Some(throttle) = p.throttle.tick(TICK) {
        if let Some(l) = loaded {
            drive_instance(l, p, None, Some(throttle));
        }
    }
}

/// Hands an engine speed, a throttle or both to the playing engine event,
/// each clamped to its parameter's range. An event without the parameter is
/// left alone.
fn drive_instance(l: &Loaded, p: &Playing, rev: Option<f32>, throttle: Option<f32>) {
    if let (Some(value), Some(param)) = (rev, p.roles.rev.as_ref()) {
        let _ = l
            .system
            .set_parameter(p.instance, &param.name, value.clamp(param.min, param.max));
    }
    if let (Some(value), Some(param)) = (throttle, p.roles.throttle.as_ref()) {
        let _ = l
            .system
            .set_parameter(p.instance, &param.name, value.clamp(param.min, param.max));
    }
}

fn start(
    loaded: &mut Option<Loaded>,
    playing: &mut Option<Playing>,
    request: PlayRequest,
    listener: Ear,
) -> Result<PlayReport, String> {
    let began = std::time::Instant::now();

    // Rebuild the system if the game path changed under us (a settings edit).
    if loaded.as_ref().is_some_and(|l| l.ac_root != request.ac_root) {
        *loaded = None;
    }

    if loaded.is_none() {
        *loaded = Some(Loaded::build(&request.ac_root, request.reverb_wet_db)?);
    }

    let l = loaded.as_mut().expect("just built");

    // A system built earlier keeps the room it was given; honour the dosage the
    // caller is asking for now.
    if let Some(reverb) = l.reverb {
        if let Err(e) = l.system.set_reverb_wet(reverb, request.reverb_wet_db) {
            log::warn!("fmod: could not set the room level: {e}");
        }
    }

    l.use_bank(&request.bank)?;
    let bank_ready = began.elapsed();

    let limiter = prepare_limiter(l, request.limiter_guid, request.limiter_rev);

    let ignition = request.ignition_guid.and_then(|guid| prepare_ignition(l, guid));
    // A car that has one starts **at rest**: the first mixed block must be a
    // stopped engine, not an idling one, or the start is heard over a running
    // motor (FMOD§6sexies).
    let startup = ignition.is_some().then(|| Startup::new(request.idle_rev));
    let (first_rev, first_throttle) = match &startup {
        Some(_) => (0.0, 0.0),
        None => (request.rev, request.throttle),
    };

    let (event_path, guid, instance, roles) = open_first_engine(l, &request, first_rev, first_throttle, &listener)?;

    // **A slow play is felt as a frozen key, so it has to leave a trace.**
    // The interesting case is the *second* audition of the same mod, where
    // nothing should need loading at all — and where the breakdown says which
    // of the two phases is actually paying. Warn rather than info: the file
    // log is at Warn, so an info line would be written nowhere on a packaged
    // install, which is precisely where the report comes from.
    let total = began.elapsed();
    if total >= SLOW_PLAY {
        log::warn!(
            "fmod: {} took {:?} to play (bank {:?}, samples and start {:?})",
            event_path,
            total,
            bank_ready,
            total - bank_ready,
        );
    }

    let report = PlayReport::new(event_path.clone(), &roles);
    *playing = Some(Playing {
        instance,
        guid,
        event_path,
        roles,
        limiter,
        rev_ceiling: request.rev_ceiling,
        manual_rev: request.rev,
        throttle: Throttle::new(),
        startup,
        ignition,
        showcase: None,
        silence: SilenceWatch::default(),
    });
    Ok(report)
}

impl Loaded {
    /// Loads the game's DLLs, builds the system and its master bank, and puts
    /// the room and the output meter on the master bus.
    fn build(ac_root: &std::path::Path, reverb_wet_db: f32) -> Result<Loaded, String> {
        let fmod = Fmod::load(ac_root).map_err(|e| e.to_string())?;
        let system = System::new(fmod).map_err(|e| e.to_string())?;
        // The master bank carries the buses every car event routes into, so it
        // goes first. Missing or refused, it is not fatal on its own — say so
        // and let the car bank decide.
        let master = ac_root.join("content").join("sfx").join("common.bank");
        if let Err(e) = system.load_bank(&master) {
            log::warn!("fmod: master bank {} not loaded: {e}", master.display());
        }
        // A room, once, for the life of the system. Best effort on purpose: a
        // dry engine is worth playing, a silent one is not.
        let master_bus = super::guids::master_bus(ac_root);
        if master_bus.is_none() {
            log::warn!("fmod: master bus not found in GUIDs.txt, playing dry and unmetered");
        }
        let reverb = master_bus.and_then(|bus| {
            system
                .install_room_reverb(&bus, reverb_wet_db)
                .map_err(|e| log::warn!("fmod: no room reverb, playing dry: {e}"))
                .ok()
        });
        // Best effort too: without it a silent engine goes unremarked, which
        // is how things were before, not a reason to refuse to play.
        let meter = master_bus.and_then(|bus| {
            system
                .install_output_meter(&bus)
                .map_err(|e| log::warn!("fmod: no output meter, silence will go unreported: {e}"))
                .ok()
        });
        Ok(Loaded {
            ac_root: ac_root.to_path_buf(),
            system,
            bank: None,
            reverb,
            meter,
        })
    }

    /// Makes `bank_path` the one car bank loaded, unloading the previous one.
    fn use_bank(&mut self, bank_path: &std::path::Path) -> Result<(), String> {
        // Swap the car bank only when it actually changes: reloading a 30 MB bank
        // to play the same mod again would be pure waste.
        let already = self.bank.as_ref().is_some_and(|(path, _)| path == bank_path);
        if !already {
            if let Some((_, previous)) = self.bank.take() {
                if let Err(e) = self.system.unload_bank(previous) {
                    log::warn!("fmod: could not unload the previous bank: {e}");
                }
            }
            let bank = self.system.load_bank(bank_path).map_err(|e| e.to_string())?;
            self.bank = Some((bank_path.to_path_buf(), bank));
        }
        Ok(())
    }
}

/// The limiter event, loaded and ready to be struck, when the car has one
/// and states where it belongs. Best effort throughout: a car without one, or
/// whose limiter event will not load, simply revs out quietly.
fn prepare_limiter(l: &Loaded, guid: Option<Guid>, at_rev: Option<f32>) -> Option<Limiter> {
    match (guid, at_rev) {
        (Some(guid), Some(at_rev)) => match l.system.event(&guid) {
            Ok(description) => {
                let _ = l.system.load_sample_data(description);
                let roles = l
                    .system
                    .parameters(description)
                    .map(|found| params::classify(&found))
                    .unwrap_or_default();
                Some(Limiter {
                    description,
                    at_rev,
                    instance: None,
                    roles,
                })
            }
            Err(e) => {
                log::warn!("fmod: no limiter event, revving out silently: {e}");
                None
            }
        },
        _ => None,
    }
}

/// The starter, loaded but silent — same treatment as the limiter, and best
/// effort for the same reason: a car whose ignition event will not load is a
/// car that starts already running, which is what every Kunos car does.
fn prepare_ignition(l: &Loaded, guid: Guid) -> Option<Ignition> {
    match l.system.event(&guid) {
        Ok(description) => {
            let _ = l.system.load_sample_data(description);
            Some(Ignition {
                description,
                instance: None,
            })
        }
        Err(e) => {
            log::warn!("fmod: no ignition event, starting already running: {e}");
            None
        }
    }
}

/// The first engine event of the request that plays: its path, GUID, the
/// instance and its parameter roles.
fn open_first_engine(
    l: &Loaded,
    request: &PlayRequest,
    rev: f32,
    throttle: f32,
    ear: &Ear,
) -> Result<(String, Guid, super::sys::EventInstance, Roles), String> {
    // The requested view first, then the other one. A view that fails is not
    // the end of the native path when the other view plays: measured on
    // `peugeot_504`, whose `engine_ext` dies on start while `engine_int` plays
    // normally — an engine heard from the seat beats one decoded from a sample.
    let mut failures = Vec::new();
    let mut opened = None;
    for (event_path, guid) in engine_candidates(request) {
        match open_engine(l, guid, event_path, rev, throttle, ear) {
            Ok((instance, roles)) => {
                opened = Some((event_path.to_string(), guid, instance, roles));
                break;
            }
            Err(e) => failures.push(format!("{event_path}: {e}")),
        }
    }
    let Some(opened) = opened else {
        return Err(failures.join("; "));
    };
    let event_path = &opened.0;
    if !failures.is_empty() {
        log::warn!(
            "fmod: playing {event_path} instead of the view asked for — {}",
            failures.join("; ")
        );
    }
    Ok(opened)
}

/// The engine events to try, in order: the one asked for, then the other
/// view when it is a different event. A bank with a single engine event
/// answers both views with it, and trying it twice would only fail twice.
fn engine_candidates(request: &PlayRequest) -> Vec<(&str, Guid)> {
    let mut out = vec![(request.event_path.as_str(), request.guid)];
    if let Some(other) = request.other_view.as_ref().filter(|o| o.guid != request.guid) {
        out.push((other.event_path.as_str(), other.guid));
    }
    out
}

/// Opens one engine event and sets it going: description, parameters,
/// samples, instance, start — then checks it survived its first updates.
///
/// "Started without error" and "playing" are different claims. An event
/// routed into a bus the game's master bank does not have is accepted by
/// `Start`, then destroyed a couple of updates later: its handle turns invalid and
/// nothing is ever heard. Measured on `peugeot_504`, whose bank declares
/// `bus:/CARS` and `vca:/Engine EXT`, absent from the game's `GUIDs.txt` — and
/// before this check the audition reported success over total silence.
fn open_engine(
    l: &Loaded,
    guid: Guid,
    event_path: &str,
    rev: f32,
    throttle: f32,
    ear: &Ear,
) -> Result<(super::sys::EventInstance, Roles), String> {
    let desc = l.system.event(&guid).map_err(|e| e.to_string())?;
    let parameters = l.system.parameters(desc).map_err(|e| e.to_string())?;
    let roles = params::classify(&parameters);
    load_samples(l, desc, event_path)?;
    let instance = l.system.create_instance(desc).map_err(|e| e.to_string())?;
    launch(l, instance, &roles, rev, throttle, ear)?;

    // Pumped until it leaves `Starting`, which is where the verdict is: the
    // `peugeot_504` exterior still reads `Starting` after one update and is
    // gone after the second, 20 ms later.
    for _ in 0..START_SETTLE_TICKS {
        let _ = l.system.update();
        let state = l.system.playback_state(instance).map_err(|e| e.to_string());
        if let Some(why) = dead_after_start(&state) {
            // Usually already gone; releasing a dead handle only returns an error.
            let _ = l.system.release_instance(instance);
            return Err(why);
        }
        if !matches!(state, Ok(PlaybackState::Starting)) {
            break;
        }
        std::thread::sleep(TICK);
    }
    Ok((instance, roles))
}

/// How many updates an instance gets to leave `Starting` before it is kept
/// as it is: a quarter of a second, ten times what the measured case needs.
/// An instance still starting by then is given the benefit of the doubt.
const START_SETTLE_TICKS: usize = 12;

/// Reads the state of an instance in the updates after `Start`: `Some(reason)`
/// when it is gone, `None` when it can be kept.
///
/// An unreadable state is a dead instance: the only way to get one right after
/// a successful `Start` is a handle FMOD has already destroyed
/// (`FMOD_ERR_INVALID_HANDLE`). A *stopped* one is just as silent — an engine
/// is a loop, it does not stop by itself.
fn dead_after_start(state: &Result<PlaybackState, String>) -> Option<String> {
    match state {
        Ok(PlaybackState::Playing | PlaybackState::Starting | PlaybackState::Sustaining) => None,
        Ok(PlaybackState::Unknown(_)) => None,
        Ok(stopped @ (PlaybackState::Stopped | PlaybackState::Stopping)) => {
            Some(format!("stopped as soon as it started ({stopped:?})"))
        }
        Err(e) => Some(format!(
            "destroyed as soon as it started ({e}) — its bus is probably missing from the game's master bank"
        )),
    }
}

/// Sets an engine instance going: its engine speed and throttle, where the car
/// and the ear are, then `start`. Shared by a fresh play and by a view switch,
/// which must open a new instance exactly the same way. On failure the instance
/// is released, so the caller has nothing to clean up.
fn launch(
    l: &Loaded,
    instance: super::sys::EventInstance,
    roles: &Roles,
    rev: f32,
    throttle: f32,
    ear: &Ear,
) -> Result<(), String> {
    // Set both before starting, so the very first mixed block is already at the
    // requested engine speed rather than sliding up to it.
    if let Some(p) = &roles.throttle {
        let _ = l.system.set_parameter(instance, &p.name, throttle.clamp(p.min, p.max));
    }
    if let Some(p) = &roles.rev {
        let _ = l.system.set_parameter(instance, &p.name, rev.clamp(p.min, p.max));
    }

    // The car sits at the origin; the ear goes where the caller last put it.
    // Both are needed before `start`, or the first mixed block is computed with
    // the event at the default position.
    //
    // **The event faces -Z, the car's tail, and that is deliberate.** The model
    // itself faces +Z — measured, not assumed: in `ford_gt40.kn5` the
    // `SUSP_FRONT_*` nodes sit at z = +1.08 to +1.36 and `SUSP_REAR_*` at
    // z = -1.31, and the converter applies no change of frame at all (see the
    // header of `kn5-gltf/src/geometry.rs`). Pointing the event at +Z along
    // with the geometry therefore *looks* right and sounds backwards: standing
    // at the bonnet gives you the exhaust.
    //
    // So `Event Cone Angle` = 0 is the **tail** in AC's banks, not the nose.
    // Which end of that is responsible — the game passing the car's backward
    // vector, or the sound designers authoring the cone from the exhaust — is
    // not something this side can tell, and it does not change what to do.
    // Only the ear could catch it: the cone readings are symmetric about the
    // axis, so 0-at-the-nose and 0-at-the-tail measure identically.
    if let Err(e) = l.system.set_instance_3d(instance, &CAR_ATTRIBUTES) {
        log::warn!("fmod: could not place the event in space: {e}");
    }
    if let Err(e) = l.system.set_listener(&ear.attributes()) {
        log::warn!("fmod: could not place the listener: {e}");
    }
    if let Err(e) = l.system.start(instance) {
        let _ = l.system.release_instance(instance);
        return Err(e.to_string());
    }
    Ok(())
}

/// Swaps the engine event under a running audition (FMOD§6octies).
///
/// **No restart**, and that is the point: the two views live in the same bank,
/// so the new instance starts at the engine speed and throttle the old one was
/// at, and the starter does not turn again. The old instance goes only once the
/// new one has started, so the switch never drops to silence.
fn switch_event(l: &Loaded, p: &mut Playing, request: &SwitchRequest, ear: &Ear) -> Result<PlayReport, String> {
    // A bank with a single engine event answers both views with it: nothing
    // to switch, and a new instance would only restart the same sound.
    if request.guid == p.guid {
        return Ok(PlayReport::new(request.event_path.clone(), &p.roles));
    }
    // Where the engine is now. While the start runs, the next tick sets both
    // anyway; afterwards the slider's speed and the smoothed throttle are
    // exactly what the old instance was last given.
    let rev = if p.startup.is_some() { 0.0 } else { p.manual_rev };
    // A view that dies on start fails the switch here, and the old one plays
    // on: switching `peugeot_504` to its exterior used to leave silence.
    let (instance, roles) = open_engine(l, request.guid, &request.event_path, rev, p.throttle.current, ear)?;

    let previous = std::mem::replace(&mut p.instance, instance);
    p.guid = request.guid;
    p.event_path = request.event_path.clone();
    p.roles = roles;
    p.silence = SilenceWatch::default();
    let _ = l.system.stop(previous);
    if let Err(e) = l.system.release_instance(previous) {
        log::warn!("fmod: releasing the previous view failed: {e}");
    }
    Ok(PlayReport::new(request.event_path.clone(), &p.roles))
}

/// One reading of the output meter, and the log line when the engine event
/// turns out to be silent (see [`SilenceWatch`]). True on that one tick.
fn watch_silence(l: &Loaded, meter: Meter, p: &mut Playing) -> bool {
    let peak = match l.system.output_peak(meter) {
        Ok(peak) => peak,
        Err(e) => {
            log::warn!("fmod: output meter unreadable, silence will go unreported: {e}");
            p.silence.done = true;
            return false;
        }
    };
    if let Some(loudest) = p.silence.observe(TICK, peak) {
        log::warn!(
            "fmod: {} plays but nothing reached the output in {:?} (peak {loudest:.5}): the bank's engine event is silent",
            p.event_path,
            SILENCE_WINDOW,
        );
        return true;
    }
    false
}

/// Loads an event's samples and waits for them, up to `SAMPLE_WAIT`.
///
/// Samples are not implicit in the bank load; without this the first few
/// hundred milliseconds are silent. Past the deadline the event plays anyway,
/// and the log says so.
fn load_samples(l: &Loaded, desc: super::sys::EventDesc, event_path: &str) -> Result<(), String> {
    l.system.load_sample_data(desc).map_err(|e| e.to_string())?;
    let deadline = std::time::Instant::now() + SAMPLE_WAIT;
    loop {
        if l.system.samples_loaded(desc).map_err(|e| e.to_string())? {
            return Ok(());
        }
        if std::time::Instant::now() >= deadline {
            // Giving up has to say what it gave up on: a state that never
            // becomes the one being waited for is indistinguishable, from the
            // outside, from a bank that is genuinely slow to load.
            log::warn!(
                "fmod: samples for {} still not loaded after {:?}, state {:?} — playing anyway",
                event_path,
                SAMPLE_WAIT,
                l.system.sample_loading_state(desc),
            );
            return Ok(());
        }
        let _ = l.system.update();
        std::thread::sleep(TICK);
    }
}

/// Applies a value to whichever role the selector picks, clamped to the range
/// the event declared. Silently does nothing when nothing is playing, or when
/// this event has no such parameter — an event with no rev parameter still
/// plays, it just cannot be revved (FMOD§2.4).
fn set_role(
    loaded: &Option<Loaded>,
    playing: &Option<Playing>,
    select: impl Fn(&Roles) -> Option<&params::ParamInfo>,
    value: f32,
) {
    let (Some(l), Some(p)) = (loaded, playing) else { return };
    let Some(param) = select(&p.roles) else { return };
    if let Err(e) = l
        .system
        .set_parameter(p.instance, &param.name, value.clamp(param.min, param.max))
    {
        log::warn!("fmod: could not set {}: {e}", param.name);
    }
}

/// Turns the starter on and off, creating its instance on the way in and
/// releasing it on the way out.
///
/// Nothing here is fatal: a car whose ignition event refuses to play simply
/// starts quietly, exactly as a car without one does.
fn drive_starter(l: &Loaded, ignition: &mut Option<Ignition>, wanted: bool) {
    let Some(ignition) = ignition else { return };
    match (wanted, ignition.instance) {
        (true, None) => match l.system.create_instance(ignition.description) {
            Ok(instance) => {
                if let Err(e) = l.system.start(instance) {
                    log::warn!("fmod: the starter would not play: {e}");
                    let _ = l.system.release_instance(instance);
                } else {
                    ignition.instance = Some(instance);
                }
            }
            Err(e) => log::warn!("fmod: no starter instance: {e}"),
        },
        (false, Some(instance)) => {
            let _ = l.system.stop(instance);
            let _ = l.system.release_instance(instance);
            ignition.instance = None;
        }
        _ => {}
    }
}

/// Strikes the limiter when the engine reaches its stop, and lets it go when
/// it leaves.
///
/// Started and released rather than left running paused: a limiter is a short
/// looping event, and one lingering across a whole idle would be worse than
/// none at all.
fn drive_limiter(loaded: &Loaded, limiter: &mut Option<Limiter>, rev: f32) {
    let Some(limiter) = limiter else { return };
    let against_the_stop = rev >= limiter.at_rev - LIMITER_MARGIN;

    match (against_the_stop, limiter.instance) {
        (true, None) => match loaded.system.create_instance(limiter.description) {
            Ok(instance) => {
                // Some limiter events are themselves driven by engine speed.
                if let Some(p) = &limiter.roles.rev {
                    let _ = loaded.system.set_parameter(instance, &p.name, rev.clamp(p.min, p.max));
                }
                if let Some(p) = &limiter.roles.throttle {
                    let _ = loaded.system.set_parameter(instance, &p.name, p.max);
                }
                if let Err(e) = loaded.system.start(instance) {
                    log::warn!("fmod: limiter would not start: {e}");
                    let _ = loaded.system.release_instance(instance);
                } else {
                    limiter.instance = Some(instance);
                }
            }
            Err(e) => log::warn!("fmod: could not instance the limiter: {e}"),
        },
        (true, Some(instance)) => {
            if let Some(p) = &limiter.roles.rev {
                let _ = loaded.system.set_parameter(instance, &p.name, rev.clamp(p.min, p.max));
            }
        }
        (false, Some(instance)) => {
            let _ = loaded.system.stop(instance);
            let _ = loaded.system.release_instance(instance);
            limiter.instance = None;
        }
        (false, None) => {}
    }
}

fn stop_current(loaded: &Option<Loaded>, playing: &mut Option<Playing>) {
    let (Some(l), Some(p)) = (loaded, playing.take()) else {
        *playing = None;
        return;
    };
    // Immediate rather than fading out: this is an audition the user just
    // dismissed, and a tail would play over whatever they clicked next.
    if let Some(limiter) = &p.limiter {
        if let Some(instance) = limiter.instance {
            let _ = l.system.stop(instance);
            let _ = l.system.release_instance(instance);
        }
    }
    if let Some(ignition) = &p.ignition {
        if let Some(instance) = ignition.instance {
            let _ = l.system.stop(instance);
            let _ = l.system.release_instance(instance);
        }
    }
    if let Err(e) = l.system.stop(p.instance) {
        log::warn!("fmod: stop failed: {e}");
    }
    let _ = l.system.update();
    if let Err(e) = l.system.release_instance(p.instance) {
        log::warn!("fmod: releasing the instance failed: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guid(n: u8) -> Guid {
        Guid::parse(&format!("{n:08x}-0000-0000-0000-000000000000")).expect("a well-formed guid")
    }

    fn request_for(view: (&str, Guid), other: Option<(&str, Guid)>) -> PlayRequest {
        PlayRequest {
            ac_root: PathBuf::new(),
            bank: PathBuf::new(),
            guid: view.1,
            event_path: view.0.to_string(),
            rev: 1000.0,
            throttle: HOLD_THROTTLE,
            rev_ceiling: 8000.0,
            reverb_wet_db: DEFAULT_REVERB_WET_DB,
            limiter_guid: None,
            limiter_rev: None,
            ignition_guid: None,
            idle_rev: 1000.0,
            other_view: other.map(|(event_path, guid)| SwitchRequest {
                guid,
                event_path: event_path.to_string(),
            }),
        }
    }

    /// An instance whose handle is already invalid one update after `Start`
    /// has been destroyed by FMOD — `peugeot_504`'s `engine_ext`, routed into
    /// a bus the game does not have. It must count as a failure, not as an
    /// audition that "worked" in silence (FMOD§4.1).
    #[test]
    fn an_instance_destroyed_on_start_is_a_failure() {
        let invalid =
            Err("FMOD_Studio_EventInstance_GetPlaybackState failed: FMOD_ERR_INVALID_HANDLE (30)".to_string());
        let why = dead_after_start(&invalid).expect("a destroyed instance is dead");
        assert!(why.contains("INVALID_HANDLE"), "the raw FMOD error is kept: {why}");
        assert!(
            dead_after_start(&Ok(PlaybackState::Stopped)).is_some(),
            "an engine loop that stopped by itself is silent too"
        );
        for alive in [
            PlaybackState::Playing,
            PlaybackState::Starting,
            PlaybackState::Sustaining,
        ] {
            assert_eq!(dead_after_start(&Ok(alive)), None, "{alive:?} is kept");
        }
    }

    /// The view asked for comes first, the other one second — and a bank whose
    /// two views are one event is not tried twice.
    #[test]
    fn the_other_view_is_tried_after_the_one_asked_for() {
        let ext = ("event:/cars/peugeot_504/engine_ext", guid(1));
        let int = ("event:/cars/peugeot_504/engine_int", guid(2));
        let request = request_for(ext, Some(int));
        assert_eq!(engine_candidates(&request), vec![ext, int], "exterior, then interior");

        let single = request_for(ext, Some(ext));
        assert_eq!(engine_candidates(&single), vec![ext], "one event, one try");
        assert_eq!(engine_candidates(&request_for(ext, None)), vec![ext], "no other view");
    }

    /// Reproduces the reported freeze: listen, stop, listen to the **same** bank
    /// again. Switching to another mod was instant, re-listening to the same one
    /// took seconds — so the difference is the bank that `start()` keeps loaded
    /// rather than swapping.
    ///
    /// Prints the durations rather than asserting a threshold: a bench, not a
    /// check. Plays about a second of engine per round.
    ///
    /// ```text
    /// PITBOX_AC_ROOT="D:\...\assettocorsa" \
    ///   cargo test --lib fmod::engine -- --ignored --nocapture second_audition
    /// ```
    #[test]
    #[ignore = "needs a real Assetto Corsa install and an audio device"]
    fn second_audition_of_the_same_bank() {
        let Ok(ac_root) = std::env::var("PITBOX_AC_ROOT") else {
            eprintln!("PITBOX_AC_ROOT unset, skipping");
            return;
        };
        let ac_root = PathBuf::from(ac_root);
        let car = std::env::var("PITBOX_AC_CAR").unwrap_or_else(|_| "ks_ford_gt40".to_string());
        let bank_dir = match std::env::var("PITBOX_CAR_DIR") {
            Ok(dir) => PathBuf::from(dir).join("sfx"),
            Err(_) => ac_root.join("content").join("cars").join(&car).join("sfx"),
        };
        let (event_path, guid) =
            super::super::guids::resolve_engine_event(&bank_dir, Some(&ac_root), &car, Default::default())
                .unwrap_or_else(|| panic!("no engine event for {car} in {}", bank_dir.display()));
        let bank =
            crate::enginesound::find_bank(&bank_dir).unwrap_or_else(|| panic!("no .bank in {}", bank_dir.display()));

        let handle = spawn(Box::new(|_| {}));
        let request = PlayRequest {
            ac_root,
            bank,
            guid,
            event_path: event_path.clone(),
            rev: 1500.0,
            throttle: HOLD_THROTTLE,
            rev_ceiling: 8000.0,
            reverb_wet_db: reverb_wet(),
            limiter_guid: None,
            limiter_rev: None,
            // No start sequence here: this bench times how fast a play answers,
            // and a cranking engine would only make it harder to hear.
            ignition_guid: None,
            idle_rev: 1500.0,
            other_view: None,
        };

        eprintln!(
            "
{event_path}"
        );
        for round in 1..=3 {
            let began = std::time::Instant::now();
            handle.play(request.clone()).expect("the native path must work");
            eprintln!("  play #{round} answered in {:?}", began.elapsed());
            std::thread::sleep(Duration::from_millis(300));
            handle.stop();
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    /// End-to-end through the real thread: loads the game's DLLs, plays an
    /// engine event, moves the rev parameter while it plays, stops.
    ///
    /// **Ignored by default, and never run in CI.** It needs an actual Assetto
    /// Corsa install and an audio device, neither of which a build agent has —
    /// this is the one part of the FMOD path that no amount of pure testing can
    /// cover, so it exists to be run by hand rather than not to exist:
    ///
    /// ```text
    /// PITBOX_AC_ROOT="D:\SteamLibrary\steamapps\common\assettocorsa" \
    ///   cargo test --lib fmod::engine -- --ignored --nocapture
    /// ```
    ///
    /// Without the variable it reports and returns, so a stray `--ignored` run
    /// on a machine with no game is a pass rather than a spurious failure.
    /// The same numbers the app derives, so a listening session hears what a
    /// user would rather than a hardcoded 900 rpm on an 8000 rpm ceiling — which
    /// is three times too slow for a Formula 1 and made the demo lie.
    fn car_speeds(ac_root: &std::path::Path, car: &str, bank: &std::path::Path) -> (f32, f32) {
        let car_dir = ac_root.join("content").join("cars").join(car);
        // Same order the app uses: the car's own physics first, the estimates
        // only if they are unreadable. Getting this wrong makes the demo lie
        // about what a user would hear, which it has done twice already.
        let physics = crate::acd::read_engine_data(&car_dir).unwrap_or_default();
        let ceiling = physics
            .limiter_rev
            .unwrap_or_else(|| crate::enginesound::rev_ceiling(&car_dir));
        let idle = physics
            .idle_rev
            .and_then(|minimum| crate::enginesound::idle_from_minimum(minimum, ceiling))
            .unwrap_or_else(|| {
                let parsed = std::fs::read(bank).ok().and_then(|b| crate::fsb5::parse(&b).ok());
                crate::enginesound::idle_rev(parsed.as_ref(), car, ceiling)
            });
        eprintln!(
            "  limiter {ceiling:.0} rpm, idle {idle:.0} rpm  ({})",
            if physics.limiter_rev.is_some() {
                "from data.acd"
            } else {
                "estimated"
            }
        );
        (ceiling, idle)
    }

    /// A real car folder from the environment, as the app would play it:
    /// exterior view asked for, interior as the other one. `None` (and a note)
    /// when the variables are unset, so a stray `--ignored` run passes.
    fn real_request(car_var: &str) -> Option<PlayRequest> {
        let (Ok(ac_root), Ok(car_dir)) = (std::env::var("PITBOX_AC_ROOT"), std::env::var(car_var)) else {
            eprintln!("PITBOX_AC_ROOT or {car_var} unset, skipping");
            return None;
        };
        let ac_root = PathBuf::from(ac_root);
        let car_dir = PathBuf::from(car_dir);
        // A library folder is `<car id>\<version>`; a game folder is the id.
        let car = std::env::var("PITBOX_AC_CAR").unwrap_or_else(|_| {
            car_dir
                .parent()
                .and_then(|p| p.file_name())
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        });
        let sfx = car_dir.join("sfx");
        let find = |view| super::super::guids::resolve_engine_event(&sfx, Some(&ac_root), &car, view);
        let (event_path, guid) = find(super::super::guids::EngineView::Exterior).expect("an engine event");
        let other_view = find(super::super::guids::EngineView::Interior)
            .map(|(event_path, guid)| SwitchRequest { guid, event_path });
        let mut request = request_for((&event_path, guid), None);
        request.bank = crate::enginesound::find_bank(&sfx).expect("a bank beside GUIDs.txt");
        request.ac_root = ac_root;
        request.other_view = other_view;
        Some(request)
    }

    /// Reproduces the silent `peugeot_504`: its `engine_ext` is destroyed on
    /// start, its `engine_int` plays. The audition must land on the latter
    /// instead of reporting success over silence.
    ///
    /// ```text
    /// PITBOX_AC_ROOT="D:\...\assettocorsa" \
    ///   PITBOX_DEAD_VIEW_CAR_DIR="D:\AC-Library\cars\peugeot_504\v1.0.10" \
    ///   cargo test --lib fmod::engine -- --ignored --nocapture a_view_that_dies
    /// ```
    #[test]
    #[ignore = "needs a real Assetto Corsa install and an audio device"]
    fn a_view_that_dies_on_start_gives_way_to_the_other() {
        let Some(request) = real_request("PITBOX_DEAD_VIEW_CAR_DIR") else {
            return;
        };
        let asked = request.event_path.clone();
        let (mut loaded, mut playing) = (None, None);
        let report = start(&mut loaded, &mut playing, request, Ear::default()).expect("one of the views plays");
        eprintln!("asked for {asked}, playing {}", report.event_path);
        assert!(
            report.event_path.ends_with("engine_int"),
            "the interior took over: {report:?}"
        );
        stop_current(&loaded, &mut playing);
    }

    /// Reproduces the silent `mpp_teslamodel3_perf`: the engine event plays,
    /// and the meter has to see that nothing comes out of it.
    ///
    /// ```text
    /// PITBOX_AC_ROOT="D:\...\assettocorsa" \
    ///   PITBOX_SILENT_CAR_DIR="D:\AC-Library\cars\mpp_teslamodel3_perf\<version>" \
    ///   cargo test --lib fmod::engine -- --ignored --nocapture an_empty_engine
    /// ```
    #[test]
    #[ignore = "needs a real Assetto Corsa install and an audio device"]
    fn an_empty_engine_event_is_caught_by_the_meter() {
        let Some(request) = real_request("PITBOX_SILENT_CAR_DIR") else {
            return;
        };
        let (mut loaded, mut playing) = (None, None);
        start(&mut loaded, &mut playing, request, Ear::default()).expect("the event plays, silently");
        let l = loaded.as_ref().expect("a system");
        let meter = l.meter.expect("an output meter on the master bus");
        let mut verdict = None;
        for _ in 0..(SILENCE_WINDOW.as_millis() / TICK.as_millis() + 20) {
            let _ = l.system.update();
            std::thread::sleep(TICK);
            let peak = l.system.output_peak(meter).expect("a reading");
            let p = playing.as_mut().expect("still playing");
            verdict = verdict.or(p.silence.observe(TICK, peak));
        }
        assert_eq!(verdict, Some(0.0), "silent from start to end of the window");
        stop_current(&loaded, &mut playing);
    }

    /// Lets a listening session compare dosages of room without a rebuild:
    /// `PITBOX_REVERB_WET=-8`. Defaults to what the app ships.
    fn reverb_wet() -> f32 {
        std::env::var("PITBOX_REVERB_WET")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(DEFAULT_REVERB_WET_DB)
    }

    #[test]
    #[ignore = "needs a real Assetto Corsa install and an audio device"]
    fn plays_a_real_engine_event_end_to_end() {
        let Ok(ac_root) = std::env::var("PITBOX_AC_ROOT") else {
            eprintln!("PITBOX_AC_ROOT unset — nothing to play against, skipping");
            return;
        };
        let ac_root = PathBuf::from(ac_root);
        let car = std::env::var("PITBOX_AC_CAR").unwrap_or_else(|_| "ks_ford_gt40".to_string());
        let bank_dir = ac_root.join("content").join("cars").join(&car).join("sfx");

        let (event_path, guid) =
            super::super::guids::resolve_engine_event(&bank_dir, Some(&ac_root), &car, Default::default())
                .unwrap_or_else(|| panic!("no engine event for {car}"));
        let bank =
            crate::enginesound::find_bank(&bank_dir).unwrap_or_else(|| panic!("no .bank in {}", bank_dir.display()));
        let (ceiling, idle) = car_speeds(&ac_root, &car, &bank);
        let limiter = super::super::guids::resolve_event(&bank_dir, Some(&ac_root), &car, "limiter");
        let ignition = super::super::guids::resolve_ignition_event(&bank_dir, Some(&ac_root), &car);
        match &ignition {
            Some((path, _)) => eprintln!("  starting through {path}"),
            None => eprintln!("  no ignition event — the engine is found already running"),
        }

        let handle = spawn(Box::new(|_| {}));
        let report = handle
            .play(PlayRequest {
                ac_root,
                bank,
                guid,
                event_path: event_path.clone(),
                rev: idle,
                throttle: HOLD_THROTTLE,
                rev_ceiling: ceiling,
                reverb_wet_db: reverb_wet(),
                limiter_guid: limiter,
                limiter_rev: Some(ceiling),
                ignition_guid: ignition.map(|(_, guid)| guid),
                idle_rev: idle,
                other_view: None,
            })
            .expect("the native path must work against a real install");

        // Let the start finish before touching anything, or the sweep below
        // would cancel it as a takeover.
        std::thread::sleep(Duration::from_millis(3000));

        eprintln!("playing {event_path}");
        eprintln!(
            "  rev      {:?} {:?}..{:?}",
            report.rev_param, report.rev_min, report.rev_max
        );
        eprintln!("  throttle {:?}", report.throttle_param);
        assert!(
            report.rev_param.is_some(),
            "a stock car must expose a recognisable rev parameter"
        );

        // Move it while it plays — the mechanic the rev slider depends on, and
        // a different thing from setting it before `start`.
        //
        // The throttle is **not** set here any more: it now follows the
        // direction of these very moves (FMOD§6quater). What to listen for is that
        // 6000 → 3000 does not sound like 4000 → 6000 played backwards — the
        // way down should be off-throttle, and audibly quieter.
        for rev in [900.0, 2000.0, 4000.0, 6000.0, 3000.0, 900.0] {
            handle.set_rev(rev);
            std::thread::sleep(Duration::from_millis(400));
        }

        // Orbit the ear around the car. What should be heard is the *timbre*
        // changing between nose and tail, not the sound moving left and right:
        // the listener faces the car throughout, so the source stays centred.
        eprintln!("orbiting the listener");
        for azimuth in (0..360).step_by(15) {
            handle.set_listener(Listener {
                azimuth: azimuth as f32,
                elevation: 8.0,
                distance: 4.0,
            });
            std::thread::sleep(Duration::from_millis(120));
        }

        handle.stop();
        std::thread::sleep(Duration::from_millis(200));
    }

    /// The blip routine, played for real. Ignored for the same reason as the
    /// rest of this module's tests: it needs the game's DLLs and a sound card.
    ///
    /// ```text
    /// PITBOX_AC_ROOT="D:\...\assettocorsa" \
    ///   cargo test --lib fmod::engine::tests::showcase -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "needs a real Assetto Corsa install and an audio device"]
    fn showcase_blips_the_throttle() {
        let Ok(ac_root) = std::env::var("PITBOX_AC_ROOT") else {
            eprintln!("PITBOX_AC_ROOT unset — nothing to play against, skipping");
            return;
        };
        let ac_root = PathBuf::from(ac_root);
        let car = std::env::var("PITBOX_AC_CAR").unwrap_or_else(|_| "ks_ford_gt40".to_string());
        let bank_dir = ac_root.join("content").join("cars").join(&car).join("sfx");
        let (event_path, guid) =
            super::super::guids::resolve_engine_event(&bank_dir, Some(&ac_root), &car, Default::default())
                .unwrap_or_else(|| panic!("no engine event for {car}"));
        let bank = crate::enginesound::find_bank(&bank_dir).expect("a bank next to the events");
        let (ceiling, idle) = car_speeds(&ac_root, &car, &bank);
        let limiter = super::super::guids::resolve_event(&bank_dir, Some(&ac_root), &car, "limiter");

        let handle = spawn(Box::new(|_| {}));
        handle
            .play(PlayRequest {
                ac_root,
                bank,
                guid,
                event_path,
                rev: idle,
                throttle: 0.0,
                rev_ceiling: ceiling,
                reverb_wet_db: reverb_wet(),
                limiter_guid: limiter,
                limiter_rev: Some(ceiling),
                // The blips are the subject here; starting the engine first
                // would only delay them.
                ignition_guid: None,
                idle_rev: idle,
                other_view: None,
            })
            .expect("the native path must work against a real install");

        let seconds: u64 = std::env::var("PITBOX_SHOWCASE_SECONDS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(25);
        eprintln!("showcase running for {seconds} s — idle, then bursts of blips");
        handle.set_showcase(true);
        std::thread::sleep(Duration::from_secs(seconds));

        handle.stop();
        std::thread::sleep(Duration::from_millis(200));
    }
}
