//! Hand-written FFI onto the FMOD Studio 1.08 DLLs that ship with the game.
//!
//! No crate does this for us: `libfmod` and `fmod-sys` target FMOD 2.x, whose
//! parameter API is a different shape entirely. Writing the dozen entry points
//! by hand costs less than fighting that, and adds **no dependency**.
//!
//! Nothing here is loaded from anywhere but the user's own Assetto Corsa
//! install (`docs/SPEC-engine-sound-fmod.md` FMOD§3): no FMOD binary is
//! redistributed, copied, or looked for on the wider system.
//!
//! Everything this module knows about the ABI that is *not* in FMOD's public
//! headers was measured at lot 0 and written up in FMOD§2bis of that spec.

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_uint, c_void};
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows::core::{PCSTR, PCWSTR};
use windows::Win32::Foundation::{FreeLibrary, HMODULE};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

use super::guids::Guid;
use super::params::ParamInfo;

/// The version the DLL is compiled against, checked by `System_Create`.
///
/// 1.08.12, read from the version resource of both DLLs shipped with the game
/// ("1.8.12 (build 80229)"). A wrong value here comes back as
/// `FMOD_ERR_HEADER_MISMATCH` rather than misbehaving, which is why it is safe
/// to pin rather than negotiate.
const FMOD_VERSION: c_uint = 0x0001_0812;

/// `FMOD_STUDIO_INIT_ALLOW_MISSING_PLUGINS`.
///
/// **Mandatory, not a convenience.** Every car bank references the "FMOD
/// Distance Filter" effect, and that plugin exists nowhere in an Assetto Corsa
/// install — not as a DLL, not as a symbol inside either FMOD binary. Without
/// this flag `LoadBankFile` refuses every car bank outright with
/// `FMOD_ERR_PLUGIN_MISSING`. The game therefore runs with it too, so nothing
/// is being degraded here that the game itself preserves.
const INIT_ALLOW_MISSING_PLUGINS: c_uint = 0x0000_0002;

const INIT_NORMAL: c_uint = 0;
const LOAD_BANK_NORMAL: c_uint = 0;

/// `FMOD_DSP_TYPE_SFXREVERB`.
///
/// Measured, not remembered: creating every type in turn and asking the DLL
/// for its own name gives "FMOD Reverb" at 19. Note that the DLL's spelling is
/// not the enum's — searching for "SFXReverb" finds nothing — and that type 32,
/// "FMOD Convolution Reverb", is a different and far heavier unit.
const REVERB_DSP_TYPE: c_int = 19;

/// `FMOD_STUDIO_LOADING_STATE::LOADED`.
///
/// **3, and it was 2 here for four lots.** The enum runs `UNLOADING`,
/// `UNLOADED`, `LOADING`, `LOADED`, `ERROR` — so 2 is `LOADING`, the state a
/// description passes *through* rather than settles on. Measured, not read off
/// a header: `GetSampleLoadingState` returns 3 on a description whose samples
/// are in memory.
///
/// The bug it caused is worth keeping in mind, because it hid so well: a
/// **first** audition passes transiently through `LOADING`, so the wait broke
/// early and everything looked right. A **second** audition of the same bank
/// starts already `LOADED`, never equals 2 again, and sat out the full
/// ten-second guard before playing — while switching to another mod stayed
/// instant, because swapping the bank resets the state and makes it pass
/// through `LOADING` once more. A wrong constant that is only wrong on the
/// second try. See `docs/SPEC-engine-sound-fmod.md` FMOD§6quater.
const LOADING_STATE_LOADED: c_int = 3;

/// `FMOD_STUDIO_STOP_MODE::IMMEDIATE`.
///
/// The only mode used: an audition the user just dismissed must not keep
/// ringing over whatever they clicked next. `ALLOW_FADEOUT` (0) exists in the
/// enum and can be added the day something wants a release tail.
const STOP_IMMEDIATE: c_int = 1;

/// `FMOD_STUDIO_PLAYBACK_STATE`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybackState {
    Playing,
    Sustaining,
    Stopped,
    Starting,
    Stopping,
    Unknown(c_int),
}

impl From<c_int> for PlaybackState {
    fn from(raw: c_int) -> Self {
        match raw {
            0 => PlaybackState::Playing,
            1 => PlaybackState::Sustaining,
            2 => PlaybackState::Stopped,
            3 => PlaybackState::Starting,
            4 => PlaybackState::Stopping,
            other => PlaybackState::Unknown(other),
        }
    }
}

/// `FMOD_3D_ATTRIBUTES`: position, velocity, forward, up — four vectors of
/// three floats, 48 bytes.
///
/// This is what makes an engine sound different from in front and from behind.
/// AC's engine events are 3D (`Is3D` says so) and expose `Event Cone Angle` as
/// an **automatic** parameter, which FMOD recomputes from these attributes on
/// every update. Measured on the GT40 with the listener orbiting at 4 m: the
/// cone angle reads 0, 45, 90, 135, 180, 135, 90, 45, 0 — the exact geometry.
/// Nothing has to model the timbre change; the bank already contains it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Attributes3d {
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub forward: [f32; 3],
    pub up: [f32; 3],
}

/// `FMOD_STUDIO_PARAMETER_DESCRIPTION`, **as measured, not as documented**.
///
/// The obvious 1.x layout ends at `maximum` and puts the type enum at offset
/// 20. That is wrong: offset 20 is a further `float` — 0.0 on every parameter
/// seen so far, so presumably `defaultvalue` — and the type sits at **offset
/// 24**. The mistake is invisible if you only look: reading at 20 returns 0 for
/// everything, which decodes as "all parameters are GAME_CONTROLLED" and raises
/// no suspicion at all. It was caught by reading at 24 and finding `Distance` =
/// 1 and `Event Cone Angle` = 2, which are exactly their constants.
#[repr(C)]
#[derive(Clone, Copy)]
struct ParameterDescription {
    name: *const c_char,
    index: c_int,
    minimum: f32,
    maximum: f32,
    default_value: f32,
    kind: c_int,
}

/// Bytes handed to `GetParameterByIndex`, deliberately larger than the struct.
///
/// The struct is 32 bytes padded. Reading into a bigger zeroed buffer costs
/// nothing and means that a DLL whose layout differs from the measured one
/// writes into slack instead of past the end of ours.
const PARAM_DESC_BUFFER: usize = 64;

type FmodResult = c_int;

