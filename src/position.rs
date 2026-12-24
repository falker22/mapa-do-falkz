//! Where the player is, in any build: read (never written) from the game's own memory, in the
//! process the mod is loaded in. Every build runs the same game program, so the place is the same
//! in all of them; any other version of the game gives no position rather than a wrong one.
//!
//! The addresses and the layout come from sizzlins/gtavimap-native (MIT, see NOTICE), which found
//! them for version 1.0.2.1: a pointer to the local player, whose matrix is 0x40 bytes in.

/// The program's own stamp and size, version 1.0.2.1.
const TIMESTAMP: u32 = 0x6AF7_83D4;
const IMAGE_SIZE: u32 = 0x0B06_D000;
const LOCAL_PLAYER: usize = 0x0AB5_6E38;
const PED: u8 = 3;

/// Reads `buf.len()` bytes at an address of this process; false where it cannot be read (no fault).
#[cfg(windows)]
fn read(at: usize, buf: &mut [u8]) -> bool {
    use windows_sys::Win32::System::Diagnostics::Debug::ReadProcessMemory;
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut n = 0;
    // SAFETY: the system checks the address; room for `buf.len()` bytes and for the count.
    unsafe { ReadProcessMemory(GetCurrentProcess(), at as *const _, buf.as_mut_ptr().cast(), buf.len(), &mut n) != 0 && n == buf.len() }
}

#[cfg(target_os = "linux")]
fn read(at: usize, buf: &mut [u8]) -> bool {
    if let Some(done) = crate::pengvin::read(at, buf) {
        return done;
    }
    let to = libc::iovec { iov_base: buf.as_mut_ptr().cast(), iov_len: buf.len() };
    let from = libc::iovec { iov_base: at as *mut _, iov_len: buf.len() };
    // SAFETY: the kernel checks the address and answers an error where it is not readable.
    unsafe { libc::process_vm_readv(libc::getpid(), &to, 1, &from, 1, 0) == buf.len() as isize }
}

fn word(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// Whether this is the head of the game's program, version 1.0.2.1.
fn is_the_game(head: &[u8]) -> bool {
    let check = || {
        let pe = word(head, 0x3C)? as usize;
        Some(head.starts_with(b"MZ") && pe < 0x800 && head.get(pe..pe + 4)? == b"PE\0\0" && word(head, pe + 8)? == TIMESTAMP && word(head, pe + 0x50)? == IMAGE_SIZE)
    };
    check().unwrap_or(false)
}

pub fn game_at(base: usize) -> bool {
    let mut head = [0u8; 0x1000];
    read(base, &mut head) && is_the_game(&head)
}

/// The places in this process where the game's program is. There may be two: VODKA keeps a second,
/// idle one, whose player never comes.
#[cfg(windows)]
pub fn games() -> Vec<usize> {
    use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_GUARD, PAGE_NOACCESS, VirtualQuery};
    let (mut found, mut at) = (Vec::new(), 0x1_0000usize);
    while at < 0x7FFF_FFFF_0000 {
        // SAFETY: a structure of the size told.
        let region = unsafe {
            let mut m: MEMORY_BASIC_INFORMATION = std::mem::zeroed();
            if VirtualQuery(at as *const _, &mut m, size_of::<MEMORY_BASIC_INFORMATION>()) == 0 {
                break;
            }
            m
        };
        let base = region.BaseAddress as usize;
        if region.State == MEM_COMMIT && region.Protect & (PAGE_GUARD | PAGE_NOACCESS) == 0 && region.BaseAddress == region.AllocationBase && game_at(base) {
            found.push(base);
        }
        let Some(next) = base.checked_add(region.RegionSize).filter(|n| *n > at) else { break };
        at = next;
    }
    found
}

/// Where PengVIn put the game, if it is that version.
#[cfg(target_os = "linux")]
static TOLD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Takes PengVIn's word for where the game is and which one; false if it is another version.
#[cfg(target_os = "linux")]
pub fn told(base: usize, timestamp: u32, size: u32) -> bool {
    let known = (timestamp, size) == (TIMESTAMP, IMAGE_SIZE);
    TOLD.store(if known { base } else { 0 }, std::sync::atomic::Ordering::Relaxed);
    known
}

#[cfg(target_os = "linux")]
pub fn games() -> Vec<usize> {
    Some(TOLD.load(std::sync::atomic::Ordering::Relaxed)).filter(|b| *b != 0).into_iter().collect()
}

/// The player's place in the game's metres, from the game at `base`; `None` in menus and loads.
pub fn player(base: usize) -> Option<[f32; 3]> {
    let mut p = [0u8; 8];
    read(base + LOCAL_PLAYER, &mut p).then_some(())?;
    let ped = u64::from_le_bytes(p);
    if ped < 0x1_0000 || ped >> 47 != 0 || ped & 3 != 0 {
        return None;
    }
    let mut body = [0u8; 0x80];
    (read(ped as usize, &mut body) && body[0x30] == PED).then_some(())?;
    place(&body[0x40..])
}

