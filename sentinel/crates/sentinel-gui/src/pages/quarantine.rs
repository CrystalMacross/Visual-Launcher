use egui::{Align, Layout, Ui};
use sentinel_engine::journal::format_ts;

use crate::app::{Confirm, ConfirmAction, SentinelApp, file_name};
use crate::glass::GlassStyle;
use crate::theme;
use crate::util;
use crate::widgets::{self, Kind};

impl SentinelApp {
    pub fn page_quarantine(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        widgets::heading(ui, "Quarantäne");
        widgets::subtitle(ui, "Isolierte Dateien sind verschlüsselt abgelegt und können nichts mehr ausrichten.");
        ui.add_space(18.0);

        let mut restore: Option<String> = None;
        let mut delete: Option<(String, String)> = None;
        let mut clear = false;
        let count = self.q_items.len();

        widgets::card(ui, GlassStyle::card(), 26.0, |ui| {
            ui.horizontal(|ui| {
                widgets::icon_badge(ui, 52.0, theme::icons::ARCHIVE_BOX, theme::ORANGE);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        egui::RichText::new(if count == 0 { "Die Quarantäne ist leer".to_string() } else { format!("{count} Datei(en) isoliert") })
                            .font(theme::display(22.0))
                            .color(theme::TEXT),
                    );
                    let size: u64 = self.q_items.iter().map(|i| i.size).sum();
                    widgets::secondary(
                        ui,
                        if count == 0 {
                            "Gefundene Bedrohungen landen hier.".to_string()
                        } else {
                            format!("Gesamtgröße {}", util::format_bytes(size))
                        },
                    );
                });
                if count > 0 {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button(ui, "Alle löschen", Some(theme::icons::TRASH), Kind::Danger).clicked() {
                            clear = true;
                        }
                    });
                }
            });
            if count == 0 {
                widgets::empty_state(ui, theme::icons::SHIELD_CHECK, "Alles in Ordnung", "Es wurden keine Dateien isoliert.");
            }
            for item in &self.q_items {
                ui.add_space(12.0);
                widgets::separator(ui);
                ui.add_space(12.0);
                ui.horizontal_top(|ui| {
                    widgets::icon_badge(ui, 46.0, theme::icons::FILE_LOCK, theme::ORANGE);
                    let mid_w = (ui.available_width() - 290.0).max(200.0);
                    ui.allocate_ui_with_layout(egui::vec2(mid_w, 10.0), Layout::top_down(Align::Min), |ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(8.0, 4.0);
                            ui.label(egui::RichText::new(file_name(&item.original_path)).font(theme::semibold(15.5)).color(theme::TEXT));
                            widgets::verdict_chip(ui, item.verdict);
                            widgets::chip(ui, item.category.label(), theme::CYAN);
                        });
                        ui.label(
                            egui::RichText::new(util::shorten_middle(&item.original_path.display().to_string(), (mid_w / 7.3) as usize))
                                .font(theme::mono(12.0))
                                .color(theme::TEXT_SECONDARY),
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "{} · {} · {}",
                                item.detection_name,
                                util::format_bytes(item.size),
                                format_ts(item.quarantined_at)
                            ))
                            .font(theme::regular(12.5))
                            .color(theme::TEXT_TERTIARY),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        if widgets::icon_button(ui, theme::icons::TRASH, Kind::Danger, true).on_hover_text("Endgültig löschen").clicked() {
                            delete = Some((item.id.clone(), file_name(&item.original_path)));
                        }
                        if widgets::button(ui, "Wiederherstellen", Some(theme::icons::ARROW_COUNTER_CLOCKWISE), Kind::Secondary).clicked() {
                            restore = Some(item.id.clone());
                        }
                    });
                });
            }
        });

        if let Some(id) = restore {
            self.restore_from_quarantine(&id, now);
        }
        if let Some((id, name)) = delete {
            self.confirm = Some(Confirm {
                title: "Endgültig löschen?".into(),
                message: format!("„{name}“ wird unwiderruflich aus der Quarantäne gelöscht."),
                confirm_label: "Löschen".into(),
                danger: true,
                action: ConfirmAction::DeleteQuarantine(id),
            });
        }
        if clear {
            self.confirm = Some(Confirm {
                title: "Quarantäne leeren?".into(),
                message: format!("Alle {count} isolierten Dateien werden unwiderruflich gelöscht."),
                confirm_label: "Alle löschen".into(),
                danger: true,
                action: ConfirmAction::ClearQuarantine,
            });
        }
        ui.add_space(16.0);
        widgets::info_note(
            ui,
            theme::icons::LOCK,
            "Beim Wiederherstellen wird die Datei an ihren ursprünglichen Ort zurückgelegt. Bestehende Dateien werden nie überschrieben.",
            theme::CYAN,
        );
    }
}
