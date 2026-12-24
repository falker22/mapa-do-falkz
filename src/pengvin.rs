//! The mod in PengVIn (Linux): the same map and achievements, drawn by the processor on a thread
//! of the mod's own ([`crate::raster`]) and handed to PengVIn's overlay as a finished picture.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, pos2, vec2};
use pengvin_mod::actions::{ActionId, KeyChord};
use pengvin_mod::overlay::Overlay;
use pengvin_mod::{Host, LogLevel, NativeMod, input as vk};

use crate::mapa::achievements::Ach;
use crate::mapa::page_achievements::TOAST_SECONDS;
use crate::raster::Raster;
use crate::screen::Screen;
use crate::{builds, card, mapa, paths, position, theme};

/// PengVIn's own services, until it says the session ends.
static HOST: RwLock<Option<Host>> = RwLock::new(None);

/// Reads the game's memory as PengVIn does; `None` outside it.
pub fn read(at: usize, buf: &mut [u8]) -> Option<bool> {
    HOST.read().ok()?.as_ref().map(|h| h.memory().read(at, buf))
}

/// A finished picture, and where it goes on the screen.
#[derive(Default)]
struct Picture {
    size: [usize; 2],
    rgba: Vec<u8>,
    at: [f32; 2],
    /// Goes up with every new picture; 0 is none.
    turn: u64,
}

#[derive(Default)]
struct Shared {
    open: AtomicBool,
    stop: AtomicBool,
    /// The game's own picture's size, as the overlay tells it.
    output: Mutex<[f32; 2]>,
    events: Mutex<Vec<Event>>,
    panel: Mutex<Picture>,
    card: Mutex<Picture>,
    turn: AtomicU64,
}

impl Shared {
    fn put(&self, place: &Mutex<Picture>, size: [usize; 2], rgba: Vec<u8>, at: [f32; 2]) {
        let turn = self.turn.fetch_add(1, Relaxed) + 1;
        *place.lock().unwrap() = Picture { size, rgba, at, turn };
    }
}

/// A canvas of PengVIn's, with the picture it holds.
#[derive(Default)]
struct Held {
    id: Option<u32>,
    size: [usize; 2],
    turn: u64,
}

impl Held {
    fn show(&mut self, to: &Overlay, picture: &Picture) {
        if picture.turn == 0 {
            return;
        }
        if self.size != picture.size
            && let Some(id) = self.id.take()
        {
            to.canvas_destroy(id);
        }
        let [w, h] = picture.size;
        let Some(id) = self.id.or_else(|| to.canvas_create(w as u32, h as u32)) else { return };
        if self.id.is_none() {
            *self = Self { id: Some(id), size: picture.size, turn: 0 };
        }
        if self.turn != picture.turn && to.canvas_update(id, &picture.rgba, w as u32 * 4) {
            self.turn = picture.turn;
        }
        to.canvas_draw(id, picture.at[0], picture.at[1], w as f32, h as f32, [1.0; 4]);
    }
}

struct Falkz {
    host: Host,
    shared: Arc<Shared>,
    held: Mutex<[Held; 2]>,
    buttons: Mutex<u8>,
    thread: Mutex<Option<std::thread::JoinHandle<()>>>,
}

unsafe extern "C" fn toggled(user: usize, _: ActionId) {
    // SAFETY: the mod itself, which PengVIn keeps until after `shutdown`.
    unsafe { &*(user as *const Falkz) }.set_open(None);
}

impl Falkz {
    /// Shows or hides the map; `None` for the other way about.
    fn set_open(&self, open: Option<bool>) {
        let input = self.host.input();
        let was = self.shared.open.load(Relaxed);
        let mut open = open.unwrap_or(!was);
        // Another mod's menu is open: not over it.
        if open && !was {
            open = input.focus(true);
        }
        if open == was {
            return;
        }
        if !open {
            input.focus(false);
            *self.shared.panel.lock().unwrap() = Picture::default();
        }
        self.shared.events.lock().unwrap().clear();
        *self.buttons.lock().unwrap() = 0;
        input.set_cursor_visible(open);
        self.host.input_ext().set_want_text(open);
        self.shared.open.store(open, Relaxed);
    }
}

impl NativeMod for Falkz {
    const HAS_OVERLAY: bool = true;
    const HAS_KEY_LISTENER: bool = true;
    const HAS_MOUSE_LISTENER: bool = true;

