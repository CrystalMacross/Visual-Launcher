// Unter Windows kein Konsolenfenster im Release-Build.
#![cfg_attr(all(not(debug_assertions), windows), windows_subsystem = "windows")]

use sentinel_engine::DataPaths;
use sentinel_gui::app::SentinelApp;
use sentinel_gui::icon;

fn main() -> eframe::Result {
    let paths = std::env::args().skip_while(|a| a != "--data-dir").nth(1).map(DataPaths::at).unwrap_or_else(DataPaths::default_location);

    let size = std::env::args()
        .skip_while(|a| a != "--size")
        .nth(1)
        .and_then(|s| s.split_once('x').and_then(|(w, h)| Some([w.parse::<f32>().ok()?, h.parse::<f32>().ok()?])))
        .unwrap_or([1240.0, 800.0]);
    let viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Sentinel")
        .with_inner_size(size)
        .with_min_inner_size([980.0, 640.0])
        .with_icon(eframe::egui::IconData { rgba: icon::rgba(128), width: 128, height: 128 });
    let options = eframe::NativeOptions { viewport, ..Default::default() };

    // Hilfsoptionen für Vorführung und Screenshots
    let args: Vec<String> = std::env::args().collect();
    let flag = |name: &str| args.iter().any(|a| a == name);
    let value = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let demo = flag("--demo");
    let demo_clean = flag("--demo-clean");
    let page = value("--page");
    let start_scan = value("--start-scan");

    eframe::run_native(
        "Sentinel",
        options,
        Box::new(move |cc| {
            let mut app = SentinelApp::new(cc, paths);
            if demo || demo_clean {
                app.load_demo(demo);
            }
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
    )
}
