// Unter Windows kein Konsolenfenster im Release-Build.
#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

use sentinel_engine::DataPaths;
use sentinel_engine::journal::{format_ts, now_ts};
use sentinel_gui::app::SentinelApp;
use sentinel_gui::icon;

/// Hängt eine Zeile an `crash.log` im Datenordner an. Ohne Konsole (Windows-GUI) wären Fehler sonst unsichtbar.
fn write_crash_log(paths: &DataPaths, text: &str) {
    use std::io::Write;
    let _ = std::fs::create_dir_all(paths.root());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(paths.root().join("crash.log")) {
        let _ = writeln!(f, "[{}] {text}", format_ts(now_ts()));
    }
}

fn install_panic_log(paths: &DataPaths) {
    let paths = paths.clone();
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        write_crash_log(&paths, &format!("Panic: {info}"));
        default_hook(info);
    }));
}

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let flag = |name: &str| args.iter().any(|a| a == name);
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();

    let paths = value("--data-dir").map(DataPaths::at).unwrap_or_else(DataPaths::default_location);
    install_panic_log(&paths);

    let size = value("--size")
        .and_then(|s| s.split_once('x').and_then(|(w, h)| Some([w.parse::<f32>().ok()?, h.parse::<f32>().ok()?])))
        .unwrap_or([1240.0, 800.0]);
    let viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Sentinel")
        .with_inner_size(size)
        .with_min_inner_size([980.0, 640.0])
        .with_icon(eframe::egui::IconData { rgba: icon::rgba(128), width: 128, height: 128 });
    let options = eframe::NativeOptions { viewport, ..Default::default() };

    // Hilfsoptionen für Entwicklung, Vorführung und Screenshots
    let demo = flag("--demo");
    let demo_clean = flag("--demo-clean");
    let page = value("--page");
    let start_scan = value("--start-scan");
    let app_paths = paths.clone();

    let result = eframe::run_native(
        "Sentinel",
        options,
        Box::new(move |cc| {
            let mut app = SentinelApp::new(cc, app_paths);
            #[cfg(feature = "demo")]
            if demo || demo_clean {
                app.load_demo(demo);
            }
            #[cfg(not(feature = "demo"))]
            let _ = (demo, demo_clean);
            if let Some(p) = &page {
                use sentinel_gui::app::Page;
                if let Some(pg) = Page::ALL.iter().find(|pg| pg.label().eq_ignore_ascii_case(p)) {
                    app.page = *pg;
                }
            }
            if let Some(path) = start_scan {
                app.custom_paths = vec![path.into()];
                app.start_scan(&cc.egui_ctx, sentinel_engine::ScanKind::Custom);
            }
            Ok(Box::new(app))
        }),
    );

    if let Err(e) = &result {
        write_crash_log(&paths, &format!("Fenster konnte nicht gestartet werden: {e}"));
        // Im Windows-GUI-Modus gibt es keine Konsole – der Fehler muss in einem Dialog erscheinen.
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Sentinel")
            .set_description(format!(
                "Sentinel konnte das Fenster nicht starten.\n\n{e}\n\n\
                 Häufige Ursache: Die Grafikkarte bzw. der Treiber unterstützt kein OpenGL 3.3 \
                 (z. B. in einer virtuellen Maschine oder Remote-Sitzung). Aktualisiere den Grafiktreiber.\n\n\
                 Details stehen in:\n{}",
                paths.root().join("crash.log").display()
            ))
            .show();
    }
    result
}