    fn init(host: Host) -> Result<Self, String> {
        *HOST.write().map_err(|e| e.to_string())? = Some(host);
        if !position::told(host.title_base(), host.title_timestamp(), host.title_image_size()) {
            host.log(LogLevel::Warn, "this is not version 1.0.2.1 of the game: no live position");
        }
        let shared = Arc::new(Shared::default());
        let (theirs, tell) = (shared.clone(), host);
        let thread = std::thread::Builder::new()
            .name("mapa-do-falkz".into())
            .spawn(move || {
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&theirs, tell))).is_err() {
                    tell.log(LogLevel::Error, "the map stopped by an error of its own; the game goes on");
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { host, shared, held: Mutex::default(), buttons: Mutex::default(), thread: Mutex::new(Some(thread)) })
    }

    fn register(&self, host: Host) -> Result<(), String> {
        let (label, about) = if crate::system::portuguese() {
            ("Mostrar o mapa", "Mostra e esconde o Mapa do Falkz sobre o jogo.")
        } else {
            ("Show the map", "Shows and hides Mapa do Falkz over the game.")
        };
        host.actions()
            .action("toggle", label)
            .description(about)
            .default_key(KeyChord::key(vk::VK_F7))
            .on_trigger(toggled, std::ptr::from_ref(self) as usize)
            .map(|_| ())
            .ok_or_else(|| "the key could not be registered".to_owned())
    }

    fn tick(&self, _: u32, _: f64, _: bool) {
        // Holds for one frame only, so asked again at each.
        if self.shared.open.load(Relaxed) {
            self.host.input().block_title(vk::BLOCK_KEYBOARD | vk::BLOCK_MOUSE | vk::BLOCK_ALL_PAD);
        }
    }

    fn overlay(&self, to: &Overlay) {
        *self.shared.output.lock().unwrap() = [to.width, to.height];
        let mut held = self.held.lock().unwrap();
        let [panel, card] = &mut *held;
        if self.shared.open.load(Relaxed) {
            panel.show(to, &self.shared.panel.lock().unwrap());
        }
        card.show(to, &self.shared.card.lock().unwrap());
    }

    fn on_key(&self, key: u8, down: bool, repeats: u16, mods: u8) -> bool {
        if !self.shared.open.load(Relaxed) {
            return false;
        }
        if key == vk::VK_ESCAPE {
            if down && repeats == 0 {
                self.set_open(Some(false));
            }
            return true;
        }
        let modifiers = modifiers(mods);
        let mut events = self.shared.events.lock().unwrap();
        if let Some(key) = key_of(key) {
            if down && modifiers.ctrl && matches!(key, Key::C | Key::X) {
                events.push(if key == Key::C { Event::Copy } else { Event::Cut });
            }
            events.push(Event::Key { key, physical_key: None, pressed: down, repeat: repeats > 0, modifiers });
        }
        let mut typed = String::new();
        self.host.input_ext().drain_typed(&mut typed);
        typed.retain(|c| !c.is_control());
        if !typed.is_empty() && !modifiers.ctrl {
            events.push(Event::Text(typed));
        }
        true
    }

    fn on_mouse(&self, buttons: u8, _: i32, _: i32, wheel: i32) -> bool {
        if !self.shared.open.load(Relaxed) {
            return false;
        }
        let was = std::mem::replace(&mut *self.buttons.lock().unwrap(), buttons);
        let Some(pos) = self.pointer() else { return true };
        let mut events = self.shared.events.lock().unwrap();
        for (bit, button) in [PointerButton::Primary, PointerButton::Secondary, PointerButton::Middle].into_iter().enumerate() {
            if (was ^ buttons) >> bit & 1 != 0 {
                events.push(Event::PointerMoved(pos));
                events.push(Event::PointerButton { pos, button, pressed: buttons >> bit & 1 != 0, modifiers: Modifiers::NONE });
            }
        }
        if wheel != 0 {
            events.push(Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: vec2(0.0, wheel as f32),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: Modifiers::NONE,
            });
        }
        true
    }

    fn shutdown(&self) {
        self.set_open(Some(false));
        self.shared.stop.store(true, Relaxed);
        if let Some(t) = self.thread.lock().unwrap().take() {
            let _ = t.join();
        }
        // Waits for a read of the game's memory going on, and lets no other begin.
        if let Ok(mut h) = HOST.write() {
            *h = None;
        }
    }
}

impl Falkz {
    /// The pointer in the panel's points.
    fn pointer(&self) -> Option<Pos2> {
        pointer(&self.host, *self.shared.output.lock().unwrap())
    }
}

