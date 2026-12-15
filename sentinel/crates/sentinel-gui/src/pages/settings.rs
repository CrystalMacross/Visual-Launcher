use egui::Ui;
use sentinel_engine::Sensitivity;

use crate::app::{DialogKind, SentinelApp, ToastKind};
use crate::glass::GlassStyle;
use crate::theme;
use crate::util;
use crate::widgets::{self, Kind};

impl SentinelApp {
    pub fn page_settings(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        widgets::heading(ui, "Einstellungen");
        widgets::subtitle(ui, "Passe an, wie gründlich und wie streng Sentinel prüft.");
        ui.add_space(18.0);
        let mut changed = false;

        // ---- Erkennung
        widgets::card(ui, GlassStyle::card(), 26.0, |ui| {
            widgets::card_title(ui, "Erkennung");
            ui.add_space(8.0);
            changed |= widgets::toggle_row(
                ui,
                "Heuristische Analyse",
                "Bewertet Programme, Skripte und Dokumente anhand verdächtiger Merkmale – auch ohne bekannte Signatur.",
                &mut self.settings.heuristics,
            );
            widgets::separator(ui);
            let mut idx = match self.settings.sensitivity {
                Sensitivity::Low => 0,
                Sensitivity::Normal => 1,
                Sensitivity::High => 2,
            };
            let before = idx;
            widgets::setting_row(ui, "Empfindlichkeit", "Höher findet mehr, meldet aber auch öfter harmlose Dateien (Fehlalarme).", 300.0, |ui| {
                widgets::segmented(ui, &mut idx, &["Niedrig", "Normal", "Hoch"]);
            });
            if idx != before {
                self.settings.sensitivity = [Sensitivity::Low, Sensitivity::Normal, Sensitivity::High][idx];
                changed = true;
            }
            widgets::separator(ui);
            changed |= widgets::toggle_row(
                ui,
                "Archive und Dokumente entpacken",
                "ZIP-Dateien und Office-Dokumente (OOXML) werden mit Zip-Bomben-Schutz geprüft.",
                &mut self.settings.scan_archives,
            );
            widgets::separator(ui);
            changed |= widgets::toggle_row(
                ui,
                "Unerwünschte Programme melden",
                "Hacking-Werkzeuge und potenziell unerwünschte Programme (PUP).",
                &mut self.settings.detect_pup,
            );
        });
        ui.add_space(16.0);

        // ---- Leistung
        widgets::card(ui, GlassStyle::card(), 26.0, |ui| {
            widgets::card_title(ui, "Leistung");
            ui.add_space(8.0);
            let mut threads = self.settings.threads as u32;
            let auto = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2);
            let resp = widgets::setting_row(ui, "Scan-Threads", &format!("0 = automatisch ({auto} auf diesem Gerät)."), 190.0, |ui| {
                widgets::stepper(ui, &mut threads, 0, 32, 1, "")
            });
            if resp {
                self.settings.threads = threads as usize;
                changed = true;
            }
            widgets::separator(ui);
            let mut mb = self.settings.max_file_size_mb;
            let resp = widgets::setting_row(ui, "Maximale Dateigröße", "Größere Dateien werden nur am Anfang und Ende geprüft.", 190.0, |ui| {
                widgets::stepper(ui, &mut mb, 16, 4096, 64, "MB")
            });
            if resp {
                self.settings.max_file_size_mb = mb;
                changed = true;
            }
            widgets::separator(ui);
            changed |= widgets::toggle_row(
                ui,
                "Animationen reduzieren",
                "Schaltet den bewegten Hintergrund ab und spart Akku.",
                &mut self.settings.reduce_motion,
            );
        });
        ui.add_space(16.0);

        // ---- Updates und Feeds
        self.updates_card(ui);
        ui.add_space(16.0);
        self.feeds_card(ui);
        ui.add_space(16.0);

