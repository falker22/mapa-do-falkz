/// Whether the system's own animations are on.
#[cfg(windows)]
pub fn animations_on() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
    let mut on: windows_sys::core::BOOL = 1;
    // SAFETY: a BOOL's room for the answer, as SPI_GETCLIENTAREAANIMATION wants.
    let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
    read == 0 || on != 0
}

#[cfg(not(windows))]
pub fn animations_on() -> bool {
    true
}

/// Whether the system is in Portuguese; every other language gets English.
#[cfg(windows)]
pub fn portuguese() -> bool {
    use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
    // SAFETY: no arguments.
    (unsafe { GetUserDefaultUILanguage() } & 0x3FF) == 0x16
}

#[cfg(not(windows))]
pub fn portuguese() -> bool {
    ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|v| std::env::var(v).ok().filter(|v| !v.is_empty()))
        .is_some_and(|v| v.to_ascii_lowercase().starts_with("pt"))
}
