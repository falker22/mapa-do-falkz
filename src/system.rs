/// Whether Windows' own animations are on.
pub fn animations_on() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW};
    let mut on: windows_sys::core::BOOL = 1;
    // SAFETY: a BOOL's room for the answer, as SPI_GETCLIENTAREAANIMATION wants.
    let read = unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
    read == 0 || on != 0
}

/// Whether Windows is in Portuguese; every other language gets English.
pub fn portuguese() -> bool {
    use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
    // SAFETY: no arguments.
    (unsafe { GetUserDefaultUILanguage() } & 0x3FF) == 0x16
}
