//! The mod's window: the map and the achievements, two tabs, shown and hidden by one key.

use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use std::time::Duration;

use eframe::egui::{self, RichText};
use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::{builds, card, mapa, paths, system, theme};

pub const TITLE: &str = "Mapa do Falkz";

/// The mod's window, and the one that had the focus before it.
static OURS: AtomicIsize = AtomicIsize::new(0);
static BEFORE: AtomicIsize = AtomicIsize::new(0);

fn of_this_process(hwnd: HWND) -> bool {
    let mut pid = 0;
    // SAFETY: room for the answer, and no arguments.
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
        pid == GetCurrentProcessId()
    }
}

/// Waits for the game's picture: a window of this process, in sight and of some size. A run that
/// only prepares shaders and has none never opens the map.
pub fn wait_for_the_game() {
    unsafe extern "system" fn each(hwnd: HWND, found: LPARAM) -> windows_sys::core::BOOL {
        // SAFETY: a window Windows gave; `found` is the caller's bool.
        unsafe {
            let mut r = std::mem::zeroed();
            if IsWindowVisible(hwnd) != 0 && of_this_process(hwnd) && GetClientRect(hwnd, &mut r) != 0 && r.right >= 600 && r.bottom >= 400 {
                *(found as *mut bool) = true;
                return 0;
            }
        }
        1
    }
    loop {
        std::thread::sleep(Duration::from_secs(1));
        let mut found = false;
        // SAFETY: `found` outlives the call.
        unsafe { EnumWindows(Some(each), (&raw mut found) as LPARAM) };
        if found {
            // The game's own start first.
            std::thread::sleep(Duration::from_secs(5));
            return;
        }
    }
}

/// Shows the window over the game, or puts it away and gives the focus back.
fn toggle() {
    let ours = OURS.load(Relaxed) as HWND;
    if ours.is_null() {
        return;
    }
    // SAFETY: window handles of this process, or gone ones, which these calls refuse.
    unsafe {
        let front = GetForegroundWindow();
        if front == ours && IsIconic(ours) == 0 {
            put_away(ours);
        } else if front == ours || of_this_process(front) {
            if front != ours {
                BEFORE.store(front as isize, Relaxed);
            }
            ShowWindow(ours, SW_RESTORE);
            SetForegroundWindow(ours);
        }
    }
}

/// Minimises the map and gives the focus back to the game.
fn put_away(ours: HWND) {
    // SAFETY: window handles of this process, or gone ones, which these calls refuse.
    unsafe {
        ShowWindow(ours, SW_SHOWMINNOACTIVE);
        let before = BEFORE.load(Relaxed) as HWND;
        if IsWindow(before) != 0 {
            SetForegroundWindow(before);
        }
    }
}

/// The window's own procedure, as it was before [`closing_puts_away`].
static PROC: AtomicIsize = AtomicIsize::new(0);

/// The X and Alt+F4 put the map away: a window closed could not be opened again in this process.
fn closing_puts_away(hwnd: HWND) {
    unsafe extern "system" fn proc(hwnd: HWND, msg: u32, w: usize, l: isize) -> isize {
        if msg == WM_CLOSE {
            put_away(hwnd);
            return 0;
        }
        // SAFETY: the procedure Windows gave for this window, with its own arguments.
        unsafe { CallWindowProcW(std::mem::transmute::<isize, WNDPROC>(PROC.load(Relaxed)), hwnd, msg, w, l) }
    }
    // SAFETY: a window of this thread; its procedure is kept before the new one can be called.
    unsafe {
        PROC.store(GetWindowLongPtrW(hwnd, GWLP_WNDPROC), Relaxed);
        SetWindowLongPtrW(hwnd, GWLP_WNDPROC, proc as *const () as isize);
    }
}

/// Watches the key, heard only while the game or the map is in front.
fn watch_key(key: u16) {
    std::thread::spawn(move || {
        let mut was = true;
        loop {
            std::thread::sleep(Duration::from_millis(30));
            // SAFETY: no pointers.
            let down = unsafe { GetAsyncKeyState(i32::from(key)) } < 0;
            if down && !was {
                toggle();
            }
            was = down;
        }
    });
}