/// What went wrong, in engineering terms.
///
/// These are diagnostics, not advice, so they stay raw rather than becoming
/// i18n keys — same treatment as the I/O, SQLite and 7-Zip errors elsewhere in
/// the backend. Nothing here reaches the user directly: a failure to reach FMOD
/// is a silent fall back to the in-house decoder (FMOD§4.2).
#[derive(Debug, Clone)]
pub enum FmodError {
    /// A DLL could not be loaded — usually because the configured Assetto
    /// Corsa path is wrong or the install is incomplete.
    Library { dll: String, detail: String },
    /// The DLL loaded but does not export something we need.
    Symbol { name: &'static str },
    /// FMOD itself refused.
    Call { call: &'static str, code: FmodResult },
}

impl std::fmt::Display for FmodError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FmodError::Library { dll, detail } => write!(f, "cannot load {dll}: {detail}"),
            FmodError::Symbol { name } => write!(f, "{name} is not exported by fmodstudio64.dll"),
            FmodError::Call { call, code } => write!(f, "{call} failed: {} ({code})", error_name(*code)),
        }
    }
}

impl std::error::Error for FmodError {}

/// `FMOD_RESULT` names, for diagnostics. Only the ones we can plausibly hit are
/// spelled out; anything else prints its number, which is enough to look up.
fn error_name(code: FmodResult) -> &'static str {
    match code {
        0 => "FMOD_OK",
        13 => "FMOD_ERR_FILE_BAD",
        18 => "FMOD_ERR_FILE_NOTFOUND",
        19 => "FMOD_ERR_FORMAT",
        20 => "FMOD_ERR_HEADER_MISMATCH",
        26 => "FMOD_ERR_INITIALIZATION",
        30 => "FMOD_ERR_INVALID_HANDLE",
        31 => "FMOD_ERR_INVALID_PARAM",
        38 => "FMOD_ERR_MEMORY",
        51 => "FMOD_ERR_OUTPUT_INIT",
        52 => "FMOD_ERR_OUTPUT_NODRIVERS",
        54 => "FMOD_ERR_PLUGIN_MISSING",
        70 => "FMOD_ERR_EVENT_ALREADY_LOADED",
        74 => "FMOD_ERR_EVENT_NOTFOUND",
        _ => "FMOD_ERR",
    }
}

fn check(call: &'static str, code: FmodResult) -> Result<(), FmodError> {
    if code == 0 {
        Ok(())
    } else {
        Err(FmodError::Call { call, code })
    }
}

// The twelve entry points of FMOD§2.2, plus the three that lot 0 proved necessary:
// sample loading is not implicit, and playback state is how we know an instance
// is alive.
type FnSystemCreate = unsafe extern "C" fn(*mut *mut c_void, c_uint) -> FmodResult;
type FnSystemInitialize = unsafe extern "C" fn(*mut c_void, c_int, c_uint, c_uint, *mut c_void) -> FmodResult;
type FnSystemRelease = unsafe extern "C" fn(*mut c_void) -> FmodResult;
type FnSystemUpdate = unsafe extern "C" fn(*mut c_void) -> FmodResult;
type FnSystemLoadBankFile = unsafe extern "C" fn(*mut c_void, *const c_char, c_uint, *mut *mut c_void) -> FmodResult;
type FnBankUnload = unsafe extern "C" fn(*mut c_void) -> FmodResult;
type FnSystemGetEventByID = unsafe extern "C" fn(*mut c_void, *const Guid, *mut *mut c_void) -> FmodResult;
type FnDescGetParameterCount = unsafe extern "C" fn(*mut c_void, *mut c_int) -> FmodResult;
type FnDescGetParameterByIndex = unsafe extern "C" fn(*mut c_void, c_int, *mut u8) -> FmodResult;
type FnDescCreateInstance = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> FmodResult;
type FnDescLoadSampleData = unsafe extern "C" fn(*mut c_void) -> FmodResult;
type FnDescGetSampleLoadingState = unsafe extern "C" fn(*mut c_void, *mut c_int) -> FmodResult;
type FnInstanceSetParameterValue = unsafe extern "C" fn(*mut c_void, *const c_char, f32) -> FmodResult;
type FnInstanceStart = unsafe extern "C" fn(*mut c_void) -> FmodResult;
type FnInstanceStop = unsafe extern "C" fn(*mut c_void, c_int) -> FmodResult;
type FnInstanceRelease = unsafe extern "C" fn(*mut c_void) -> FmodResult;
type FnInstanceGetPlaybackState = unsafe extern "C" fn(*mut c_void, *mut c_int) -> FmodResult;
// The listener index is **not** guessed: 1.08 exports `SetNumListeners`, and
// the three-argument form was confirmed against a real system — it returns
// FMOD_OK and the automatic parameters then track the geometry.
type FnSystemSetListenerAttributes = unsafe extern "C" fn(*mut c_void, c_int, *const Attributes3d) -> FmodResult;
// The room reverb of §4.6. The first three live in the Studio DLL, the last
// three in the low-level one — hence resolving symbols from both modules.
type FnSystemGetLowLevelSystem = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> FmodResult;
type FnSystemGetBusByID = unsafe extern "C" fn(*mut c_void, *const Guid, *mut *mut c_void) -> FmodResult;
type FnBusLockChannelGroup = unsafe extern "C" fn(*mut c_void) -> FmodResult;
type FnBusGetChannelGroup = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> FmodResult;
type FnCreateDSPByType = unsafe extern "C" fn(*mut c_void, c_int, *mut *mut c_void) -> FmodResult;
type FnChannelGroupAddDSP = unsafe extern "C" fn(*mut c_void, c_int, *mut c_void) -> FmodResult;
type FnDspSetParameterFloat = unsafe extern "C" fn(*mut c_void, c_int, f32) -> FmodResult;
type FnInstanceSet3DAttributes = unsafe extern "C" fn(*mut c_void, *const Attributes3d) -> FmodResult;
// The output meter: low-level DLL, like the reverb's half.
type FnChannelGroupGetDSP = unsafe extern "C" fn(*mut c_void, c_int, *mut *mut c_void) -> FmodResult;
type FnDspSetMeteringEnabled = unsafe extern "C" fn(*mut c_void, c_int, c_int) -> FmodResult;
type FnDspGetMeteringInfo = unsafe extern "C" fn(*mut c_void, *mut MeteringInfo, *mut MeteringInfo) -> FmodResult;