        // ---- Signaturen
        let mut reload = false;
        let mut import = false;
        let mut reveal = false;
        widgets::card(ui, GlassStyle::card(), 26.0, |ui| {
            widgets::card_title(ui, "Signaturen");
            let info = self.db.info();
            widgets::secondary(
                ui,
                format!(
                    "Basis-Regeln {} · {} Regeln · {} Hashes",
                    info.version,
                    util::format_count(info.rule_count as u64),
                    util::format_count(info.hash_count as u64)
                ),
            );
            ui.add_space(6.0);
            use sentinel_engine::signatures::Origin;
            for (origin, label) in [
                (Origin::Builtin, "Eingebaut"),
                (Origin::Feed, "Signatur-Update"),
                (Origin::External, "Externe Feeds"),
                (Origin::User, "Eigene Dateien"),
            ] {
                let group: Vec<_> = info.sources.iter().filter(|s| s.origin == origin).collect();
                if group.is_empty() {
                    continue;
                }
                let (rules, hashes) = group.iter().fold((0, 0), |(r, h), s| (r + s.rules, h + s.hashes));
                let files = if group.len() == 1 { String::new() } else { format!("{} Dateien, ", group.len()) };
                ui.label(
                    egui::RichText::new(format!(
                        "•  {label}  –  {files}{} {}, {} {}",
                        rules,
                        util::plural(rules as u64, "Regel", "Regeln"),
                        util::format_count(hashes as u64),
                        util::plural(hashes as u64, "Hash", "Hashes")
                    ))
                    .font(theme::regular(13.0))
                    .color(theme::TEXT_SECONDARY),
                );
            }
            for w in info.warnings.iter().take(6) {
                ui.add(egui::Label::new(egui::RichText::new(format!("!  {w}")).font(theme::regular(12.5)).color(theme::ORANGE)).wrap());
            }
            if info.warnings.len() > 6 {
                ui.label(
                    egui::RichText::new(format!("!  … und {} weitere Hinweise", info.warnings.len() - 6))
                        .font(theme::regular(12.5))
                        .color(theme::ORANGE),
                );
            }
            if let Some(msg) = &self.hash_import_info {
                ui.add_space(4.0);
                widgets::secondary(ui, msg.clone());
            }
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                if widgets::button(ui, "Hash-Liste importieren …", Some(theme::icons::FILE_ARROW_DOWN), Kind::Secondary).clicked() {
                    import = true;
                }
                if widgets::button(ui, "Neu laden", Some(theme::icons::ARROW_CLOCKWISE), Kind::Secondary).clicked() {
                    reload = true;
                }
                if widgets::button(ui, "Ordner öffnen", Some(theme::icons::FOLDER_OPEN), Kind::Ghost).clicked() {
                    reveal = true;
                }
            });
            ui.add_space(6.0);
            widgets::secondary(ui, "Eigene Regeln (*.json) und Hash-Listen (*.hashes) im Signaturordner werden automatisch geladen.");
        });
        if import {
            self.open_dialog(&ctx, DialogKind::ImportHashes);
        }
        if reload {
            self.reload_signatures();
            self.toast(ToastKind::Success, "Signaturen neu geladen.", now);
        }
        if reveal {
            let dir = self.paths.signatures_dir();
            std::fs::create_dir_all(&dir).ok();
            util::reveal_in_file_manager(&dir);
        }
        ui.add_space(16.0);

        // ---- Über
        widgets::card(ui, GlassStyle::card(), 26.0, |ui| {
            widgets::card_title(ui, "Über Sentinel");
            ui.add_space(4.0);
            widgets::secondary(ui, format!("Version {} · Rust · egui", sentinel_engine::VERSION));
            widgets::secondary(ui, format!("Datenordner: {}", self.paths.root().display()));
            ui.add_space(6.0);
            widgets::secondary(
                ui,
                "Sentinel ist ein Prototyp: Er ersetzt keinen vollwertigen Virenschutz mit Kernel-Treiber, Cloud-Anbindung und laufender Bedrohungsanalyse.",
            );
        });

        if changed {
            self.save_settings();
        }
    }
}
