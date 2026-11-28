use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use eframe::egui;
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

#[derive(Clone, Copy, Debug)]
pub enum TrayCommand {
    Show,
    TogglePause,
    RemindNow,
    Quit,
}

pub struct Tray {
    _icon: TrayIcon,
    receiver: Receiver<TrayCommand>,
}

impl Tray {
    pub fn try_recv(&self) -> Option<TrayCommand> {
        self.receiver.try_recv().ok()
    }
}

pub fn create(ctx: &egui::Context) -> Option<Tray> {
    let (sender, receiver) = channel();

    let menu = Menu::new();
    let show = MenuItem::with_id("show", "Show Stretching", true, None);
    let toggle = MenuItem::with_id("toggle", "Pause / resume reminders", true, None);
    let now = MenuItem::with_id("now", "Remind me now", true, None);
    let separator = PredefinedMenuItem::separator();
    let quit = MenuItem::with_id("quit", "Quit", true, None);
    menu.append_items(&[&show, &toggle, &now, &separator, &quit])
        .ok()?;

    let icon = Icon::from_rgba(crate::icon::icon_rgba(), 64, 64).ok()?;
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Stretching")
        .with_icon(icon)
        .build()
        .ok()?;

    let menu_sender = sender.clone();
    let menu_ctx = ctx.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        let command = match event.id.as_ref() {
            "show" => Some(TrayCommand::Show),
            "toggle" => Some(TrayCommand::TogglePause),
            "now" => Some(TrayCommand::RemindNow),
            "quit" => Some(TrayCommand::Quit),
            _ => None,
        };
        if let Some(command) = command {
            let _ = menu_sender.send(command);
            menu_ctx.request_repaint();
        }
    })));

    let click_sender = sender;
    let click_ctx = ctx.clone();
    TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            let _ = click_sender.send(TrayCommand::Show);
            click_ctx.request_repaint();
        }
    }));

    Some(Tray {
        _icon: tray,
        receiver,
    })
}