struct Api {
    system_create: FnSystemCreate,
    system_initialize: FnSystemInitialize,
    system_release: FnSystemRelease,
    system_update: FnSystemUpdate,
    system_load_bank_file: FnSystemLoadBankFile,
    bank_unload: FnBankUnload,
    system_get_event_by_id: FnSystemGetEventByID,
    desc_get_parameter_count: FnDescGetParameterCount,
    desc_get_parameter_by_index: FnDescGetParameterByIndex,
    desc_create_instance: FnDescCreateInstance,
    desc_load_sample_data: FnDescLoadSampleData,
    desc_get_sample_loading_state: FnDescGetSampleLoadingState,
    instance_set_parameter_value: FnInstanceSetParameterValue,
    instance_start: FnInstanceStart,
    instance_stop: FnInstanceStop,
    instance_release: FnInstanceRelease,
    instance_get_playback_state: FnInstanceGetPlaybackState,
    system_set_listener_attributes: FnSystemSetListenerAttributes,
    system_get_low_level: FnSystemGetLowLevelSystem,
    system_get_bus_by_id: FnSystemGetBusByID,
    bus_lock_channel_group: FnBusLockChannelGroup,
    bus_get_channel_group: FnBusGetChannelGroup,
    create_dsp_by_type: FnCreateDSPByType,
    channel_group_add_dsp: FnChannelGroupAddDSP,
    dsp_set_parameter_float: FnDspSetParameterFloat,
    instance_set_3d_attributes: FnInstanceSet3DAttributes,
    channel_group_get_dsp: FnChannelGroupGetDSP,
    dsp_set_metering_enabled: FnDspSetMeteringEnabled,
    dsp_get_metering_info: FnDspGetMeteringInfo,
}

/// Resolves one export and reinterprets it as a function pointer.
///
/// # Safety
/// `F` must be the exact `extern "C"` signature the DLL exports under `name`.
/// Those signatures are FMOD 1.08's, and the ones that could not be taken on
/// faith were verified at lot 0.
unsafe fn symbol<F: Copy>(module: HMODULE, name: &'static str) -> Result<F, FmodError> {
    let c_name = CString::new(name).map_err(|_| FmodError::Symbol { name })?;
    // `GetProcAddress` is one of the few Win32 entry points that is ANSI-only:
    // exported symbol names are bytes, never UTF-16.
    match GetProcAddress(module, PCSTR(c_name.as_ptr() as *const u8)) {
        Some(ptr) => Ok(std::mem::transmute_copy(&ptr)),
        None => Err(FmodError::Symbol { name }),
    }
}

/// The two loaded DLLs and every entry point resolved out of them.
///
/// Held for the life of the process on purpose: `FreeLibrary` is never called
/// while anything FMOD owns might still be alive, and unloading an audio engine
/// mid-flight buys nothing.
pub struct Fmod {
    studio: HMODULE,
    low: HMODULE,
    api: Api,
}

impl Fmod {
    /// Loads `fmod64.dll` then `fmodstudio64.dll` from the game folder.
    ///
    /// Order matters and so does the full path: the Studio DLL imports the low
    /// level one, and resolving it ourselves first keeps the system search path
    /// out of the picture entirely (FMOD§4.2). Nothing is added to `PATH`.
    pub fn load(ac_root: &Path) -> Result<Self, FmodError> {
        // SAFETY: both paths point inside the configured game install, and the
        // signatures below are FMOD 1.08's.
        unsafe {
            let low = load_dll(ac_root, "fmod64.dll")?;
            let studio = load_dll(ac_root, "fmodstudio64.dll")?;

            let api = Api {
                system_create: symbol(studio, "FMOD_Studio_System_Create")?,
                system_initialize: symbol(studio, "FMOD_Studio_System_Initialize")?,
                system_release: symbol(studio, "FMOD_Studio_System_Release")?,
                system_update: symbol(studio, "FMOD_Studio_System_Update")?,
                system_load_bank_file: symbol(studio, "FMOD_Studio_System_LoadBankFile")?,
                bank_unload: symbol(studio, "FMOD_Studio_Bank_Unload")?,
                system_get_event_by_id: symbol(studio, "FMOD_Studio_System_GetEventByID")?,
                desc_get_parameter_count: symbol(studio, "FMOD_Studio_EventDescription_GetParameterCount")?,
                desc_get_parameter_by_index: symbol(studio, "FMOD_Studio_EventDescription_GetParameterByIndex")?,
                desc_create_instance: symbol(studio, "FMOD_Studio_EventDescription_CreateInstance")?,
                desc_load_sample_data: symbol(studio, "FMOD_Studio_EventDescription_LoadSampleData")?,
                desc_get_sample_loading_state: symbol(studio, "FMOD_Studio_EventDescription_GetSampleLoadingState")?,
                instance_set_parameter_value: symbol(studio, "FMOD_Studio_EventInstance_SetParameterValue")?,
                instance_start: symbol(studio, "FMOD_Studio_EventInstance_Start")?,
                instance_stop: symbol(studio, "FMOD_Studio_EventInstance_Stop")?,
                instance_release: symbol(studio, "FMOD_Studio_EventInstance_Release")?,
                instance_get_playback_state: symbol(studio, "FMOD_Studio_EventInstance_GetPlaybackState")?,
                system_set_listener_attributes: symbol(studio, "FMOD_Studio_System_SetListenerAttributes")?,
                system_get_low_level: symbol(studio, "FMOD_Studio_System_GetLowLevelSystem")?,
                system_get_bus_by_id: symbol(studio, "FMOD_Studio_System_GetBusByID")?,
                bus_lock_channel_group: symbol(studio, "FMOD_Studio_Bus_LockChannelGroup")?,
                bus_get_channel_group: symbol(studio, "FMOD_Studio_Bus_GetChannelGroup")?,
                create_dsp_by_type: symbol(low, "FMOD_System_CreateDSPByType")?,
                channel_group_add_dsp: symbol(low, "FMOD_ChannelGroup_AddDSP")?,
                dsp_set_parameter_float: symbol(low, "FMOD_DSP_SetParameterFloat")?,
                instance_set_3d_attributes: symbol(studio, "FMOD_Studio_EventInstance_Set3DAttributes")?,
                channel_group_get_dsp: symbol(low, "FMOD_ChannelGroup_GetDSP")?,
                dsp_set_metering_enabled: symbol(low, "FMOD_DSP_SetMeteringEnabled")?,
                dsp_get_metering_info: symbol(low, "FMOD_DSP_GetMeteringInfo")?,
            };

            Ok(Fmod { studio, low, api })
        }
    }
}

impl Drop for Fmod {
    fn drop(&mut self) {
        // Best effort, and last: a system built on these must already be gone.
        unsafe {
            let _ = FreeLibrary(self.studio);
            let _ = FreeLibrary(self.low);
        }
    }
}

