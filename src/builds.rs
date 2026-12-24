//! Where the build this process belongs to keeps its data.
//!
//! The builds descend from the same layer: their launchers hand the program its data folder in a
//! variable of their own name (`CLANCY_DATA_DIR`, `LARP_DATA_DIR`, `JAXE_DATA_DIR`...), so any
//! variable that ends in `_DATA_DIR` is looked at. Without one, the `data` folder beside the
//! program (or beside its `bin`), then the one in `%LOCALAPPDATA%` under the program's name.
//! PengVIn (Linux) has its own places, see [`data_dir`].
//! A folder counts only when it holds `saves`, or `<title id>\saves`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

fn title_id(name: &str) -> bool {
    name.len() == 8 && name.bytes().all(|b| b.is_ascii_hexdigit())
}

/// The folders under `data` that hold a title's `saves` (itself, or one named by a title's id).
pub fn titles(data: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if data.join("saves").is_dir() {
        out.push(data.to_path_buf());
    }
    for e in std::fs::read_dir(data).into_iter().flatten().flatten() {
        if title_id(&e.file_name().to_string_lossy()) && e.path().join("saves").is_dir() {
            out.push(e.path());
        }
    }
    out
}

/// The data folders to look at, the build's own word first.
fn candidates(vars: impl Iterator<Item = (OsString, OsString)>, exe: Option<&Path>, local: Option<&Path>) -> Vec<PathBuf> {
    let mut told: Vec<PathBuf> = vars
        .filter(|(k, v)| k.to_string_lossy().to_ascii_uppercase().ends_with("_DATA_DIR") && !v.is_empty())
        .map(|(_, v)| PathBuf::from(v))
        .collect();
    told.sort();
    told.dedup();
    let mut out = told;
    if let Some(exe) = exe {
        out.extend(exe.ancestors().skip(1).take(2).map(|d| d.join("data")));
        if let (Some(local), Some(stem)) = (local, exe.file_stem()) {
            out.push(local.join(stem).join("data"));
        }
    }
    out
}

/// The title folders of the first data folder that has any: never two builds' mixed.
pub fn title_dirs() -> Vec<PathBuf> {
    data_dir().map(|d| titles(&d)).unwrap_or_default()
}

#[cfg(not(windows))]
pub fn data_dir() -> Option<PathBuf> {
    // PengVIn holds `<saves>/<title id>/instance.lock` open while it plays: that is the folder in
    // use, wherever the player put it. Else its usual place.
    let held = std::fs::read_dir("/proc/self/fd").into_iter().flatten().flatten().find_map(|e| {
        let to = std::fs::read_link(e.path()).ok()?;
        let title = to.parent()?;
        (to.file_name()? == "instance.lock" && title_id(&title.file_name()?.to_string_lossy())).then(|| title.parent().map(Path::to_path_buf))?
    });
    let data = crate::paths::xdg("XDG_DATA_HOME", ".local/share").join("PengVIn");
    let told = candidates(std::env::vars_os().filter(|(k, _)| k == "TESTE_DATA_DIR"), None, None);
    told.into_iter().chain(held).chain([data.join("saves"), data]).find(|d| !titles(d).is_empty())
}

#[cfg(windows)]
pub fn data_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok();
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    candidates(std::env::vars_os(), exe.as_deref(), local.as_deref()).into_iter().find(|d| !titles(d).is_empty())
}

/// The log of a build that writes the camera's place and the game's events in it (Mixed).
pub fn play_log() -> Option<PathBuf> {
    let log = data_dir()?.parent()?.join("logs").join("play.log");
    log.is_file().then_some(log)
}

/// The game's achievements where a build keeps them beside the save: `achievements.json`
/// (`"<id>": { "percent": n`) or `achievements.txt` (`<id> <percent>`).
pub fn stored_achievements() -> Vec<(u32, u32)> {
    // PengVIn's own file, in its state folder.
    #[cfg(not(windows))]
    if let Ok(text) = std::fs::read_to_string(crate::paths::xdg("XDG_STATE_HOME", ".local/state").join("PengVIn").join("achievements.json")) {
        return from_json(&text);
    }
    title_dirs()
        .iter()
        .find_map(|t| {
            let json = std::fs::read_to_string(t.join("achievements.json")).ok().map(|s| from_json(&s)).filter(|v| !v.is_empty());
            json.or_else(|| std::fs::read_to_string(t.join("achievements.txt")).ok().map(|s| from_txt(&s)).filter(|v| !v.is_empty()))
        })
        .unwrap_or_default()
}