struct App {
    hub: mapa::Hub,
    achievements: bool,
    english: bool,
    key: String,
}

impl eframe::App for App {
    /// Runs with the window put away too: the save is read and the achievements noticed.
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.hub.update(ctx, self.english, false);
        // SAFETY: no arguments. With the map in front its own card shows; else one over the game.
        if unsafe { GetForegroundWindow() } as isize != OURS.load(Relaxed) {
            for item in self.hub.cards_for_the_game() {
                card::show(item, self.english);
            }
        }
        // The save is looked at every few seconds with nothing else going on.
        ctx.request_repaint_after(Duration::from_secs(1));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        egui::Frame::new().fill(theme::c::PAGE).inner_margin(egui::Margin::symmetric(24, 14)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(TITLE.to_uppercase()).font(theme::logo(18.0)).color(theme::c::WHITE));
                ui.add_space(18.0);
                let (map, ach) = if self.english { ("Map", "Achievements") } else { ("Mapa", "Conquistas") };
                for (is, words) in [(false, map), (true, ach)] {
                    let on = self.achievements == is;
                    let words = RichText::new(words).font(theme::title_font()).color(if on { theme::c::WHITE } else { theme::c::SUB });
                    if ui.add(egui::Button::new(words).fill(if on { theme::c::CHOSEN } else { egui::Color32::TRANSPARENT })).clicked() {
                        self.achievements = is;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let hint = if self.english { format!("{} shows and hides", self.key) } else { format!("{} mostra e esconde", self.key) };
                    ui.label(RichText::new(hint).font(theme::desc()).color(theme::c::SUB));
                });
            });
            ui.add_space(8.0);
            if self.achievements {
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.hub.page_achievements(ui, self.english));
            } else {
                self.hub.page(ui, self.english);
            }
        });
        self.hub.notifications(&ctx);
        if ctx.input(|i| i.viewport().minimized.unwrap_or(false)) {
            self.hub.release_tiles();
        }
    }
}

fn handle(cc: &eframe::CreationContext<'_>) -> isize {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match cc.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
        _ => 0,
    }
}

/// The window's life, on this thread. With `open` it starts in sight; else minimised, taking
/// nothing from the game.
pub fn run(open: bool) -> eframe::Result {
    let home = paths::home();
    builds::bring_marks(&home.join("mapa"));
    mapa::config::set_data_dir(home);
    let key = paths::key();
    paths::log(&format!("{} {}: {} title folder(s) with saves", TITLE, env!("CARGO_PKG_VERSION"), builds::title_dirs().len()));
    if let Some(log) = builds::play_log() {
        mapa::util::set_play_log(log);
    }
    // SAFETY: no arguments. The game's window, to give the focus back to.
    BEFORE.store(unsafe { GetForegroundWindow() } as isize, Relaxed);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([760.0, 540.0])
            .with_title(TITLE)
            .with_active(open)
            .with_visible(open),
        renderer: eframe::Renderer::Glow,
        event_loop_builder: Some(Box::new(|b| {
            use winit::platform::windows::EventLoopBuilderExtWindows;
            // Not the process's first thread, and the process's DPI mode is the game's business.
            b.with_any_thread(true).with_dpi_aware(false);
        })),
        ..Default::default()
    };
    eframe::run_native(
        TITLE,
        options,
        Box::new(move |cc| {
            theme::fonts(&cc.egui_ctx, false);
            theme::style(&cc.egui_ctx);
            let hwnd = handle(cc);
            OURS.store(hwnd, Relaxed);
            if !open {
                closing_puts_away(hwnd as HWND);
                put_away(hwnd as HWND);
            }
            watch_key(key);
            Ok(Box::new(App { hub: mapa::Hub::default(), achievements: false, english: !system::portuguese(), key: format!("F{}", key - 0x6F) }))
        }),
    )
}
