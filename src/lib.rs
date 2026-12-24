//! Mapa do Falkz: the map of collectibles and the achievements, as one `.asi` for every build that
//! loads mods from a `mods` folder.
//!
//! It touches nothing of the game: no hook, no patch, no read of its memory. Loaded in the
//! process, it waits for the game's window, opens one of its own (minimised) on a thread of its
//! own, drawn with OpenGL, and reads the save from the folder the build keeps it in ([`builds`]).
#![cfg(windows)]

pub mod atomic;
pub mod builds;
pub mod card;
pub mod mapa;
pub mod paths;
pub mod system;
mod theme;
pub mod window;

use windows_sys::Win32::Foundation::HMODULE;

const DLL_PROCESS_ATTACH: u32 = 1;

/// # Safety
/// Called by Windows as the library is loaded.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(_module: HMODULE, reason: u32, _reserved: *mut core::ffi::c_void) -> i32 {
    if reason == DLL_PROCESS_ATTACH {
        pin();
        // Nothing else under the loader's lock: the thread starts once it is let go.
        let _ = std::thread::Builder::new().name("mapa-do-falkz".into()).spawn(|| {
            let ran = std::panic::catch_unwind(|| {
                window::wait_for_the_game();
                window::run(false)
            });
            match ran {
                Ok(Ok(())) => {}
                Ok(Err(e)) => paths::log(&format!("window: {e}")),
                Err(_) => paths::log("window: stopped by an error of its own; the game goes on"),
            }
        });
    }
    1
}

/// The library stays loaded: its threads run in it.
fn pin() {
    use windows_sys::Win32::System::LibraryLoader::{GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_PIN, GetModuleHandleExW};
    let mut module: HMODULE = std::ptr::null_mut();
    // SAFETY: an address of this library, and room for the answer.
    unsafe {
        GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_PIN, (pin as *const ()).cast(), &mut module);
    }
}
