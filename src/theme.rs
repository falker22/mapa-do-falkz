//! The launcher's look: its colours, fonts and style, and the window's icon.
#![allow(dead_code)]

use std::sync::Arc;

use eframe::egui::{self, CornerRadius, FontFamily, FontId, Stroke, vec2};

pub(crate) mod ui_colors {
    //! Mixed's palette (UI 5.0): purples for the grounds, pink for what acts or is chosen, cyan for
    //! what is well and for the keyboard's focus.
    use eframe::egui::Color32;
    pub const BASE: Color32 = Color32::from_rgb(0x19, 0x0A, 0x21);
    pub const PAGE: Color32 = Color32::from_rgb(0x1F, 0x0D, 0x29);
    pub const CARD: Color32 = Color32::from_rgb(0x2B, 0x14, 0x36);
    pub const CARD_LINE: Color32 = Color32::from_rgb(0x54, 0x33, 0x63);
    pub const FIELD: Color32 = Color32::from_rgb(0x24, 0x10, 0x33);
    pub const FIELD_HOVER: Color32 = Color32::from_rgb(0x3A, 0x1E, 0x50);
    pub const FIELD_DOWN: Color32 = Color32::from_rgb(0x1D, 0x0D, 0x2A);
    pub const FIELD_LINE: Color32 = Color32::from_rgb(0x6F, 0x46, 0x7D);
    pub const FIELD_OFF: Color32 = Color32::from_rgb(0x1B, 0x12, 0x28);
    pub const TEXT: Color32 = Color32::from_rgb(0xF7, 0xED, 0xF7);
    pub const SUB: Color32 = Color32::from_rgb(0xC6, 0xB6, 0xDE);
    pub const DIM: Color32 = Color32::from_rgb(0x90, 0x7C, 0xAA);
    pub const WHITE: Color32 = Color32::from_rgb(0xFF, 0xF6, 0xF4);
    pub const LINE: Color32 = Color32::from_rgb(0x4D, 0x2D, 0x5A);
    /// The pink: PLAY, the mark, what is on or chosen without words on it.
    pub const ACCENT: Color32 = Color32::from_rgb(0xFF, 0x2A, 0x91);
    pub const ACCENT_DOWN: Color32 = Color32::from_rgb(0xAE, 0x1C, 0x67);
    /// Pink words on the dark grounds, lighter than the accent so that they read.
    pub const ACCENT_TEXT: Color32 = Color32::from_rgb(0xFF, 0x7A, 0xB8);
    /// The pink under small white words (buttons, a chosen segment), deep enough for them to read.
    pub const ACCENT_SMALL: Color32 = Color32::from_rgb(0xD2, 0x14, 0x70);
    /// ACCENT_SMALL under the pointer: darker, not lighter, so that its words keep their
    /// contrast.
    pub const ACCENT_SMALL_HOVER: Color32 = Color32::from_rgb(0xBC, 0x12, 0x64);
    /// What is chosen among others (a segment, a preset): the deep pink, with white words on it.
    pub const CHOSEN: Color32 = Color32::from_rgb(0xD2, 0x14, 0x70);
    pub const CHOSEN_TEXT: Color32 = Color32::from_rgb(0xFF, 0xF6, 0xF4);
    pub const OFF: Color32 = Color32::from_rgb(0x33, 0x21, 0x40);
    pub const FOCUS: Color32 = Color32::from_rgb(0x26, 0xDD, 0xE1);
    pub const GOOD: Color32 = Color32::from_rgb(0x26, 0xDD, 0xE1);
    pub const WARN: Color32 = Color32::from_rgb(0xFF, 0xCD, 0x4C);
    /// WARN at 8% over whatever is under it: a warning's box.
    pub const WARN_BG: Color32 = Color32::from_rgba_premultiplied(18, 14, 0, 20);
    pub const BAD: Color32 = Color32::from_rgb(0xED, 0x3D, 0x67);
    /// What lies under a popup, a tip or a dialog: black, 47% (a popup's) and 63% (a dialog's).
    pub const SHADOW: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 120);
    pub const SHADOW_DEEP: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 160);
    /// The window under a dialog: black at 59%.
    pub const BACKDROP: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 150);
    pub const NAV_HOVER: Color32 = Color32::from_rgb(0x37, 0x1A, 0x48);
    pub const NAV_SEL: Color32 = Color32::from_rgb(0x43, 0x1E, 0x52);
    pub const NAV_TEXT: Color32 = Color32::from_rgb(0xC6, 0xB6, 0xDE);
    pub const BANNER_TEXT: Color32 = Color32::from_rgb(0xDC, 0xCF, 0xEC);
    /// Home's block, the night behind the sunset.
    pub const HERO: Color32 = Color32::from_rgb(0x16, 0x0C, 0x2A);
}
pub(crate) use ui_colors as c;