unsafe fn load_dll(ac_root: &Path, name: &str) -> Result<HMODULE, FmodError> {
    let path = ac_root.join(name);
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    LoadLibraryW(PCWSTR(wide.as_ptr())).map_err(|e| FmodError::Library {
        dll: path.display().to_string(),
        detail: e.message(),
    })
}

/// The room reverb inserted on the master bus. Released with the system.
#[derive(Clone, Copy)]
pub struct Reverb(*mut c_void);

/// The head DSP of the master bus, with metering switched on: what actually
/// leaves FMOD for the sound card. Owned by the channel group, released with
/// the system.
#[derive(Clone, Copy)]
pub struct Meter(*mut c_void);

/// `FMOD_DSP_METERING_INFO`, 1.08 layout. Not taken on faith: read back from a
/// real system playing the GT40, where it gives 0.18 at 1 rpm rising to 1.17 at
/// 5000 — and exactly 0 on an event whose bank carries nothing audible.
#[repr(C)]
struct MeteringInfo {
    numsamples: c_int,
    peaklevel: [f32; 32],
    /// Never read, there for the layout: `numchannels` comes after it.
    _rmslevel: [f32; 32],
    numchannels: i16,
}

/// `FMOD_CHANNELCONTROL_DSP_HEAD`: the last DSP before the signal leaves the
/// group, so after every insert, the reverb included.
const DSP_HEAD: c_int = -1;

/// A loaded bank. Unlike an event description, this one has to be given back:
/// two sound mods for the same car carry the **same event GUIDs** in different
/// files, so the previous bank must be unloaded before the next is loaded or
/// `GetEventByID` resolves to whichever got there first.
#[derive(Clone, Copy)]
pub struct Bank(*mut c_void);

/// An event description. Owned by the bank, so there is nothing to release.
#[derive(Clone, Copy)]
pub struct EventDesc(*mut c_void);

/// A playing (or about to play) instance of an event.
#[derive(Clone, Copy)]
pub struct EventInstance(*mut c_void);

/// A live FMOD Studio system.
///
/// Deliberately **not** `Send`: it holds raw pointers, and FMOD§4.3 requires that
/// one thread own the system and be the only one to touch it. The type system
/// enforcing that is a feature, not an obstacle to work around.
pub struct System {
    /// Owned rather than borrowed. A borrow would make the pair
    /// self-referential the moment a thread wants to hold both (FMOD§4.3), and
    /// there is never a reason to keep the libraries alive without a system.
    /// Field order matters: `Drop` releases the system, then this drops and
    /// unloads the DLLs — never the other way round.
    fmod: Fmod,
    raw: *mut c_void,
}

impl System {
    /// Creates and initialises the system.
    pub fn new(fmod: Fmod) -> Result<Self, FmodError> {
        let mut raw: *mut c_void = std::ptr::null_mut();
        unsafe {
            check(
                "FMOD_Studio_System_Create",
                (fmod.api.system_create)(&mut raw, FMOD_VERSION),
            )?;
            let init =
                (fmod.api.system_initialize)(raw, 256, INIT_ALLOW_MISSING_PLUGINS, INIT_NORMAL, std::ptr::null_mut());
            if let Err(e) = check("FMOD_Studio_System_Initialize", init) {
                let _ = (fmod.api.system_release)(raw);
                return Err(e);
            }
        }
        Ok(System { fmod, raw })
    }

    /// Loads a bank file. The path travels as UTF-8, which lot 0 confirmed is
    /// what 1.08 expects — a bank under a path with accents and spaces opens
    /// without ceremony.
    pub fn load_bank(&self, path: &Path) -> Result<Bank, FmodError> {
        let c_path = CString::new(path.to_string_lossy().as_bytes()).map_err(|_| FmodError::Call {
            call: "FMOD_Studio_System_LoadBankFile",
            code: 31, // FMOD_ERR_INVALID_PARAM: an interior NUL never reaches FMOD
        })?;
        let mut bank: *mut c_void = std::ptr::null_mut();
        unsafe {
            check(
                "FMOD_Studio_System_LoadBankFile",
                (self.fmod.api.system_load_bank_file)(self.raw, c_path.as_ptr(), LOAD_BANK_NORMAL, &mut bank),
            )?;
        }
        Ok(Bank(bank))
    }

    /// Gives a bank back, along with every event it defined.
    pub fn unload_bank(&self, bank: Bank) -> Result<(), FmodError> {
        unsafe { check("FMOD_Studio_Bank_Unload", (self.fmod.api.bank_unload)(bank.0)) }
    }

    /// Must be called regularly: FMOD does its mixing bookkeeping and frees
    /// stopped instances here (FMOD§4.3).
    pub fn update(&self) -> Result<(), FmodError> {
        unsafe { check("FMOD_Studio_System_Update", (self.fmod.api.system_update)(self.raw)) }
    }

    pub fn event(&self, guid: &Guid) -> Result<EventDesc, FmodError> {
        let mut desc: *mut c_void = std::ptr::null_mut();
        unsafe {
            check(
                "FMOD_Studio_System_GetEventByID",
                (self.fmod.api.system_get_event_by_id)(self.raw, guid, &mut desc),
            )?;
        }
        Ok(EventDesc(desc))
    }

    /// Every parameter the event exposes, in declaration order.
    ///
    /// Sorting them into roles is `params::classify`'s job, not this one's.
    pub fn parameters(&self, desc: EventDesc) -> Result<Vec<ParamInfo>, FmodError> {
        let mut count: c_int = 0;
        unsafe {
            check(
                "FMOD_Studio_EventDescription_GetParameterCount",
                (self.fmod.api.desc_get_parameter_count)(desc.0, &mut count),
            )?;
        }

        let mut out = Vec::with_capacity(count.max(0) as usize);
        for index in 0..count {
            let mut buffer = [0u8; PARAM_DESC_BUFFER];
            unsafe {
                check(
                    "FMOD_Studio_EventDescription_GetParameterByIndex",
                    (self.fmod.api.desc_get_parameter_by_index)(desc.0, index, buffer.as_mut_ptr()),
                )?;
                // `read_unaligned` rather than a cast-and-deref: the buffer is a
                // byte array, and nothing guarantees it is aligned for a struct
                // holding a pointer.
                let raw = std::ptr::read_unaligned(buffer.as_ptr() as *const ParameterDescription);
                let name = if raw.name.is_null() {
                    String::new()
                } else {
                    CStr::from_ptr(raw.name).to_string_lossy().into_owned()
                };
                let _ = raw.default_value; // read for layout's sake; always 0.0 so far
                out.push(ParamInfo {
                    name,
                    index: raw.index,
                    min: raw.minimum,
                    max: raw.maximum,
                    kind: raw.kind,
                });
            }
        }
        Ok(out)
    }

