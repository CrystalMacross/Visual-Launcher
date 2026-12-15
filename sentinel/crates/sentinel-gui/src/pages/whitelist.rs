//! Whitelist: Ordner, Dateien, Muster und per Inhalt zugelassene Dateien, die Sentinel nie scannt oder meldet.

use std::path::Path;

use egui::{Align, Layout, Ui};
use sentinel_engine::journal::JournalKind;

use crate::app::{DialogKind, SentinelApp};
use crate::glass::GlassStyle;
use crate::theme;
use crate::util;
use crate::widgets::{self, Kind};

#[derive(Clone, Copy, PartialEq, Eq)]
enum EntryKind {
    Folder,
    File,
    Pattern,
}

fn classify(entry: &str) -> EntryKind {
    let e = entry.trim();
    if e.starts_with("*.") || !(e.contains('/') || e.contains('\\')) {
        EntryKind::Pattern
    } else if Path::new(e).is_file() {
        EntryKind::File
    } else {
        EntryKind::Folder
    }
}

impl SentinelApp {
    pub fn page_whitelist(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        widgets::heading(ui, "Whitelist");
        widgets::subtitle(ui, "Alles hier wird nie gescannt oder gemeldet – weder beim Scan noch im Echtzeitschutz.");
        ui.add_space(14.0);
        widgets::info_note(
            ui,
            theme::icons::WARNING,
            "Nur vertrauenswürdige Ziele eintragen: Ein Ordner auf der Whitelist ist für Sentinel unsichtbar, Schadsoftware darin würde nicht erkannt.",
            theme::ORANGE,
        );
        ui.add_space(14.0);

        let mut remove: Option<usize> = None;
        let mut remove_hash: Option<usize> = None;
        let mut dialog: Option<DialogKind> = None;
        let mut add_pattern = false;
        let mut changed = false;

        for (kind, title, hint, icon, add_label, add_dialog) in [
            (
                EntryKind::Folder,
                "Ordner",
                "Der Ordner samt allen Unterordnern wird übersprungen.",
                theme::icons::FOLDER_OPEN,
                "Ordner hinzufügen …",
                DialogKind::Exclusion,
            ),
            (
                EntryKind::File,
                "Dateien",
                "Einzelne Dateien nach Pfad. Ändert sich der Pfad, gilt der Eintrag nicht mehr.",
                theme::icons::FILES,
                "Dateien hinzufügen …",
                DialogKind::WhitelistFile,
            ),
        ] {
            widgets::card(ui, GlassStyle::card(), 26.0, |ui| {
                widgets::card_title(ui, title);
                widgets::secondary(ui, hint);
                ui.add_space(6.0);
                let mut any = false;
                for (i, e) in self.settings.exclusions.iter().enumerate() {
                    if classify(e) != kind {
                        continue;
                    }
                    any = true;
                    entry_row(ui, icon, theme::ORANGE, e, || remove = Some(i));
                }
                if !any {
                    widgets::secondary(ui, "Noch nichts eingetragen.");
                }
                ui.add_space(8.0);
                if widgets::button(ui, add_label, Some(theme::icons::PLUS), Kind::Secondary).clicked() {
                    dialog = Some(add_dialog);
                }
            });
            ui.add_space(16.0);
        }

        // Muster und freie Eingabe
        widgets::card(ui, GlassStyle::card(), 26.0, |ui| {
            widgets::card_title(ui, "Muster und Namen");
            widgets::secondary(ui, "Dateiendungen (*.log), Namen (node_modules – passt auf jede Pfadkomponente) oder ein beliebiger Pfad.");
            ui.add_space(6.0);
            let mut any = false;
            for (i, e) in self.settings.exclusions.iter().enumerate() {
                if classify(e) != EntryKind::Pattern {
                    continue;
                }
                any = true;
                entry_row(ui, theme::icons::PROHIBIT, theme::CYAN, e, || remove = Some(i));
            }
            if !any {
                widgets::secondary(ui, "Noch nichts eingetragen.");
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let w = (ui.available_width() - 160.0).clamp(160.0, 480.0);
                let r = widgets::text_input(ui, "whitelist_pattern", &mut self.exclusion_input, "Pfad, Name oder *.endung …", w);
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if widgets::button_ex(ui, "Hinzufügen", Some(theme::icons::PLUS), Kind::Secondary, !self.exclusion_input.trim().is_empty(), None)
                    .clicked()
                    || (enter && !self.exclusion_input.trim().is_empty())
                {
                    add_pattern = true;
                }
            });
        });
        ui.add_space(16.0);

        // Per Inhalt (Hash)
        widgets::card(ui, GlassStyle::card(), 26.0, |ui| {
            widgets::card_title(ui, "Zugelassene Dateien (nach Inhalt)");
            widgets::secondary(
                ui,
                "Gilt für genau diese Datei, egal wo sie liegt oder wie sie heißt (SHA-256). Auch „Zulassen“ in den Scan-Ergebnissen landet hier.",
            );
            ui.add_space(6.0);
            if self.settings.allowed_hashes.is_empty() {
                widgets::secondary(ui, "Noch nichts eingetragen.");
            }
            for (i, h) in self.settings.allowed_hashes.iter().enumerate() {
                entry_row(ui, theme::icons::FINGERPRINT, theme::GREEN, &util::shorten_middle(h, 40), || remove_hash = Some(i));
            }
            ui.add_space(8.0);
            if widgets::button(ui, "Dateien zulassen …", Some(theme::icons::PLUS), Kind::Secondary).clicked() {
                dialog = Some(DialogKind::WhitelistHash);
            }
        });

        if add_pattern {
            let t = self.exclusion_input.trim().to_string();
            if !self.settings.exclusions.contains(&t) {
                self.settings.exclusions.push(t.clone());
                self.log(JournalKind::Settings, "Whitelist: Eintrag hinzugefügt", t);
                changed = true;
            }
            self.exclusion_input.clear();
        }
        if let Some(i) = remove {
            let e = self.settings.exclusions.remove(i);
            self.log(JournalKind::Settings, "Whitelist: Eintrag entfernt", e);
            changed = true;
        }
        if let Some(i) = remove_hash {
            self.settings.allowed_hashes.remove(i);
            changed = true;
        }
        if let Some(d) = dialog {
            self.open_dialog(&ctx, d);
        }
        if changed {
            self.save_settings();
        }
    }
}

fn entry_row(ui: &mut Ui, icon: &str, color: egui::Color32, text: &str, on_remove: impl FnOnce()) {
    ui.horizontal(|ui| {
        widgets::icon_badge(ui, 34.0, icon, color);
        ui.add(egui::Label::new(egui::RichText::new(util::shorten_middle(text, 70)).font(theme::mono(12.5)).color(theme::TEXT_SECONDARY)).truncate());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::icon_button(ui, theme::icons::X, Kind::Ghost, true).on_hover_text("Von der Whitelist entfernen").clicked() {
                on_remove();
            }
        });
    });
}