/// The width of the column of controls on the right of a row (lists, sliders).
pub(crate) const CTL_W: f32 = 260.0;
/// A control's height, and a small one's (key caps, a row's second button).
pub(crate) const CTL_H: f32 = 32.0;
pub(crate) const CTL_H_SM: f32 = 28.0;
/// The steps of space: 4, 8, 12, 16, 24 and 32 points.
pub(crate) const SP_XS: f32 = 4.0;
pub(crate) const SP_SM: f32 = 8.0;
pub(crate) const SP_MD: f32 = 12.0;
pub(crate) const SP_LG: f32 = 16.0;
pub(crate) const SP_XL: f32 = 24.0;
pub(crate) const SP_XXL: f32 = 32.0;
/// Corners: small (key caps, a segment), medium (fields, buttons, lists), large (panels).
pub(crate) const R_SM: u8 = 6;
pub(crate) const R_MD: u8 = 8;
pub(crate) const R_LG: u8 = 14;
/// The least room a row's words keep beside its controls: with less (a narrow window, a long
/// language, wide buttons), the controls go under the words instead of over them.
pub(crate) const MIN_WORDS: f32 = 160.0;
/// The least a path's field keeps beside its buttons; with less, the buttons go under it.
pub(crate) const FIELD_MIN: f32 = 220.0;
/// How much more room than it needs a line put under takes before it goes side by side again
/// (a width at the edge would switch it at every frame).
pub(crate) const STACK_SLACK: f32 = 40.0;
/// The widest a row's note runs (about 90 characters), however wide the window.
pub(crate) const NOTE_W: f32 = 600.0;
/// The widest a page runs (in the middle of a wider window), so that a row's title and its control stay in one
/// glance on a wide window.
pub(crate) const CONTENT_W: f32 = 1180.0;
/// Home's own most, and from what width its rows stand in two columns.
pub(crate) const HOME_W: f32 = 1500.0;
pub(crate) const HOME_TWO: f32 = 1160.0;

/// How much larger all is drawn in a window of `size` (points of the screen's own scale): a window as
/// large as a 1440p or 4K screen would leave the words tiny and the pages mostly empty. In steps, so
/// that dragging a window's edge does not make every word shimmer.
pub(crate) fn window_zoom(size: egui::Vec2) -> f32 {
    let fits = (size.x / 1500.0).min(size.y / 850.0).clamp(1.0, 2.0);
    (fits * 20.0).floor() / 20.0
}
/// The slant of PLAY's cut corners: the mark's C arms' own, rising 163 over 247 (about 33°).
pub(crate) const BRAND_SLOPE: f32 = 163.0 / 247.0;
/// The shadow under a list's popup and a tip: close and soft.
pub(crate) fn shadow_popup() -> egui::Shadow {
    egui::Shadow { offset: [0, 6], blur: 16, spread: 0, color: c::SHADOW }
}
/// The shadow under a dialog: further down and wider, as it stands higher.
pub(crate) fn shadow_dialog() -> egui::Shadow {
    egui::Shadow { offset: [0, 12], blur: 32, spread: 0, color: c::SHADOW_DEEP }
}
/// How long a control takes to change (a switch sliding): egui's `animation_time`, the one
/// place to make it 0.
const ANIM: f32 = 0.12;

/// Point sizes of `launcher.ps1` as pixels at 96 DPI (egui scales by the screen's own).
pub(crate) fn pt(points: f32) -> f32 {
    points * 96.0 / 72.0
}
// The words' scale, in pixels: four steps a reader tells apart, and nothing between them.
/// A detail: a tag, a count, a key, the facts' line (12).
const SIZE_SMALL: f32 = 12.0;
/// A note under a title, a button's words, a value (13).
const SIZE_NOTE: f32 = 13.0;
/// What is read: a dialog's words, a field, a status row (14).
const SIZE_BODY: f32 = 14.0;
/// A row's or a card's title (16).
const SIZE_TITLE: f32 = 16.0;