    /// Asks for the event's samples and reports whether they are ready.
    ///
    /// Not implicit in `LoadBankFile`: without this, the first few hundred
    /// milliseconds of playback are silent while FMOD streams them in.
    pub fn load_sample_data(&self, desc: EventDesc) -> Result<(), FmodError> {
        unsafe {
            check(
                "FMOD_Studio_EventDescription_LoadSampleData",
                (self.fmod.api.desc_load_sample_data)(desc.0),
            )
        }
    }

    pub fn samples_loaded(&self, desc: EventDesc) -> Result<bool, FmodError> {
        Ok(self.sample_loading_state(desc)? == LOADING_STATE_LOADED)
    }

    /// The raw state, so a wait that gives up can say *what* it was waiting on.
    pub fn sample_loading_state(&self, desc: EventDesc) -> Result<c_int, FmodError> {
        let mut state: c_int = 0;
        unsafe {
            check(
                "FMOD_Studio_EventDescription_GetSampleLoadingState",
                (self.fmod.api.desc_get_sample_loading_state)(desc.0, &mut state),
            )?;
        }
        Ok(state)
    }

    pub fn create_instance(&self, desc: EventDesc) -> Result<EventInstance, FmodError> {
        let mut inst: *mut c_void = std::ptr::null_mut();
        unsafe {
            check(
                "FMOD_Studio_EventDescription_CreateInstance",
                (self.fmod.api.desc_create_instance)(desc.0, &mut inst),
            )?;
        }
        Ok(EventInstance(inst))
    }

    /// Sets a parameter by name.
    ///
    /// Valid on an instance that is **already playing**, which is what the rev
    /// slider of FMOD§4.4 relies on — and a different thing from setting it before
    /// `start`, which is all a fixed-value run proves.
    pub fn set_parameter(&self, inst: EventInstance, name: &str, value: f32) -> Result<(), FmodError> {
        let c_name = CString::new(name).map_err(|_| FmodError::Call {
            call: "FMOD_Studio_EventInstance_SetParameterValue",
            code: 31,
        })?;
        unsafe {
            check(
                "FMOD_Studio_EventInstance_SetParameterValue",
                (self.fmod.api.instance_set_parameter_value)(inst.0, c_name.as_ptr(), value),
            )
        }
    }

    pub fn start(&self, inst: EventInstance) -> Result<(), FmodError> {
        unsafe {
            check(
                "FMOD_Studio_EventInstance_Start",
                (self.fmod.api.instance_start)(inst.0),
            )
        }
    }

    pub fn stop(&self, inst: EventInstance) -> Result<(), FmodError> {
        unsafe {
            check(
                "FMOD_Studio_EventInstance_Stop",
                (self.fmod.api.instance_stop)(inst.0, STOP_IMMEDIATE),
            )
        }
    }

    pub fn release_instance(&self, inst: EventInstance) -> Result<(), FmodError> {
        unsafe {
            check(
                "FMOD_Studio_EventInstance_Release",
                (self.fmod.api.instance_release)(inst.0),
            )
        }
    }

    /// Inserts a small-room reverb on the master bus.
    ///
    /// Why this exists: played dry, an engine sounds like a recording rather
    /// than like a car in front of you. Assetto Corsa has no reverb to borrow —
    /// its banks contain **no snapshots at all** (0 of 3237 entries; 23 buses
    /// and 6 VCAs, nothing else) and the game picks a reverb preset in its own
    /// code. And 1.08 has no per-event reverb send to turn up:
    /// `EventInstance_SetReverbLevel` is a 2.x addition, absent from this DLL.
    ///
    /// So the room is ours to add, as an insert on the master bus. The DSP type
    /// and every parameter index below were **read back from the DLL** rather
    /// than remembered: it reports type 19 as "FMOD Reverb" and names its
    /// thirteen parameters in the order used here.
    ///
    /// `wet_db` is the only dial worth arguing about — the rest describes a
    /// room, not a taste.
    pub fn install_room_reverb(&self, master_bus: &Guid, wet_db: f32) -> Result<Reverb, FmodError> {
        // Parameter indices, as the DSP names them. Order is not an assumption.
        const DECAY_TIME: c_int = 0;
        const EARLY_DELAY: c_int = 1;
        const LATE_DELAY: c_int = 2;
        const HF_REFERENCE: c_int = 3;
        const HF_DECAY_RATIO: c_int = 4;
        const DIFFUSION: c_int = 5;
        const DENSITY: c_int = 6;
        const LOW_SHELF_FREQ: c_int = 7;
        const LOW_SHELF_GAIN: c_int = 8;
        const HIGH_CUT: c_int = 9;
        const EARLY_LATE_MIX: c_int = 10;
        const WET_LEVEL: c_int = 11;
        const DRY_LEVEL: c_int = 12;

        unsafe {
            let mut low: *mut c_void = std::ptr::null_mut();
            check(
                "FMOD_Studio_System_GetLowLevelSystem",
                (self.fmod.api.system_get_low_level)(self.raw, &mut low),
            )?;

            let group = self.bus_channel_group(master_bus)?;

            let mut dsp: *mut c_void = std::ptr::null_mut();
            check(
                "FMOD_System_CreateDSPByType",
                (self.fmod.api.create_dsp_by_type)(low, REVERB_DSP_TYPE, &mut dsp),
            )?;

            let set = |index: c_int, value: f32| {
                let rc = (self.fmod.api.dsp_set_parameter_float)(dsp, index, value);
                if rc != 0 {
                    log::warn!("fmod: reverb parameter {index} refused: {}", error_name(rc));
                }
            };
            // A small, hard-surfaced room — the studio the 3D preview shows,
            // not a hall. Short decay, early reflections favoured over the
            // tail: that is what says "indoors" without smearing the engine.
            set(DECAY_TIME, 700.0);
            set(EARLY_DELAY, 8.0);
            set(LATE_DELAY, 14.0);
            set(HF_REFERENCE, 5000.0);
            // Highs die faster than lows, as they do against any real surface.
            set(HF_DECAY_RATIO, 60.0);
            set(DIFFUSION, 100.0);
            set(DENSITY, 100.0);
            set(LOW_SHELF_FREQ, 250.0);
            set(LOW_SHELF_GAIN, 0.0);
            // Without this the tail fizzes on top of an engine that is already
            // rich up there.
            set(HIGH_CUT, 8000.0);
            set(EARLY_LATE_MIX, 70.0);
            set(WET_LEVEL, wet_db);
            // Untouched dry path: the reverb adds a room, it does not stand
            // between the listener and the engine.
            set(DRY_LEVEL, 0.0);

            check(
                "FMOD_ChannelGroup_AddDSP",
                (self.fmod.api.channel_group_add_dsp)(group, 0, dsp),
            )?;
            Ok(Reverb(dsp))
        }
    }