pengvin_mod::declare_mod!(Falkz);

fn pointer(host: &Host, output: [f32; 2]) -> Option<Pos2> {
    let (x, y) = host.input().pointer_pos()?;
    let place = Place::on(output)?;
    Some(pos2((x - place.at[0]) / place.scale, (y - place.at[1]) / place.scale))
}

/// Where the panel stands in the game's picture, in its pixels.
struct Place {
    at: [f32; 2],
    size: [usize; 2],
    scale: f32,
}

impl Place {
    fn on([w, h]: [f32; 2]) -> Option<Self> {
        if !(w >= 320.0 && h >= 240.0) {
            return None;
        }
        // PengVIn's canvases are 2048 a side at most.
        let size = [(w * 0.94).min(2048.0).floor(), (h * 0.92).min(1400.0).floor()];
        let at = [((w - size[0]) / 2.0).floor(), ((h - size[1]) / 2.0).floor()];
        // Larger words on a larger screen, never fewer than about 1100 by 680 points of room.
        let scale = (h / 1080.0).max(1.0).min(size[0] / 1100.0).min(size[1] / 680.0).max(0.6);
        Some(Self { at, size: size.map(|v| v as usize), scale })
    }
}

fn modifiers(bits: u8) -> Modifiers {
    let on = |m: u8| bits & m != 0;
    Modifiers { alt: on(vk::MOD_ALT), ctrl: on(vk::MOD_CTRL), shift: on(vk::MOD_SHIFT), mac_cmd: false, command: on(vk::MOD_CTRL) }
}

/// The keys that do something in the map: moving in words, and letters for Ctrl+A, C, X, Z.
fn key_of(code: u8) -> Option<Key> {
    Some(match code {
        vk::VK_BACK => Key::Backspace,
        vk::VK_TAB => Key::Tab,
        vk::VK_RETURN => Key::Enter,
        vk::VK_SPACE => Key::Space,
        vk::VK_PRIOR => Key::PageUp,
        vk::VK_NEXT => Key::PageDown,
        vk::VK_END => Key::End,
        vk::VK_HOME => Key::Home,
        vk::VK_LEFT => Key::ArrowLeft,
        vk::VK_UP => Key::ArrowUp,
        vk::VK_RIGHT => Key::ArrowRight,
        vk::VK_DOWN => Key::ArrowDown,
        vk::VK_DELETE => Key::Delete,
        vk::VK_A..=vk::VK_Z | vk::VK_0..=vk::VK_9 => Key::from_name(std::str::from_utf8(&[code]).ok()?)?,
        _ => return None,
    })
}