pub(crate) fn body() -> FontId {
    FontId::new(SIZE_BODY, FontFamily::Proportional)
}
pub(crate) fn title_font() -> FontId {
    FontId::new(SIZE_TITLE, FontFamily::Name("semibold".into()))
}
pub(crate) fn desc() -> FontId {
    FontId::new(SIZE_NOTE, FontFamily::Proportional)
}
pub(crate) fn small() -> FontId {
    FontId::new(SIZE_SMALL, FontFamily::Name("medium".into()))
}
/// A button's words, a label that stands out: the note's size, its weight.
pub(crate) fn strong() -> FontId {
    FontId::new(SIZE_NOTE, FontFamily::Name("semibold".into()))
}
/// A slider's value beside it.
pub(crate) fn value_font() -> FontId {
    FontId::new(SIZE_NOTE, FontFamily::Name("medium".into()))
}
pub(crate) fn cond(points: f32) -> FontId {
    FontId::new(pt(points), FontFamily::Name("cond".into()))
}
pub(crate) fn head_font(points: f32) -> FontId {
    FontId::new(pt(points), FontFamily::Name("head".into()))
}
/// The leaning heavy letters of the name, the pages and PLAY.
pub(crate) fn logo(points: f32) -> FontId {
    FontId::new(pt(points), FontFamily::Name("logo".into()))
}
pub(crate) fn icon(points: f32) -> FontId {
    FontId::new(pt(points), FontFamily::Name("icons".into()))
}

/// The system fonts the launcher draws with (Segoe UI, Bahnschrift, Segoe's icons), egui's own
/// where one is missing; with `cjk`, Windows' Chinese fonts (Microsoft YaHei, JhengHei) behind
/// them, for the Chinese texts (Segoe UI has no Han characters). Loaded only then: 20 MB and more.
pub fn fonts(ctx: &egui::Context, cjk: bool) {
    let mut defs = egui::FontDefinitions::default();
    let dir = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into())).join("Fonts");
    // Archivo (SIL Open Font License, assets/fonts/Archivo-OFL.txt), in the launcher itself; Segoe UI
    // behind it for what Archivo has no letters for (Cyrillic, some symbols).
    for (name, bytes) in [
        ("archivo", &include_bytes!("../assets/fonts/Archivo-Regular.ttf")[..]),
        ("archivo-medium", &include_bytes!("../assets/fonts/Archivo-Medium.ttf")[..]),
        ("archivo-semibold", &include_bytes!("../assets/fonts/Archivo-SemiBold.ttf")[..]),
        ("archivo-bold", &include_bytes!("../assets/fonts/Archivo-Bold.ttf")[..]),
        ("archivo-extrabold", &include_bytes!("../assets/fonts/Archivo-ExtraBold.ttf")[..]),
        ("archivo-black-italic", &include_bytes!("../assets/fonts/Archivo-BlackItalic.ttf")[..]),
    ] {
        defs.font_data.insert(name.to_owned(), Arc::new(egui::FontData::from_static(bytes)));
    }
    let mut load = |name: &str, files: &[&str]| -> bool {
        for f in files {
            if let Ok(bytes) = std::fs::read(dir.join(f)) {
                defs.font_data.insert(name.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
                return true;
            }
        }
        false
    };
    let ui = load("segoe", &["segoeui.ttf"]);
    let icons = load("icons", &["SegoeIcons.ttf", "segmdl2.ttf"]);
    // The map's and the achievements' signs, which egui's own fonts do not all have.
    let emoji = load("emoji", &["seguiemj.ttf"]);
    let mut fallback: Vec<String> = defs.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    if emoji {
        fallback.insert(0, "emoji".to_owned());
    }
    if ui {
        fallback.insert(0, "segoe".to_owned());
    }
    if cjk {
        for (name, files) in [("jhenghei", ["msjh.ttc", "msjh.ttf"]), ("yahei", ["msyh.ttc", "msyh.ttf"])] {
            if load(name, &files) {
                fallback.insert(0, name.to_owned());
            }
        }
    }
    let with = |first: &[&str]| -> Vec<String> { first.iter().map(|s| (*s).to_owned()).chain(fallback.iter().cloned()).collect() };
    defs.families.insert(FontFamily::Proportional, with(&["archivo"]));
    defs.families.insert(FontFamily::Name("semibold".into()), with(&["archivo-semibold"]));
    defs.families.insert(FontFamily::Name("medium".into()), with(&["archivo-medium"]));
    defs.families.insert(FontFamily::Name("bold".into()), with(&["archivo-bold"]));
    defs.families.insert(FontFamily::Name("cond".into()), with(&["archivo-bold"]));
    defs.families.insert(FontFamily::Name("head".into()), with(&["archivo-extrabold"]));
    defs.families.insert(FontFamily::Name("logo".into()), with(&["archivo-black-italic"]));
    defs.families.insert(FontFamily::Name("icons".into()), if icons { with(&["icons"]) } else { fallback.clone() });
    ctx.set_fonts(defs);
}

