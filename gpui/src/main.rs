#![cfg_attr(windows, windows_subsystem = "windows")]

mod assets;
mod dashboard;
mod model;
mod reminder;
mod theme;

use std::borrow::Cow;
use std::fs::File;
use std::sync::OnceLock;

use assets::Assets;
use dashboard::Dashboard;
use gpui::{App, Application};

static INSTANCE_LOCK: OnceLock<File> = OnceLock::new();

fn main() {
    match model::acquire_instance_lock() {
        Ok(Some(file)) => {
            let _ = INSTANCE_LOCK.set(file);
        }
        Ok(None) => {
            eprintln!("stretching is already running");
            return;
        }
        Err(error) => {
            eprintln!("could not create the single-instance lock: {error}");
        }
    }

    Application::new().with_assets(Assets).run(|cx: &mut App| {
        let fonts: Vec<Cow<'static, [u8]>> = vec![
            Cow::Borrowed(include_bytes!("../assets/fonts/Inter.ttf")),
            Cow::Borrowed(include_bytes!(
                "../assets/fonts/InstrumentSerif-Regular.ttf"
            )),
        ];
        if let Err(error) = cx.text_system().add_fonts(fonts) {
            eprintln!("could not load the bundled fonts: {error}");
        }

        Dashboard::open_window(cx);
    });
}