    /// The low-level channel group behind a Studio bus, locked into existence.
    ///
    /// A bus has no channel group until something needs one, and locking is
    /// what forces it into existence — but only from the next update, hence the
    /// short wait. The lock is never released: the group is wanted for the life
    /// of the system.
    ///
    /// A bus already locked hands its group straight back: locking it a second
    /// time is refused (code 78, measured when the output meter went onto the
    /// master bus after the reverb).
    fn bus_channel_group(&self, bus_id: &Guid) -> Result<*mut c_void, FmodError> {
        unsafe {
            let mut bus: *mut c_void = std::ptr::null_mut();
            check(
                "FMOD_Studio_System_GetBusByID",
                (self.fmod.api.system_get_bus_by_id)(self.raw, bus_id, &mut bus),
            )?;
            let mut existing: *mut c_void = std::ptr::null_mut();
            if (self.fmod.api.bus_get_channel_group)(bus, &mut existing) == 0 && !existing.is_null() {
                return Ok(existing);
            }
            check(
                "FMOD_Studio_Bus_LockChannelGroup",
                (self.fmod.api.bus_lock_channel_group)(bus),
            )?;

            let mut group: *mut c_void = std::ptr::null_mut();
            let mut last = FmodError::Call {
                call: "FMOD_Studio_Bus_GetChannelGroup",
                code: 46, // FMOD_ERR_NOTREADY, in case the loop never runs
            };
            for _ in 0..50 {
                let _ = self.update();
                let rc = (self.fmod.api.bus_get_channel_group)(bus, &mut group);
                if rc == 0 && !group.is_null() {
                    return Ok(group);
                }
                last = FmodError::Call {
                    call: "FMOD_Studio_Bus_GetChannelGroup",
                    code: rc,
                };
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            Err(last)
        }
    }

    /// Switches metering on at the head of the master bus.
    ///
    /// Exists for one diagnosis only: an event can be `Playing` as far as FMOD
    /// is concerned and still send nothing at all to the output — measured on a
    /// modded electric car whose author emptied the engine events. Without a
    /// meter that case leaves no trace anywhere, and "I hear nothing" cannot be
    /// told apart from a fault of ours after the fact.
    pub fn install_output_meter(&self, master_bus: &Guid) -> Result<Meter, FmodError> {
        let group = self.bus_channel_group(master_bus)?;
        let mut dsp: *mut c_void = std::ptr::null_mut();
        unsafe {
            check(
                "FMOD_ChannelGroup_GetDSP",
                (self.fmod.api.channel_group_get_dsp)(group, DSP_HEAD, &mut dsp),
            )?;
            // Output side only: the input of the head is the same signal
            // before its own processing, which says nothing more.
            check(
                "FMOD_DSP_SetMeteringEnabled",
                (self.fmod.api.dsp_set_metering_enabled)(dsp, 0, 1),
            )?;
        }
        Ok(Meter(dsp))
    }

    /// Loudest sample on any channel since the last reading, 0 to 1 (and a
    /// little above on a hot mix). `None` when nothing was mixed since then —
    /// no reading is not the same thing as silence.
    pub fn output_peak(&self, meter: Meter) -> Result<Option<f32>, FmodError> {
        // SAFETY: plain-old-data, filled by FMOD.
        let mut output: MeteringInfo = unsafe { std::mem::zeroed() };
        unsafe {
            check(
                "FMOD_DSP_GetMeteringInfo",
                (self.fmod.api.dsp_get_metering_info)(meter.0, std::ptr::null_mut(), &mut output),
            )?;
        }
        if output.numsamples <= 0 {
            return Ok(None);
        }
        let channels = (output.numchannels.max(0) as usize).min(output.peaklevel.len());
        Ok(Some(output.peaklevel[..channels].iter().copied().fold(0.0, f32::max)))
    }

    /// Changes how much room is mixed in, on a reverb already installed.
    pub fn set_reverb_wet(&self, reverb: Reverb, wet_db: f32) -> Result<(), FmodError> {
        const WET_LEVEL: c_int = 11;
        unsafe {
            check(
                "FMOD_DSP_SetParameterFloat",
                (self.fmod.api.dsp_set_parameter_float)(reverb.0, WET_LEVEL, wet_db),
            )
        }
    }

    /// Where the ear is. Index 0 — the only listener this app ever needs.
    pub fn set_listener(&self, attributes: &Attributes3d) -> Result<(), FmodError> {
        unsafe {
            check(
                "FMOD_Studio_System_SetListenerAttributes",
                (self.fmod.api.system_set_listener_attributes)(self.raw, 0, attributes),
            )
        }
    }

    /// Where the car is, and which way it points.
    pub fn set_instance_3d(&self, inst: EventInstance, attributes: &Attributes3d) -> Result<(), FmodError> {
        unsafe {
            check(
                "FMOD_Studio_EventInstance_Set3DAttributes",
                (self.fmod.api.instance_set_3d_attributes)(inst.0, attributes),
            )
        }
    }

    pub fn playback_state(&self, inst: EventInstance) -> Result<PlaybackState, FmodError> {
        let mut state: c_int = 0;
        unsafe {
            check(
                "FMOD_Studio_EventInstance_GetPlaybackState",
                (self.fmod.api.instance_get_playback_state)(inst.0, &mut state),
            )?;
        }
        Ok(PlaybackState::from(state))
    }
}

impl Drop for System {
    fn drop(&mut self) {
        // Releasing the system takes every bank and instance with it, so
        // nothing else needs unwinding here.
        unsafe {
            let _ = (self.fmod.api.system_release)(self.raw);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The layout correction of FMOD§2bis, frozen. If this ever fails, the struct
    /// has been "tidied" back to the plausible-but-wrong 24-byte version, and
    /// every parameter would silently read as GAME_CONTROLLED again.
    #[test]
    fn parameter_description_keeps_its_measured_layout() {
        assert_eq!(
            std::mem::size_of::<ParameterDescription>(),
            32,
            "28 bytes of fields, padded to 32"
        );

        let base = std::ptr::null::<ParameterDescription>();
        // SAFETY: offset arithmetic on a null base, never dereferenced.
        let offset = |field: *const u8| unsafe { field.offset_from(base as *const u8) };
        unsafe {
            assert_eq!(offset(std::ptr::addr_of!((*base).index) as *const u8), 8, "index at 8");
            assert_eq!(
                offset(std::ptr::addr_of!((*base).minimum) as *const u8),
                12,
                "minimum at 12"
            );
            assert_eq!(
                offset(std::ptr::addr_of!((*base).maximum) as *const u8),
                16,
                "maximum at 16"
            );
            assert_eq!(
                offset(std::ptr::addr_of!((*base).default_value) as *const u8),
                20,
                "the extra float at 20"
            );
            assert_eq!(
                offset(std::ptr::addr_of!((*base).kind) as *const u8),
                24,
                "type at 24, not 20"
            );
        }
    }

    /// A `Guid` is passed straight to `GetEventByID`, so its layout is FMOD's,
    /// not ours to rearrange.
    #[test]
    fn attributes_3d_is_forty_eight_bytes() {
        assert_eq!(
            std::mem::size_of::<Attributes3d>(),
            48,
            "FMOD_3D_ATTRIBUTES is four vectors of three floats"
        );
    }

    #[test]
    fn guid_is_sixteen_bytes() {
        assert_eq!(
            std::mem::size_of::<Guid>(),
            16,
            "FMOD_GUID is four fields totalling 16 bytes"
        );
    }

    #[test]
    fn playback_state_decodes_the_documented_values() {
        assert_eq!(PlaybackState::from(0), PlaybackState::Playing);
        assert_eq!(PlaybackState::from(2), PlaybackState::Stopped);
        assert_eq!(PlaybackState::from(3), PlaybackState::Starting);
        assert_eq!(
            PlaybackState::from(99),
            PlaybackState::Unknown(99),
            "an unknown state is kept, not guessed"
        );
    }

    /// Errors are diagnostics: they must name the call and the code, because
    /// that pair is all a bug report will carry.
    #[test]
    fn errors_name_the_failing_call() {
        let e = FmodError::Call {
            call: "FMOD_Studio_System_LoadBankFile",
            code: 54,
        };
        let text = e.to_string();
        assert!(
            text.contains("FMOD_Studio_System_LoadBankFile"),
            "names the call: {text}"
        );
        assert!(text.contains("FMOD_ERR_PLUGIN_MISSING"), "names the error: {text}");
        assert!(text.contains("54"), "keeps the raw code: {text}");
    }
}

#[cfg(test)]
mod survey {
    use super::*;
    use crate::fmod::guids::{resolve_engine_event, EngineView};
    use crate::fmod::params;

    /// Walks every installed car and reports what the native path would make of
    /// it: does an engine event resolve, does the bank load, is a rev parameter
    /// recognised. This is lot 4 of `docs/SPEC-engine-sound-fmod.md`, and its
    /// output is what gets written back into that document.
    ///
    /// Ignored like the playback test and for the same reason — it needs a real
    /// install. It plays nothing, so it is safe to run at any hour:
    ///
    /// ```text
    /// PITBOX_AC_ROOT="D:\...\assettocorsa" \
    ///   cargo test --lib fmod::sys::survey -- --ignored --nocapture
    /// ```
    /// One bank, every event it declares, and every parameter of each.
    ///
    /// The bench for "this car does something the others do not" — a CSP car
    /// with a manual starter, a turbo, an ignition switch. Plays nothing:
    ///
    /// ```text
    /// PITBOX_AC_ROOT="D:\...\assettocorsa" \
    ///   PITBOX_CAR_DIR="D:\AC-Library\cars\<mod>\<version>" \
    ///   cargo test --lib fmod::sys::survey -- --ignored --nocapture lists_one_bank
    /// ```
    #[test]
    #[ignore = "needs a real Assetto Corsa install; measurement, not a check"]
    fn lists_one_bank_s_events_and_parameters() {
        let (Ok(ac_root), Ok(car_dir)) = (std::env::var("PITBOX_AC_ROOT"), std::env::var("PITBOX_CAR_DIR")) else {
            eprintln!("PITBOX_AC_ROOT or PITBOX_CAR_DIR unset, skipping");
            return;
        };
        let ac_root = std::path::PathBuf::from(ac_root);
        let sfx = std::path::PathBuf::from(car_dir).join("sfx");

        let fmod = Fmod::load(&ac_root).expect("load the game's FMOD DLLs");
        let system = System::new(fmod).expect("create the studio system");
        let master = ac_root.join("content").join("sfx").join("common.bank");
        system.load_bank(&master).expect("load the master bank");
        let bank = crate::enginesound::find_bank(&sfx).expect("a .bank beside the GUIDs.txt");
        system.load_bank(&bank).expect("load the car bank");

        // The table next to the bank, read whole rather than looked up: the
        // point here is to see what exists, not to find something expected.
        let table = crate::fmod::guids::guid_files(&sfx, None)
            .into_iter()
            .find_map(|path| std::fs::read_to_string(path).ok())
            .expect("a GUIDs.txt beside the bank");
        let mut events: Vec<&str> = table
            .lines()
            .filter_map(|line| line.split_whitespace().nth(1))
            .filter(|path| path.starts_with("event:/"))
            .collect();
        events.sort_unstable();

        eprintln!(
            "
=== {} ===",
            bank.display()
        );
        for path in events {
            let Some((_, guid)) = crate::fmod::guids::lookup(&table, path) else {
                continue;
            };
            match system.event(&guid) {
                Ok(desc) => {
                    let found = system.parameters(desc).unwrap_or_default();
                    eprintln!("  {path}");
                    for p in &found {
                        let kind = if p.kind == params::KIND_GAME_CONTROLLED {
                            "ours"
                        } else {
                            "automatic"
                        };
                        eprintln!("      {:<24} {:>9.1}..{:<9.1} {kind}", p.name, p.min, p.max);
                    }
                    let roles = params::classify(&found);
                    eprintln!(
                        "      -> rev {:?}, throttle {:?}",
                        roles.rev.as_ref().map(|p| &p.name),
                        roles.throttle.as_ref().map(|p| &p.name)
                    );
                }
                Err(e) => eprintln!("  {path}  (not in this bank: {e})"),
            }
        }
    }

    /// The ignition event alone, at each value of its `state` parameter.
    ///
    /// The one thing no amount of reading settles: `ign_int` exposes a single
    /// `state` (0–1) and nothing says what it selects. This plays the event at
    /// 0, then at 1, announcing each — the ear decides, and FMOD§6sexies records
    /// the answer.
    ///
    /// ```text
    /// PITBOX_AC_ROOT="D:\...\assettocorsa" \
    ///   PITBOX_CAR_DIR="D:\AC-Library\cars\<mod>\<version>" \
    ///   PITBOX_AC_CAR="<car id>" \
    ///   cargo test --lib fmod::sys::survey -- --ignored --nocapture ignition_event_at
    /// ```
    #[test]
    #[ignore = "needs a real Assetto Corsa install and an audio device"]
    fn ignition_event_at_each_state() {
        let (Ok(ac_root), Ok(car_dir)) = (std::env::var("PITBOX_AC_ROOT"), std::env::var("PITBOX_CAR_DIR")) else {
            eprintln!("PITBOX_AC_ROOT or PITBOX_CAR_DIR unset, skipping");
            return;
        };
        let ac_root = std::path::PathBuf::from(ac_root);
        let car_dir = std::path::PathBuf::from(car_dir);
        let car = std::env::var("PITBOX_AC_CAR").unwrap_or_else(|_| {
            car_dir
                .parent()
                .and_then(|p| p.file_name())
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        });
        let sfx = car_dir.join("sfx");

        let Some((path, guid)) = crate::fmod::guids::resolve_ignition_event(&sfx, Some(&ac_root), &car) else {
            eprintln!("{car} has no ignition event — nothing to play");
            return;
        };

        let fmod = Fmod::load(&ac_root).expect("load the game's FMOD DLLs");
        let system = System::new(fmod).expect("create the studio system");
        let master = ac_root.join("content").join("sfx").join("common.bank");
        system.load_bank(&master).expect("load the master bank");
        let bank = crate::enginesound::find_bank(&sfx).expect("a .bank beside the GUIDs.txt");
        system.load_bank(&bank).expect("load the car bank");

        let desc = system.event(&guid).expect("the ignition event");
        system.load_sample_data(desc).expect("its samples");
        for _ in 0..100 {
            if system.samples_loaded(desc).unwrap_or(false) {
                break;
            }
            let _ = system.update();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let found = system.parameters(desc).unwrap_or_default();
        eprintln!(
            "
{path}"
        );
        for p in &found {
            eprintln!("  parameter {} {}..{}", p.name, p.min, p.max);
        }

        for state in [0.0_f32, 1.0] {
            eprintln!("  --- state = {state} ---");
            let instance = system.create_instance(desc).expect("an instance");
            for p in found.iter().filter(|p| p.is_drivable()) {
                let _ = system.set_parameter(instance, &p.name, state.clamp(p.min, p.max));
            }
            system.start(instance).expect("play it");
            for _ in 0..150 {
                let _ = system.update();
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            let _ = system.stop(instance);
            let _ = system.update();
            let _ = system.release_instance(instance);
            std::thread::sleep(std::time::Duration::from_millis(600));
        }
    }

    #[test]
    #[ignore = "needs a real Assetto Corsa install; measurement, not a check"]
    fn surveys_every_installed_car() {
        let Ok(ac_root) = std::env::var("PITBOX_AC_ROOT") else {
            eprintln!("PITBOX_AC_ROOT unset — nothing to survey, skipping");
            return;
        };
        let ac_root = std::path::PathBuf::from(ac_root);
        let cars_dir = ac_root.join("content").join("cars");

        let fmod = Fmod::load(&ac_root).expect("load the game's FMOD DLLs");
        let system = System::new(fmod).expect("create the studio system");
        let master = ac_root.join("content").join("sfx").join("common.bank");
        system.load_bank(&master).expect("load the master bank");

        let mut cars: Vec<_> = std::fs::read_dir(&cars_dir)
            .expect("read content/cars")
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        cars.sort();

        let (mut total, mut no_event, mut no_bank) = (0, 0, 0);
        let (mut bank_failed, mut event_failed) = (0, 0);
        let (mut with_rev, mut with_throttle, mut played_blind) = (0, 0, 0);
        let mut own_table = 0;
        let mut rev_names: std::collections::BTreeMap<String, usize> = Default::default();
        let mut failures: Vec<String> = Vec::new();

        for car in &cars {
            let car_id = car.file_name().unwrap().to_string_lossy().to_string();
            let sfx = car.join("sfx");
            if !sfx.is_dir() {
                continue;
            }
            total += 1;
            if sfx.join("GUIDs.txt").is_file() {
                own_table += 1;
            }

            let Some((_, guid)) = resolve_engine_event(&sfx, Some(&ac_root), &car_id, EngineView::Exterior) else {
                no_event += 1;
                continue;
            };
            // The same picker the app uses, on purpose: a survey that chose
            // banks differently from production would measure the wrong thing.
            let Some(bank) = crate::enginesound::find_bank(&sfx) else {
                no_bank += 1;
                continue;
            };

            let handle = match system.load_bank(&bank) {
                Ok(h) => h,
                Err(e) => {
                    bank_failed += 1;
                    failures.push(format!("{car_id}: bank refused — {e}"));
                    continue;
                }
            };

            match system.event(&guid).and_then(|d| system.parameters(d)) {
                Ok(parameters) => {
                    let roles = params::classify(&parameters);
                    match &roles.rev {
                        Some(p) => {
                            with_rev += 1;
                            *rev_names.entry(p.name.clone()).or_default() += 1;
                        }
                        // Still playable — it just cannot be revved (FMOD§2.4).
                        None => played_blind += 1,
                    }
                    if roles.throttle.is_some() {
                        with_throttle += 1;
                    }
                }
                Err(e) => {
                    event_failed += 1;
                    failures.push(format!("{car_id}: event unreachable — {e}"));
                }
            }

            let _ = system.unload_bank(handle);
            let _ = system.update();
        }

        let pct = |n: usize| {
            if total == 0 {
                0.0
            } else {
                n as f32 * 100.0 / total as f32
            }
        };
        eprintln!("\n=== corpus: {total} cars with an sfx/ folder ===");
        eprintln!("  own GUIDs.txt            {own_table:4}  ({:.0} %)", pct(own_table));
        eprintln!("  no engine event          {no_event:4}");
        eprintln!("  no .bank                 {no_bank:4}");
        eprintln!("  bank refused by FMOD     {bank_failed:4}");
        eprintln!("  event unreachable        {event_failed:4}");
        eprintln!("  rev parameter found      {with_rev:4}  ({:.0} %)", pct(with_rev));
        eprintln!(
            "  throttle parameter found {with_throttle:4}  ({:.0} %)",
            pct(with_throttle)
        );
        eprintln!("  playable but not revvable{played_blind:4}");
        eprintln!("  rev parameter names: {rev_names:?}");
        if !failures.is_empty() {
            eprintln!("\n  failures ({}):", failures.len());
            for f in failures.iter().take(40) {
                eprintln!("    {f}");
            }
        }
    }
}