/// The map's life, on its own thread.
fn run(shared: &Shared, host: Host) {
    let home = paths::home();
    mapa::config::set_data_dir(home);
    paths::log(&format!("Mapa do Falkz {} (PengVIn): {} title folder(s) with saves", env!("CARGO_PKG_VERSION"), builds::title_dirs().len()));
    let ctx = egui::Context::default();
    theme::fonts(&ctx, false);
    theme::style(&ctx);
    // Asked for by the threads that read the save, the player's place and the pictures.
    let asked = Arc::new(AtomicBool::new(true));
    let theirs = asked.clone();
    ctx.set_request_repaint_callback(move |i| {
        if i.delay.is_zero() {
            theirs.store(true, Relaxed);
        }
    });
    let mut screen = Screen::new("F7".to_owned());
    let mut raster = Raster::default();
    let (start, mut looked) = (Instant::now(), None::<Instant>);
    let (mut next, mut was_open, mut last_pointer) = (Instant::now(), false, None);
    let mut cards = Cards::default();
    while !shared.stop.load(Relaxed) {
        let open = shared.open.load(Relaxed);
        if !open {
            if was_open {
                screen.hub.release_tiles();
            }
            was_open = false;
            if looked.is_none_or(|t| t.elapsed() >= Duration::from_millis(500)) {
                looked = Some(Instant::now());
                screen.hub.update(&ctx, screen.english, false);
                cards.wait.extend(screen.hub.cards_for_the_game());
            }
            let busy = cards.step(shared, screen.english);
            std::thread::sleep(Duration::from_millis(if busy { 33 } else { 60 }));
            continue;
        }
        let output = *shared.output.lock().unwrap();
        let Some(place) = Place::on(output) else {
            std::thread::sleep(Duration::from_millis(30));
            continue;
        };
        cards.step(shared, screen.english);
        let mut events = std::mem::take(&mut *shared.events.lock().unwrap());
        let pointer = pointer(&host, output);
        if pointer != last_pointer {
            last_pointer = pointer;
            events.push(pointer.map_or(Event::PointerGone, Event::PointerMoved));
        }
        if was_open && events.is_empty() && !asked.swap(false, Relaxed) && Instant::now() < next {
            std::thread::sleep(Duration::from_millis(8));
            continue;
        }
        asked.store(false, Relaxed);
        was_open = true;
        let drawn = Instant::now();
        let mut input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(place.size[0] as f32, place.size[1] as f32) / place.scale)),
            max_texture_side: Some(8192),
            time: Some(start.elapsed().as_secs_f64()),
            events,
            focused: true,
            ..Default::default()
        };
        input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(place.scale);
        let full = ctx.run_ui(input, |ui| {
            let ctx = ui.ctx().clone();
            screen.hub.update(&ctx, screen.english, false);
            screen.ui(ui);
            screen.hub.notifications(&ctx);
        });
        for command in full.platform_output.commands {
            match command {
                egui::OutputCommand::CopyText(text) => copy(text),
                egui::OutputCommand::OpenUrl(url) => paths::open(&url.url),
                _ => {}
            }
        }
        next = Instant::now() + full.viewport_output.get(&egui::ViewportId::ROOT).map_or(Duration::from_secs(1), |v| v.repaint_delay).min(Duration::from_secs(1));
        raster.take(&full.textures_delta);
        let shapes = ctx.tessellate(full.shapes, full.pixels_per_point);
        let [w, h] = place.size;
        let mut rgba = vec![0; w * h * 4];
        raster.draw(&mut rgba, w, h, full.pixels_per_point, theme::c::PAGE, &shapes);
        raster.free(full.textures_delta);
        shared.put(&shared.panel, place.size, rgba, place.at);
        // 60 pictures a second at most, and as long at rest as at work: the game needs the processor.
        let took = drawn.elapsed();
        std::thread::sleep(Duration::from_millis(16).saturating_sub(took).max(took.min(Duration::from_millis(30))));
    }
}

/// The achievements unlocked with the map hidden, one card after the other.
#[derive(Default)]
struct Cards {
    wait: std::collections::VecDeque<Ach>,
    now: Option<(Ach, Instant)>,
}

impl Cards {
    /// Whether a card is on the screen.
    fn step(&mut self, shared: &Shared, english: bool) -> bool {
        let [w, h] = *shared.output.lock().unwrap();
        if h < 240.0 {
            // Nothing drawn yet: kept for when there is.
            return false;
        }
        if self.now.as_ref().is_some_and(|(_, t)| t.elapsed().as_secs_f32() >= TOAST_SECONDS) {
            self.now = None;
            *shared.card.lock().unwrap() = Picture::default();
        }
        if self.now.is_none() {
            self.now = self.wait.pop_front().map(|a| (a, Instant::now()));
        }
        let Some((item, since)) = &self.now else { return false };
        let s = (h / 1080.0).clamp(0.75, 3.0);
        let t = since.elapsed().as_secs_f32();
        let c = card::paint(item, english, s, 1.0 - t / TOAST_SECONDS);
        let shown = (t / card::FADE).min((TOAST_SECONDS - t) / card::FADE).clamp(0.0, 1.0);
        // The card's colours are already times their cover; PengVIn wants them whole.
        let rgba = c.px.iter().flat_map(|p| {
            let whole = |v: f32| if p[3] > 0.0 { (v / p[3]).clamp(0.0, 255.0) as u8 } else { 0 };
            [whole(p[0]), whole(p[1]), whole(p[2]), (p[3] * shown * 255.0) as u8]
        });
        shared.put(&shared.card, [c.w, c.h], rgba.collect(), [w - c.w as f32 - 28.0 * s, 28.0 * s]);
        true
    }
}

/// Words to the desktop's clipboard, with the program it has for that.
fn copy(text: String) {
    use std::process::{Command, Stdio};
    std::thread::spawn(move || {
        for (program, args) in [("wl-copy", &[][..]), ("xclip", &["-selection", "clipboard"][..])] {
            let Ok(mut child) = Command::new(program).args(args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() else { continue };
            if let Some(mut to) = child.stdin.take() {
                let _ = std::io::Write::write_all(&mut to, text.as_bytes());
            }
            if child.wait().is_ok_and(|s| s.success()) {
                break;
            }
        }
    });
}
