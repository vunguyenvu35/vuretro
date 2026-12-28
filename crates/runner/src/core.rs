//! Dynamic loading of a libretro core (.dylib / .dll / .so).

use crate::battery::Battery;
use anyhow::{bail, Context, Result};
use libloading::Library;
use libretro_sys::*;
use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::os::raw::{c_uint, c_void};
use std::path::Path;
use std::time::Instant;
use vuretro_play::ports::Autosave;

type FnVoid = unsafe extern "C" fn();
type FnApiVersion = unsafe extern "C" fn() -> c_uint;
type FnSystemInfo = unsafe extern "C" fn(*mut retro_system_info);
type FnAvInfo = unsafe extern "C" fn(*mut retro_system_av_info);
type FnLoadGame = unsafe extern "C" fn(*const retro_game_info) -> bool;
type FnSerializeSize = unsafe extern "C" fn() -> usize;
type FnSerialize = unsafe extern "C" fn(*mut c_void, usize) -> bool;
type FnUnserialize = unsafe extern "C" fn(*const c_void, usize) -> bool;
type FnSetPortDevice = unsafe extern "C" fn(c_uint, c_uint);
type FnMemData = unsafe extern "C" fn(c_uint) -> *mut c_void;
type FnMemSize = unsafe extern "C" fn(c_uint) -> usize;
type FnCheatReset = unsafe extern "C" fn();
type FnCheatSet = unsafe extern "C" fn(c_uint, bool, *const std::os::raw::c_char);

pub struct SystemInfo {
    pub name: String,
    pub version: String,
    pub extensions: String,
    pub need_fullpath: bool,
}

/// A loaded core. Field order matters: `_lib` must drop last.
pub struct Core {
    retro_deinit: FnVoid,
    retro_run: FnVoid,
    retro_reset: FnVoid,
    retro_unload_game: FnVoid,
    retro_get_system_av_info: FnAvInfo,
    retro_load_game: FnLoadGame,
    retro_serialize_size: FnSerializeSize,
    retro_serialize: FnSerialize,
    retro_unserialize: FnUnserialize,
    retro_set_controller_port_device: FnSetPortDevice,
    retro_get_memory_data: FnMemData,
    retro_get_memory_size: FnMemSize,
    /// Cheats are optional in libretro: not every core has these.
    retro_cheat_reset: Option<FnCheatReset>,
    retro_cheat_set: Option<FnCheatSet>,
    pub info: SystemInfo,
    game_loaded: bool,
    /// The saved game on the disk, once it was loaded or first written.
    battery: RefCell<Option<Battery>>,
    // Keeps ROM bytes alive for cores that don't need a full path.
    _rom_data: Option<Vec<u8>>,
    _rom_path: Option<CString>,
    _lib: Library,
}

/// Whether a game of this core may carry on from where it was left (S11).
///
/// On Dreamcast all games share one memory card and a state holds the whole card, so an old state
/// would bring back old saves of every game. Whether that is so for GameCube is not known.
pub fn carries_on(core_stem: &str) -> bool {
    !["flycast", "dolphin"]
        .iter()
        .any(|core| core_stem.starts_with(core))
}

unsafe fn sym<T: Copy>(lib: &Library, name: &str) -> Result<T> {
    let s: libloading::Symbol<T> = lib
        .get(name.as_bytes())
        .with_context(|| format!("core is missing symbol {name}"))?;
    Ok(*s)
}

fn cstr(p: *const std::os::raw::c_char) -> String {
    if p.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
    }
}