/// A matrix of three unit axes, then the place inside a square of 32 m, the height, and which
/// square it is (two signed 16-bit counts). Anything that is not one is refused.
fn place(m: &[u8]) -> Option<[f32; 3]> {
    let f = |at: usize| Some(f32::from_le_bytes(m.get(at..at + 4)?.try_into().ok()?));
    let square = |at: usize| Some(f32::from(i16::from_le_bytes(m.get(at..at + 2)?.try_into().ok()?)));
    let axis = |at: usize| Some([f(at)?, f(at + 4)?, f(at + 8)?]);
    let axes = [axis(0)?, axis(16)?, axis(32)?];
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    for i in 0..3 {
        for j in 0..=i {
            let off = (dot(axes[i], axes[j]) - f32::from(u8::from(i == j))).abs();
            if off.is_nan() || off > if i == j { 0.15 } else { 0.08 } {
                return None;
            }
        }
    }
    let at = [square(60)? * 32.0 + f(48)?, square(62)? * 32.0 + f(52)?, f(56)?];
    // On the map, and not a matrix nobody filled in yet.
    let inside = at[0].abs() <= 16384.0 && at[1].abs() <= 16384.0 && (-500.0..=5000.0).contains(&at[2]);
    (inside && at != [0.0; 3]).then_some(at)
}

/// A game's program in this process's memory with a player in it, for the tests.
#[doc(hidden)]
pub fn stand_in(x: f32, y: f32, z: f32) -> usize {
    use std::alloc::{Layout, alloc_zeroed, handle_alloc_error};
    let layout = Layout::from_size_align(IMAGE_SIZE as usize, 0x1_0000).unwrap();
    // SAFETY: a size that is not 0; zeroed bytes; every write below is inside it. Never freed.
    unsafe {
        let base = alloc_zeroed(layout);
        if base.is_null() {
            handle_alloc_error(layout);
        }
        let put = |at: usize, b: &[u8]| std::ptr::copy_nonoverlapping(b.as_ptr(), base.add(at), b.len());
        put(0, b"MZ");
        put(0x3C, &0x80u32.to_le_bytes());
        put(0x80, b"PE\0\0");
        put(0x88, &TIMESTAMP.to_le_bytes());
        put(0xD0, &IMAGE_SIZE.to_le_bytes());
        put(LOCAL_PLAYER, &(base as u64 + 0x2000).to_le_bytes());
        put(0x2030, &[PED]);
        put(0x2040, &matrix(x, y, z));
        base as usize
    }
}

fn matrix(x: f32, y: f32, z: f32) -> [u8; 64] {
    let mut m = [0u8; 64];
    for i in 0..3 {
        m[i * 20..i * 20 + 4].copy_from_slice(&1.0f32.to_le_bytes());
    }
    let (sx, sy) = ((x / 32.0).round(), (y / 32.0).round());
    for (at, v) in [(48, x - sx * 32.0), (52, y - sy * 32.0), (56, z)] {
        m[at..at + 4].copy_from_slice(&v.to_le_bytes());
    }
    m[60..62].copy_from_slice(&(sx as i16).to_le_bytes());
    m[62..64].copy_from_slice(&(sy as i16).to_le_bytes());
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_real_players_matrix_gives_the_place() {
        // Read in the game at Key Lento (gtavimap-native's own capture).
        let mut m = [0u8; 64];
        let rows = [[-0.45456f32, 0.88897, 0.05578], [-0.88882, -0.45679, 0.03672], [0.05813, -0.03288, 0.99777]];
        for (r, row) in rows.iter().enumerate() {
            for (c, v) in row.iter().enumerate() {
                m[r * 16 + c * 4..][..4].copy_from_slice(&v.to_le_bytes());
            }
        }
        for (at, v) in [(48, -7.5288f32), (52, -16.637), (56, 3.5014)] {
            m[at..at + 4].copy_from_slice(&v.to_le_bytes());
        }
        m[60..62].copy_from_slice(&(-75i16).to_le_bytes());
        m[62..64].copy_from_slice(&(-175i16).to_le_bytes());
        let p = place(&m).unwrap();
        assert!((p[0] + 2407.5288).abs() < 0.01 && (p[1] + 5616.637).abs() < 0.01, "{p:?}");
        m[0] = 0;
        m[3] = 0;
        assert!(place(&m).is_none());
        assert!(place(&[0; 64]).is_none());
    }

    #[test]
    fn the_player_is_found_in_a_program_of_that_version_only() {
        let base = stand_in(-2647.0, -6033.7, 40.4);
        assert!(game_at(base));
        let p = player(base).unwrap();
        assert!((p[0] + 2647.0).abs() < 0.01 && (p[1] + 6033.7).abs() < 0.01, "{p:?}");
        // An address nobody may read is a no, not a crash.
        assert!(!game_at(8) && player(16).is_none());
    }
}
