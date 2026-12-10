#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! SpeedyPad – schneller, schlanker Texteditor mit Tabs.
//!
//! Aufbau:
//! - `textfile`: Kodierung (UTF-8/16, ANSI) und Zeilenenden erkennen und beibehalten
//! - `syntax`: Hervorhebung für XML/HTML, Batch, CSV, INI, JSON, Log, PowerShell …
//! - `settings`: Einstellungen und Sitzung (Tabs inkl. ungespeicherter Inhalte)
//! - `app`: Editor (egui)
//! - `instance`, `winsys`: ein Fenster für alle Dateien, Windows-Integration

mod app;
mod i18n;
mod instance;
#[cfg(target_os = "macos")]
mod macos;
mod settings;
mod syntax;
mod textfile;
mod winsys;

use std::path::PathBuf;
use std::sync::Arc;

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--set-default") {
        winsys::open_default_settings();
        return Ok(());
    }
    let files: Vec<PathBuf> = args.iter().filter(|a| !a.starts_with("--")).map(PathBuf::from).collect();

    // Läuft SpeedyPad schon? Dann Dateien dort als neue Tabs öffnen und hier beenden.
    if std::env::var_os("SPEEDYPAD_DEMO").is_none() {
        if instance::forward(&files) {
            return Ok(());
        }
        instance::listen();
    }

    #[cfg(target_os = "macos")]
    macos::install();
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let s = settings::load();
    i18n::set(s.lang.unwrap_or_else(i18n::system));
    // Für Website-Screenshots: SPEEDYPAD_LANG=de|en
    match std::env::var("SPEEDYPAD_LANG").as_deref() {
        Ok("de") => i18n::set(i18n::Lang::De),
        Ok("en") => i18n::set(i18n::Lang::En),
        _ => {}
    }

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("SpeedyPad")
        .with_app_id(if cfg!(target_os = "linux") { "ch.sabineundmarc.speedypad" } else { "SpeedyPad" })
        .with_inner_size([1100.0, 760.0])
        .with_min_inner_size([520.0, 360.0])
        .with_drag_and_drop(true);
    if let Ok(img) = image::load_from_memory(include_bytes!("../assets/speedypad-256.png")) {
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        viewport = viewport.with_icon(Arc::new(egui::IconData { rgba: rgba.into_raw(), width, height }));
    }
    // Für Website-Screenshots: feste Fenstergröße (SPEEDYPAD_DEMO gesetzt)
    let demo = std::env::var_os("SPEEDYPAD_DEMO").is_some();
    if demo {
        viewport = viewport.with_inner_size([800.0, 520.0]).with_position([40.0, 40.0]);
    }
    let options = eframe::NativeOptions { viewport, persist_window: !demo, centered: !demo, ..Default::default() };
    eframe::run_native("SpeedyPad", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, files)))))
}
