use egui::{Align, Layout, Ui};
use sentinel_engine::journal::format_ts;

use super::overview::journal_icon;
use crate::app::{Confirm, ConfirmAction, SentinelApp};
use crate::glass::GlassStyle;
use crate::theme;
use crate::util;
use crate::widgets::{self, Kind};

impl SentinelApp {
    pub fn page_journal(&mut self, ui: &mut Ui) {
        widgets::heading(ui, "Protokoll");
        widgets::subtitle(ui, "Alles, was Sentinel getan hat – Scans, Funde, Isolierungen und Änderungen.");
        ui.add_space(18.0);

        let mut clear = false;
        widgets::card(ui, GlassStyle::card(), 26.0, |ui| {
            ui.horizontal(|ui| {
                widgets::card_title(ui, &format!("{} Einträge", self.journal_entries.len()));
                if !self.journal_entries.is_empty() {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button(ui, "Protokoll leeren", Some(theme::icons::TRASH), Kind::Secondary).clicked() {
                            clear = true;
                        }
                    });
                }
            });
            if self.journal_entries.is_empty() {
                widgets::empty_state(
                    ui,
                    theme::icons::CLOCK_COUNTER_CLOCKWISE,
                    "Noch nichts protokolliert",
                    "Hier erscheinen Scans, Funde und Aktionen.",
                );
            }
            for (i, e) in self.journal_entries.iter().enumerate() {
                if i > 0 {
                    ui.add_space(8.0);
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let (icon, color) = journal_icon(e.kind);
                    widgets::icon_badge(ui, 38.0, icon, color);
                    // Zeitstempel rechts; der Text links bekommt den restlichen Platz
                    let left_w = (ui.available_width() - 150.0).max(160.0);
                    ui.allocate_ui_with_layout(egui::vec2(left_w, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(left_w);
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.add(egui::Label::new(egui::RichText::new(&e.title).font(theme::semibold(14.5)).color(theme::TEXT)).truncate());
                        if !e.detail.is_empty() {
                            let max_chars = ((left_w / 7.4) as usize).clamp(16, 120);
                            ui.label(
                                egui::RichText::new(util::shorten_middle(&e.detail, max_chars)).font(theme::mono(12.0)).color(theme::TEXT_SECONDARY),
                            );
                        }
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(egui::RichText::new(format_ts(e.ts)).font(theme::regular(12.5)).color(theme::TEXT_TERTIARY));
                    });
                });
                if i + 1 < self.journal_entries.len() {
                    widgets::separator(ui);
                }
            }
        });
        if clear {
            self.confirm = Some(Confirm {
                title: "Protokoll leeren?".into(),
                message: "Alle Einträge werden gelöscht. Quarantäne und Einstellungen bleiben unverändert.".into(),
                confirm_label: "Leeren".into(),
                danger: true,
                action: ConfirmAction::ClearJournal,
            });
        }
    }
}