impl Core {
    /// Load the core library and register frontend callbacks.
    pub fn load(path: &Path) -> Result<Self> {
        unsafe {
            let lib = Library::new(path)
                .with_context(|| format!("cannot load core {}", path.display()))?;

            let api: FnApiVersion = sym(&lib, "retro_api_version")?;
            if api() != RETRO_API_VERSION {
                bail!("unsupported libretro API version {}", api());
            }

            // Callbacks must be set before retro_init (environment) per spec.
            let set_env: unsafe extern "C" fn(retro_environment_t) =
                sym(&lib, "retro_set_environment")?;
            let set_video: unsafe extern "C" fn(retro_video_refresh_t) =
                sym(&lib, "retro_set_video_refresh")?;
            let set_audio: unsafe extern "C" fn(retro_audio_sample_t) =
                sym(&lib, "retro_set_audio_sample")?;
            let set_audio_batch: unsafe extern "C" fn(retro_audio_sample_batch_t) =
                sym(&lib, "retro_set_audio_sample_batch")?;
            let set_poll: unsafe extern "C" fn(retro_input_poll_t) =
                sym(&lib, "retro_set_input_poll")?;
            let set_state: unsafe extern "C" fn(retro_input_state_t) =
                sym(&lib, "retro_set_input_state")?;

            set_env(crate::frontend::environment_cb);
            set_video(crate::frontend::video_cb);
            set_audio(crate::frontend::audio_sample_cb);
            set_audio_batch(crate::frontend::audio_batch_cb);
            set_poll(crate::frontend::input_poll_cb);
            set_state(crate::frontend::input_state_cb);

            let get_info: FnSystemInfo = sym(&lib, "retro_get_system_info")?;
            let mut raw = std::mem::zeroed::<retro_system_info>();
            get_info(&mut raw);
            let info = SystemInfo {
                name: cstr(raw.library_name),
                version: cstr(raw.library_version),
                extensions: cstr(raw.valid_extensions),
                need_fullpath: raw.need_fullpath,
            };

            let retro_init: FnVoid = sym(&lib, "retro_init")?;
            retro_init();

            Ok(Core {
                retro_deinit: sym(&lib, "retro_deinit")?,
                retro_run: sym(&lib, "retro_run")?,
                retro_reset: sym(&lib, "retro_reset")?,
                retro_unload_game: sym(&lib, "retro_unload_game")?,
                retro_get_system_av_info: sym(&lib, "retro_get_system_av_info")?,
                retro_load_game: sym(&lib, "retro_load_game")?,
                retro_serialize_size: sym(&lib, "retro_serialize_size")?,
                retro_serialize: sym(&lib, "retro_serialize")?,
                retro_unserialize: sym(&lib, "retro_unserialize")?,
                retro_set_controller_port_device: sym(&lib, "retro_set_controller_port_device")?,
                retro_get_memory_data: sym(&lib, "retro_get_memory_data")?,
                retro_get_memory_size: sym(&lib, "retro_get_memory_size")?,
                retro_cheat_reset: sym(&lib, "retro_cheat_reset").ok(),
                retro_cheat_set: sym(&lib, "retro_cheat_set").ok(),
                info,
                game_loaded: false,
                battery: RefCell::new(None),
                _rom_data: None,
                _rom_path: None,
                _lib: lib,
            })
        }
    }

    pub fn load_game(&mut self, rom: &Path) -> Result<retro_system_av_info> {
        let path_c = CString::new(rom.to_string_lossy().as_bytes())?;
        let data = if self.info.need_fullpath {
            None
        } else {
            Some(std::fs::read(rom).with_context(|| format!("cannot read {}", rom.display()))?)
        };
        let game = retro_game_info {
            path: path_c.as_ptr(),
            data: data
                .as_ref()
                .map_or(std::ptr::null(), |d| d.as_ptr() as *const c_void),
            size: data.as_ref().map_or(0, |d| d.len()),
            meta: std::ptr::null(),
        };
        let ok = unsafe { (self.retro_load_game)(&game) };
        if !ok {
            bail!(
                "core refused to load {} (missing BIOS or unsupported file?)",
                rom.display()
            );
        }
        self._rom_data = data;
        self._rom_path = Some(path_c);
        self.game_loaded = true;
        unsafe {
            for port in 0..crate::frontend::MAX_PORTS as u32 {
                (self.retro_set_controller_port_device)(port, RETRO_DEVICE_JOYPAD);
            }
        }
        Ok(self.av_info())
    }

    /// The video and audio the core produces now. Some cores (MAME) only know the real picture
    /// size and sound rate once they have run a frame, so this is asked again after one.
    pub fn av_info(&self) -> retro_system_av_info {
        let mut av = retro_system_av_info::default();
        unsafe { (self.retro_get_system_av_info)(&mut av) };
        av
    }

    pub fn run(&self) {
        unsafe { (self.retro_run)() }
    }

    pub fn reset(&self) {
        unsafe { (self.retro_reset)() }
    }