/// The dark style: the window's colours on egui's widgets (text fields, lists, scroll bars).
pub fn style(ctx: &egui::Context) {
    // The launcher is dark whatever Windows' own theme is: with a light one the fields and the lists
    // came out white under its light words.
    ctx.set_theme(egui::Theme::Dark);
    ctx.global_style_mut(|s| {
        let v = &mut s.visuals;
        *v = egui::Visuals::dark();
        v.panel_fill = c::PAGE;
        v.window_fill = c::CARD;
        v.extreme_bg_color = c::FIELD;
        v.override_text_color = Some(c::TEXT);
        v.selection.bg_fill = c::ACCENT;
        // A text field's focus, 2 points. White, not FOCUS: egui paints selected text in this
        // colour too, over the accent, where FOCUS would not read (1.40:1).
        v.selection.stroke = Stroke::new(2.0, c::WHITE);
        // Fields (lists, text) outlined at rest, so that their edge shows on the page.
        v.widgets.inactive.weak_bg_fill = c::FIELD;
        v.widgets.inactive.bg_fill = c::FIELD;
        v.widgets.inactive.bg_stroke = Stroke::new(1.0, c::FIELD_LINE);
        // A list's arrow and the scroll bars at rest (see `scroll` below).
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, c::SUB);
        v.widgets.inactive.corner_radius = CornerRadius::same(R_MD);
        v.widgets.hovered.weak_bg_fill = c::FIELD_HOVER;
        v.widgets.hovered.bg_fill = c::FIELD_HOVER;
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, c::FIELD_LINE);
        v.widgets.hovered.fg_stroke = Stroke::new(1.5, c::TEXT);
        v.widgets.hovered.corner_radius = CornerRadius::same(R_MD);
        v.widgets.active.weak_bg_fill = c::FIELD_DOWN;
        v.widgets.active.bg_fill = c::FIELD_DOWN;
        // Pressed, or in focus from the keyboard: the focus ring's colour and width.
        v.widgets.active.bg_stroke = Stroke::new(2.0, c::FOCUS);
        v.widgets.active.corner_radius = CornerRadius::same(R_MD);
        v.widgets.open.weak_bg_fill = c::FIELD;
        v.widgets.open.bg_stroke = Stroke::new(1.0, c::FOCUS);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, c::CARD_LINE);
        // Lists' popups and tips: the card's colours, a medium corner, a soft shadow.
        v.window_stroke = Stroke::new(1.0, c::CARD_LINE);
        v.window_corner_radius = CornerRadius::same(R_LG);
        v.menu_corner_radius = CornerRadius::same(R_MD);
        v.popup_shadow = shadow_popup();
        s.spacing.item_spacing = vec2(SP_SM, SP_XS);
        s.spacing.button_padding = vec2(SP_MD, 6.0);
        s.spacing.interact_size = vec2(40.0, CTL_H);
        s.spacing.menu_margin = egui::Margin::same(SP_XS as i8);
        // Scroll bars thin and in sight at rest, so that a long page shows it goes on: the
        // handle in SUB at 40% (about FIELD_LINE on the page), whole under the pointer, wider
        // to grab; the page's last rows fading out over 24 points while there is more below.
        s.spacing.scroll = egui::style::ScrollStyle {
            floating: true,
            bar_width: 10.0,
            floating_width: 6.0,
            floating_allocated_width: 0.0,
            foreground_color: true,
            dormant_background_opacity: 0.0,
            active_background_opacity: 0.4,
            interact_background_opacity: 0.7,
            dormant_handle_opacity: 0.4,
            active_handle_opacity: 0.6,
            interact_handle_opacity: 1.0,
            fade: egui::style::ScrollFadeStyle { strength: 0.8, size: SP_XL },
            ..egui::style::ScrollStyle::solid()
        };
        // Windows' animations off: nothing slides (a switch jumps to its place).
        s.animation_time = if crate::system::animations_on() { ANIM } else { 0.0 };
        // Links (a row's way to mend what keeps it off) in the red that reads as words.
        v.hyperlink_color = c::ACCENT_TEXT;
        s.text_styles.insert(egui::TextStyle::Body, body());
        s.text_styles.insert(egui::TextStyle::Button, body());
        s.text_styles.insert(egui::TextStyle::Small, small());
    });
}

