#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod icon;
mod model;
#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
mod tray;
mod ui;

use std::fs::File;
use std::sync::OnceLock;

use eframe::egui;

static INSTANCE_LOCK: OnceLock<File> = OnceLock::new();

fn main() -> eframe::Result<()> {
    env_logger::init();
    match model::acquire_instance_lock() {
        Ok(Some(file)) => {
            let _ = INSTANCE_LOCK.set(file);
        }
        Ok(None) => {
            eprintln!("stretching is already running");
            return Ok(());
        }
        Err(error) => {
            eprintln!("could not create the single-instance lock: {error}");
        }
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Stretching")
            .with_inner_size([app::WINDOW_W, app::WINDOW_H])
            .with_min_inner_size([app::WINDOW_W, app::WINDOW_H])
            .with_max_inner_size([app::WINDOW_W, app::WINDOW_H])
            .with_resizable(false)
            .with_decorations(true)
            .with_icon(icon::icon_data())
            .with_app_id("stretching"),
        centered: true,
        vsync: true,
        follow_system_theme: false,
        default_theme: eframe::Theme::Dark,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    eframe::run_native(
        "Stretching",
        options,
        Box::new(|cc| Box::new(app::Stretching::new(cc))),
    )
}