    /// Replace the core's cheats by `codes`. Returns how many were handed over, or `None`
    /// when the core has no cheat support.
    pub fn set_cheats(&self, codes: &[String]) -> Option<usize> {
        let (reset, set) = (self.retro_cheat_reset?, self.retro_cheat_set?);
        unsafe {
            reset();
            let mut n = 0;
            for (i, code) in codes.iter().enumerate() {
                if let Ok(c) = CString::new(code.as_str()) {
                    set(i as c_uint, true, c.as_ptr());
                    n += 1;
                }
            }
            Some(n)
        }
    }

    pub fn save_state(&self) -> Option<Vec<u8>> {
        unsafe {
            let size = (self.retro_serialize_size)();
            if size == 0 {
                return None;
            }
            let mut buf = vec![0u8; size];
            (self.retro_serialize)(buf.as_mut_ptr() as *mut c_void, size).then_some(buf)
        }
    }

    /// Battery-backed save RAM of the loaded game: where it is and its size, which can change
    /// while the game runs: 0 bytes are an erased save. `None` when the core does not say where it
    /// is, which says nothing about the save.
    fn sram(&self) -> Option<&[u8]> {
        unsafe {
            let size = (self.retro_get_memory_size)(RETRO_MEMORY_SAVE_RAM);
            let ptr = (self.retro_get_memory_data)(RETRO_MEMORY_SAVE_RAM) as *const u8;
            // SAFETY: the core owns `size` valid bytes at `ptr` while the game is loaded, and it
            // does not run while they are read.
            (!ptr.is_null()).then(|| std::slice::from_raw_parts(ptr, size))
        }
    }

    /// Copy the saved game into the core's save RAM. Returns bytes copied (0 if none).
    pub fn load_sram(&mut self, mut battery: Battery) -> usize {
        let size = self.sram().map_or(0, <[u8]>::len);
        let mut n = 0;
        if let (Some(data), true) = (battery.to_load(), size > 0) {
            n = size.min(data.len());
            // SAFETY: see `sram`.
            unsafe {
                let ptr = (self.retro_get_memory_data)(RETRO_MEMORY_SAVE_RAM) as *mut u8;
                std::ptr::copy_nonoverlapping(data.as_ptr(), ptr, n);
            }
        }
        battery.loaded(self.sram().unwrap_or_default());
        self.battery = RefCell::new(Some(battery));
        n
    }

    /// Write the core's save RAM to `path` if the game changed it. Returns bytes written.
    pub fn save_sram(&self, path: &Path) -> Result<usize> {
        self.with_battery(path, 0, Battery::save)
    }

    /// Look at the core's save RAM, and write it to `path` when the game is done with it.
    pub fn autosave_sram(&self, path: &Path, now: Instant) -> Result<Autosave> {
        self.with_battery(path, Autosave::Waiting, |battery, ram| {
            battery.look(ram, now)
        })
    }

    /// `act` with the core's save RAM, or `without` when it does not say where that is.
    fn with_battery<T>(
        &self,
        path: &Path,
        without: T,
        act: impl FnOnce(&mut Battery, &[u8]) -> std::io::Result<T>,
    ) -> Result<T> {
        let ram = self.sram();
        let mut battery = self.battery.borrow_mut();
        let battery = match &mut *battery {
            Some(b) => b,
            // nothing was loaded into this core: what it has now counts as changed
            none => none.insert(Battery::open(path, &path.to_string_lossy())?),
        };
        let ram = match ram {
            Some(ram) => ram,
            // none now and none before: as if it were empty
            None if battery.is_without_memory() => &[],
            None => return Ok(without),
        };
        act(battery, ram).with_context(|| format!("cannot write {}", path.display()))
    }

    /// Whether the core lets us save for it, as far as is known at the start.
    pub fn has_save_memory(&self) -> bool {
        self.sram().is_some_and(|ram| !ram.is_empty())
    }

    pub fn load_state(&self, data: &[u8]) -> bool {
        unsafe { (self.retro_unserialize)(data.as_ptr() as *const c_void, data.len()) }
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        unsafe {
            if self.game_loaded {
                (self.retro_unload_game)();
            }
            (self.retro_deinit)();
        }
    }
}

#[cfg(test)]
mod tests {
    // B27 (07i)
    #[test]
    fn dreamcast_and_gamecube_never_carry_on() {
        for core in ["flycast_libretro", "dolphin_libretro"] {
            assert!(!super::carries_on(core), "{core}");
        }
        for core in ["snes9x_libretro", "yabause_libretro", ""] {
            assert!(super::carries_on(core), "{core}");
        }
    }
}