fn from_txt(text: &str) -> Vec<(u32, u32)> {
    text.lines()
        .filter_map(|l| {
            let mut p = l.trim_start_matches('\u{feff}').split_whitespace();
            Some((p.next()?.parse().ok()?, p.next()?.parse::<u32>().ok()?.min(100)))
        })
        .filter(|(id, _)| *id > 0)
        .collect()
}

fn from_json(text: &str) -> Vec<(u32, u32)> {
    let Some((_, entries)) = text.split_once("\"entries\"") else { return Vec::new() };
    let mut out = Vec::new();
    for part in entries.split('}') {
        let Some((head, body)) = part.split_once("\"percent\"").or_else(|| part.split_once("\"progress\"")) else { continue };
        let id = head.split('"').skip(1).step_by(2).find_map(|s| s.parse().ok());
        let pct = body.trim_start_matches([':', ' ']).split(|c: char| !c.is_ascii_digit()).next().and_then(|s| s.parse::<u32>().ok());
        if let (Some(id), Some(pct)) = (id, pct) {
            out.push((id, pct.min(100)));
        }
    }
    out
}

/// The first time, what was marked by hand in Mixed's own map is brought over (its small files,
/// not its pictures); the originals stay as they are.
pub fn bring_marks(to: &Path) {
    if to.exists() {
        return;
    }
    let exe = std::env::current_exe().ok();
    let roots = data_dir().and_then(|d| d.parent().map(Path::to_path_buf)).into_iter().chain(exe.iter().flat_map(|e| e.ancestors().skip(1).take(2).map(Path::to_path_buf)));
    for from in roots.map(|r| r.join("mapa")).filter(|m| m.is_dir()) {
        let _ = std::fs::create_dir_all(to);
        for e in std::fs::read_dir(&from).into_iter().flatten().flatten() {
            if e.metadata().is_ok_and(|m| m.is_file() && m.len() < 4 << 20) {
                let _ = std::fs::copy(e.path(), to.join(e.file_name()));
            }
        }
        return;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn every_builds_variable_is_taken_before_the_folders_beside_the_program() {
        let vars = [("LARP_DATA_DIR", "D:\\v\\data"), ("PATH", "x"), ("ANOTHER_DATA_DIR", "")].map(|(a, b)| (a.into(), b.into()));
        let got = candidates(vars.into_iter(), Some(Path::new("C:\\b\\bin\\vodka.exe")), Some(Path::new("C:\\l")));
        assert_eq!(got, ["D:\\v\\data", "C:\\b\\bin\\data", "C:\\b\\data", "C:\\l\\vodka\\data"].map(PathBuf::from));
    }

    #[test]
    fn a_title_folder_needs_its_saves() {
        let d = std::env::temp_dir().join(format!("falkz-titles-{}", std::process::id()));
        std::fs::create_dir_all(d.join("7952987A").join("saves")).unwrap();
        std::fs::create_dir_all(d.join("backup").join("saves")).unwrap();
        std::fs::create_dir_all(d.join("00000000")).unwrap();
        assert_eq!(titles(&d), [d.join("7952987A")]);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn both_achievement_files_read_the_same() {
        let json = "{\n \"schema\": 1,\n \"title_id\": \"7952987A\",\n \"entries\": {\n  \"1\": { \"percent\": 100, \"unlocked_at\": 5, \"imported\": false },\n  \"30\": { \"percent\": 12, \"unlocked_at\": null, \"imported\": true }\n }\n}\n";
        assert_eq!(from_json(json), [(1, 100), (30, 12)]);
        assert_eq!(from_txt("\u{feff}1\t100\r\n# x\r\n30 12\r\n"), [(1, 100), (30, 12)]);
        let pengvin = "{\n  \"entries\": {\n    \"1\": {\n      \"unlocked\": true,\n      \"unlocked_at\": 5,\n      \"progress\": 100\n    },\n    \"30\": {\n      \"unlocked\": false,\n      \"unlocked_at\": 0,\n      \"progress\": 12\n    }\n  }\n}";
        assert_eq!(from_json(pengvin), [(1, 100), (30, 12)]);
        assert!(from_json("{}").is_empty());
    }
}
