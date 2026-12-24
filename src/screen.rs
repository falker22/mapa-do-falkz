//! What the mod shows, in a window or over the game: the map and the achievements, two tabs.

use egui::RichText;

use crate::{mapa, system, theme};

pub const TITLE: &str = "Mapa do Falkz";

pub struct Screen {
    pub hub: mapa::Hub,
    pub achievements: bool,
    pub english: bool,
    /// The key that shows and hides it, as it is written on it.
    pub key: String,
}

impl Screen {
    pub fn new(key: String) -> Self {
        Self { hub: mapa::Hub::default(), achievements: false, english: !system::portuguese(), key }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui) {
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
    }
}
