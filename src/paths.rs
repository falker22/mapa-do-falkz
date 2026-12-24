//! The mod's own folder (`%LOCALAPPDATA%\MapaDoFalkz`, one for all builds), its log and settings.

use std::io::Write;
use std::path::PathBuf;

#[cfg(windows)]
pub fn home() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map_or_else(std::env::temp_dir, PathBuf::from).join("MapaDoFalkz")
}

#[cfg(not(windows))]
pub fn home() -> PathBuf {
    xdg("XDG_DATA_HOME", ".local/share").join("MapaDoFalkz")
}

/// One of the desktop's folders, or its place in the home folder.
#[cfg(not(windows))]
pub fn xdg(variable: &str, fallback: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| std::env::var_os("HOME").map_or_else(std::env::temp_dir, PathBuf::from).join(fallback))
}

/// Opens a page or a folder with the system's own program.
#[cfg(not(windows))]
pub fn open(target: &str) {
    if let Ok(mut child) = std::process::Command::new("xdg-open").arg(target).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn() {
        std::thread::spawn(move || child.wait());
    }
}

/// Opens a page or a folder with the system's own program.
#[cfg(windows)]
pub fn open(target: &str) {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (verb, what) = (wide("open"), wide(target));
    // SAFETY: terminated strings.
    unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), what.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
}

/// A line in `log.txt`, started over past 256 KB. No path of the player's goes in it.
pub fn log(line: &str) {
    let path = home().join("log.txt");
    let _ = std::fs::create_dir_all(home());
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > 256 << 10) {
        let _ = std::fs::remove_file(&path);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{} {line}", crate::mapa::util::stamp());
    }
}

/// The key that shows and hides the window: `tecla=F7` in `config.ini` (F1 to F12), F7 without it.
pub fn key() -> u16 {
    let path = home().join("config.ini");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        let _ = std::fs::create_dir_all(home());
        let _ = std::fs::write(&path, "; F1 a F12 / F1 to F12\r\ntecla=F7\r\n");
        String::new()
    });
    key_of(&text)
}

fn key_of(text: &str) -> u16 {
    let n = text.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        k.trim().eq_ignore_ascii_case("tecla").then_some(())?;
        v.trim().to_ascii_uppercase().strip_prefix('F')?.parse::<u16>().ok()
    });
    0x6F + n.filter(|n| (1..=12).contains(n)).unwrap_or(7)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_key_is_read_and_a_wrong_one_is_f7() {
        assert_eq!(super::key_of("; x\r\ntecla=F8\r\n"), 0x77);
        assert_eq!(super::key_of("Tecla = f12"), 0x7B);
        assert_eq!(super::key_of("tecla=F40"), 0x76);
        assert_eq!(super::key_of(""), 0x76);
    }
}
