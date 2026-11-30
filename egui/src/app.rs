use std::time::{Duration, SystemTime};

use eframe::egui::{
    self, Align2, CentralPanel, Context, Frame, Key, Rect, Sense, Stroke, ViewportBuilder,
    ViewportCommand, ViewportId, pos2, vec2,
};

use crate::model::{
    ALLOWED_SNOOZE_MINUTES, ActiveReminder, AppState, Category, MAX_INTERVAL_MINUTES,
    MIN_INTERVAL_MINUTES, Settings,
};
use crate::ui::{self, ACCENT, BG, BORDER, FAINT, MUTED, TEXT, WARNING, Weight};

pub const WINDOW_W: f32 = 400.0;
pub const WINDOW_H: f32 = 440.0;
const PAD: f32 = 20.0;

const POPUP_W: f32 = 360.0;
const POPUP_H: f32 = 190.0;

pub struct Stretching {
    state: AppState,
    active: Option<ActiveReminder>,
    #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
    tray: Option<crate::tray::Tray>,
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    quitting: bool,
}

#[derive(Clone)]
struct View {
    settings: Settings,
    paused: bool,
    popup_open: bool,
    remaining: Option<Duration>,
    progress: f32,
    next_category: Category,
    note: Option<String>,
    available: usize,
    next_snoozed: bool,
}

#[derive(Copy, Clone)]
enum PopupAction {
    Done,
    Snooze,
}

impl Stretching {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        ui::setup_fonts(&cc.egui_ctx);
        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = vec2(0.0, 0.0);
        style.spacing.button_padding = vec2(0.0, 0.0);
        cc.egui_ctx.set_style(style);

        #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
        let tray = {
            let tray = crate::tray::create(&cc.egui_ctx);
            if tray.is_none() {
                log::warn!("tray icon could not be created");
            }
            tray
        };

        Self {
            state: AppState::new(),
            active: None,
            #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
            tray,
            #[cfg(any(target_os = "windows", target_os = "macos"))]
            quitting: false,
        }
    }

    #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
    fn handle_tray(&mut self, ctx: &Context) {
        let mut commands = Vec::new();
        if let Some(tray) = &self.tray {
            while let Some(command) = tray.try_recv() {
                commands.push(command);
            }
        }
        for command in commands {
            use crate::tray::TrayCommand;
            match command {
                TrayCommand::Show => {
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                    ctx.request_repaint();
                }
                TrayCommand::TogglePause => {
                    self.state.toggle_pause();
                    ctx.request_repaint();
                }
                TrayCommand::RemindNow => self.start_reminder_now(ctx),
                TrayCommand::Quit => {
                    #[cfg(any(target_os = "windows", target_os = "macos"))]
                    {
                        self.quitting = true;
                    }
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
    }

    #[cfg(any(target_os = "windows", target_os = "macos"))]
    fn handle_close(&mut self, ctx: &Context) {
        if !ctx.input(|i| i.viewport().close_requested()) {
            return;
        }
        if !self.quitting && self.tray.is_some() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            ctx.request_repaint();
        }
    }

    fn snapshot(&self) -> View {
        View {
            settings: self.state.settings.clone(),
            paused: self.state.paused,
            popup_open: self.state.popup_open,
            remaining: self.state.remaining(),
            progress: self.state.progress(),
            next_category: self.state.next_category,
            note: self.state.note.clone(),
            available: self.state.available_categories().len(),
            next_snoozed: self.state.is_snoozed(self.state.next_category),
        }
    }

    fn handle_keys(&mut self, ctx: &Context) {
        if self.active.is_some() {
            return;
        }
        let (space, r) = ctx.input(|i| (i.key_pressed(Key::Space), i.key_pressed(Key::R)));
        if space {
            self.state.toggle_pause();
            ctx.request_repaint();
        }
        if r {
            self.start_reminder_now(ctx);
        }
    }

    fn tick(&mut self, ctx: &Context) {
        if self.active.is_some() || self.state.paused || self.state.popup_open {
            return;
        }
        let due = self
            .state
            .next_due
            .map(|due| due <= SystemTime::now())
            .unwrap_or(false);
        if due {
            self.active = Some(self.state.start_reminder());
            ctx.request_repaint();
        }
    }

    fn start_reminder_now(&mut self, ctx: &Context) {
        if self.active.is_some() || self.state.popup_open {
            return;
        }
        self.active = Some(self.state.start_reminder());
        ctx.request_repaint();
    }

    fn schedule_repaint(&self, ctx: &Context) {
        if self.active.is_some() || self.state.popup_open {
            ctx.request_repaint_after(Duration::from_secs(30));
            return;
        }
        if self.state.paused {
            return;
        }
        let Some(remaining) = self.state.remaining() else {
            return;
        };
        let minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        let focused = ctx.input(|i| i.focused);
        let cap = if minimized {
            remaining
        } else if focused {
            Duration::from_secs(1)
        } else {
            Duration::from_secs(5)
        };
        ctx.request_repaint_after(remaining.min(cap).max(Duration::from_millis(100)));
    }

    fn dashboard(&mut self, ui: &mut egui::Ui) {
        let view = self.snapshot();
        let painter = ui.painter().clone();
        let full = ui.max_rect();
        painter.rect_filled(full, 0.0, BG);

        let x = full.left() + PAD;
        let w = full.width() - PAD * 2.0;
        let mut y = full.top() + 20.0;

        ui::text(
            &painter,
            pos2(x, y),
            Align2::LEFT_TOP,
            "stretching",
            13.0,
            Weight::SemiBold,
            TEXT,
        );
        let (status, status_color) = if view.paused {
            ("paused", WARNING)
        } else if view.popup_open {
            ("reminding", ACCENT)
        } else {
            ("active", ACCENT)
        };
        ui::pill(
            &painter,
            Rect::from_min_size(pos2(x + w - 80.0, y - 2.0), vec2(80.0, 16.0)),
            status,
            status_color,
            true,
        );
        y += 28.0;

        let countdown = if view.paused {
            "paused".to_string()
        } else if view.popup_open {
            "on screen".to_string()
        } else {
            view.remaining
                .map(countdown_text)
                .unwrap_or_else(|| "--:--".to_string())
        };
        ui::text(
            &painter,
            pos2(x, y),
            Align2::LEFT_TOP,
            countdown,
            44.0,
            Weight::Display,
            if view.paused { MUTED } else { TEXT },
        );
        y += 52.0;

        let track = Rect::from_min_size(pos2(x, y), vec2(w, 2.0));
        painter.rect_filled(track, 0.0, BORDER);
        let progress = if view.paused {
            0.0
        } else if view.popup_open {
            1.0
        } else {
            view.progress.clamp(0.0, 1.0)
        };
        if progress > 0.0 {
            painter.rect_filled(
                Rect::from_min_size(track.min, vec2(track.width() * progress, 2.0)),
                0.0,
                ACCENT,
            );
        }
        y += 10.0;

        let caption = if view.paused {
            "no nudges until you resume".to_string()
        } else if view.popup_open {
            "waiting for you to dismiss it".to_string()
        } else if view.available == 0 {
            "add messages to messages.json".to_string()
        } else if view.next_snoozed {
            format!(
                "snoozed {}m  ·  then every {}m",
                view.settings.snooze_minutes,
                view.settings.interval(view.next_category)
            )
        } else {
            format!(
                "next {}  ·  every {}m",
                view.next_category.name().to_lowercase(),
                view.settings.interval(view.next_category)
            )
        };
        ui::text(
            &painter,
            pos2(x, y),
            Align2::LEFT_TOP,
            caption,
            9.5,
            Weight::Regular,
            MUTED,
        );
        y += 20.0;

        let actions_enabled = !view.popup_open;
        let primary = ui::button(
            ui,
            Rect::from_min_size(pos2(x, y), vec2(96.0, 32.0)),
            ui.id().with("toggle-pause"),
            if view.paused { "Resume" } else { "Pause" },
            if view.paused {
                ui::Icon::Play
            } else {
                ui::Icon::Pause
            },
            true,
            actions_enabled,
        );
        if actions_enabled && primary.clicked() {
            self.state.toggle_pause();
            ui.ctx().request_repaint();
        }
        let secondary = ui::button(
            ui,
            Rect::from_min_size(pos2(x + 104.0, y), vec2(70.0, 32.0)),
            ui.id().with("remind-now"),
            "Now",
            ui::Icon::Zap,
            false,
            actions_enabled,
        );
        if actions_enabled && secondary.clicked() {
            self.start_reminder_now(ui.ctx());
        }
        y += 48.0;

        painter.rect_filled(Rect::from_min_size(pos2(x, y), vec2(w, 1.0)), 0.0, BORDER);
        y += 12.0;

        self.category_rows(ui, &painter, &view, x, y, w);
        y += 38.0 * 4.0;
        painter.rect_filled(Rect::from_min_size(pos2(x, y), vec2(w, 1.0)), 0.0, BORDER);
        y += 12.0;

        self.snooze_row(ui, &painter, &view, x, y, w);

        self.footer(ui, &painter, &view, full);
    }

    fn category_rows(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        view: &View,
        x: f32,
        top: f32,
        width: f32,
    ) {
        for (index, category) in Category::ALL.iter().enumerate() {
            let enabled = view.settings.enabled(*category);
            let interval = view.settings.interval(*category);
            let row = Rect::from_min_size(pos2(x, top + index as f32 * 38.0), vec2(width, 38.0));
            if index < 3 {
                painter.rect_filled(
                    Rect::from_min_size(pos2(x, row.bottom()), vec2(width, 1.0)),
                    0.0,
                    BORDER,
                );
            }
            let center = row.center().y;
            painter.circle_filled(
                pos2(x + 4.0, center),
                3.0,
                if enabled {
                    ui::rgb(category.color())
                } else {
                    FAINT
                },
            );
            ui::text(
                painter,
                pos2(x + 15.0, center),
                Align2::LEFT_CENTER,
                category.name(),
                11.0,
                Weight::Regular,
                if enabled { TEXT } else { MUTED },
            );

            let toggle_rect =
                Rect::from_min_size(pos2(row.right() - 30.0, center - 8.0), vec2(30.0, 16.0));
            let plus_rect = Rect::from_min_size(
                pos2(toggle_rect.left() - 10.0 - 18.0, center - 9.0),
                vec2(18.0, 18.0),
            );
            let value_rect = Rect::from_min_size(
                pos2(plus_rect.left() - 30.0, center - 9.0),
                vec2(30.0, 18.0),
            );
            let minus_rect = Rect::from_min_size(
                pos2(value_rect.left() - 18.0, center - 9.0),
                vec2(18.0, 18.0),
            );
            let name_rect =
                Rect::from_min_size(row.min, vec2(minus_rect.left() - row.left() - 8.0, 38.0));

            let name_response = ui.interact(
                name_rect,
                ui.id().with(("cat-name", category.key())),
                Sense::click(),
            );
            let toggle_response = ui.interact(
                toggle_rect,
                ui.id().with(("cat-toggle", category.key())),
                Sense::click(),
            );
            ui::toggle(painter, toggle_rect, enabled, ACCENT);
            ui::set_pointer_cursor(ui, &name_response);
            ui::set_pointer_cursor(ui, &toggle_response);

            if self.row_step(
                ui,
                painter,
                minus_rect,
                ("cat-minus", category.key()),
                ui::Icon::Minus,
            ) {
                self.state.set_interval(
                    *category,
                    interval.saturating_sub(5).max(MIN_INTERVAL_MINUTES),
                );
                ui.ctx().request_repaint();
            }
            if self.row_step(
                ui,
                painter,
                plus_rect,
                ("cat-plus", category.key()),
                ui::Icon::Plus,
            ) {
                self.state
                    .set_interval(*category, (interval + 5).min(MAX_INTERVAL_MINUTES));
                ui.ctx().request_repaint();
            }
            ui::text(
                painter,
                value_rect.center(),
                Align2::CENTER_CENTER,
                format!("{interval}m"),
                9.5,
                Weight::Medium,
                if enabled { MUTED } else { FAINT },
            );

            if name_response.clicked() || toggle_response.clicked() {
                self.state.toggle_category(*category);
                ui.ctx().request_repaint();
            }
        }
    }

    fn row_step(
        &self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        rect: Rect,
        id: (&'static str, &'static str),
        icon: ui::Icon,
    ) -> bool {
        let response = ui.interact(rect, ui.id().with(id), Sense::click());
        if response.hovered() {
            painter.rect_filled(rect, egui::Rounding::same(4.0), ui::rgb(0x111111));
        }
        ui::icon(
            painter,
            icon,
            rect.center(),
            10.0,
            if response.hovered() { TEXT } else { MUTED },
        );
        ui::set_pointer_cursor(ui, &response);
        response.clicked()
    }

    fn snooze_row(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        view: &View,
        x: f32,
        y: f32,
        width: f32,
    ) {
        ui::text(
            painter,
            pos2(x, y + 11.0),
            Align2::LEFT_CENTER,
            "snooze",
            9.5,
            Weight::Regular,
            MUTED,
        );
        let total = 4.0 * 28.0 + 3.0 * 4.0;
        let start = x + width - total;
        for (index, minutes) in ALLOWED_SNOOZE_MINUTES.iter().enumerate() {
            let chip_rect =
                Rect::from_min_size(pos2(start + index as f32 * 32.0, y), vec2(28.0, 22.0));
            let response = ui::chip(
                ui,
                chip_rect,
                ui.id().with(("snooze", minutes)),
                &format!("{minutes}m"),
                view.settings.snooze_minutes == *minutes,
                ACCENT,
                true,
            );
            if response.clicked() {
                self.state.set_snooze(*minutes);
                ui.ctx().request_repaint();
            }
        }
    }

    fn footer(&mut self, ui: &mut egui::Ui, painter: &egui::Painter, view: &View, full: Rect) {
        let y = full.bottom() - 20.0;
        let x = full.left() + PAD;
        let note_color = if view
            .note
            .as_ref()
            .map(|note| note.starts_with("Could not") || note.starts_with("Keep"))
            .unwrap_or(false)
        {
            WARNING
        } else {
            FAINT
        };
        let label = view
            .note
            .clone()
            .unwrap_or_else(|| "local only".to_string());
        ui::text(
            painter,
            pos2(x, y),
            Align2::LEFT_CENTER,
            label,
            9.0,
            Weight::Regular,
            note_color,
        );

        let reload = "reload";
        let reload_width = ui::text_width(painter, reload, 9.0, Weight::Regular);
        let rect = Rect::from_min_size(
            pos2(full.right() - PAD - reload_width - 16.0, y - 9.0),
            vec2(reload_width + 16.0, 18.0),
        );
        let response = ui.interact(rect, ui.id().with("reload-messages"), Sense::click());
        let color = if response.hovered() { TEXT } else { FAINT };
        ui::icon(
            painter,
            ui::Icon::Refresh,
            pos2(rect.left() + 4.0, y),
            10.0,
            color,
        );
        ui::text(
            painter,
            pos2(rect.left() + 14.0, y),
            Align2::LEFT_CENTER,
            reload,
            9.0,
            Weight::Regular,
            color,
        );
        ui::set_pointer_cursor(ui, &response);
        if response.clicked() {
            self.state.reload_messages();
            ui.ctx().request_repaint();
        }
    }

    fn show_reminder(&mut self, ctx: &Context) {
        let Some(active) = self.active.clone() else {
            return;
        };
        let monitor = ctx
            .input(|i| i.viewport().monitor_size)
            .unwrap_or(vec2(1440.0, 900.0));
        let position = pos2(
            (monitor.x - POPUP_W - 24.0).max(0.0),
            (monitor.y - POPUP_H - 24.0).max(0.0),
        );
        let viewport_id = ViewportId::from_hash_of("stretching-reminder");
        let builder = ViewportBuilder::default()
            .with_title("Stretching reminder")
            .with_inner_size(vec2(POPUP_W, POPUP_H))
            .with_position(position)
            .with_resizable(false)
            .with_decorations(false)
            .with_always_on_top()
            .with_taskbar(false)
            .with_active(true)
            .with_app_id("stretching-reminder");

        let action = ctx.show_viewport_immediate(viewport_id, builder, |ctx, _class| {
            let mut action = None;
            CentralPanel::default()
                .frame(Frame::none().fill(BG))
                .show(ctx, |ui| {
                    action = draw_reminder(ui, &active);
                });
            if ctx.input(|i| i.viewport().close_requested()) {
                action = Some(PopupAction::Done);
            }
            action
        });

        if let Some(action) = action {
            match action {
                PopupAction::Done => self.state.dismiss(),
                PopupAction::Snooze => self.state.snooze(),
            }
            self.active = None;
            ctx.send_viewport_cmd_to(viewport_id, ViewportCommand::Close);
            ctx.request_repaint();
        }
    }
}

impl eframe::App for Stretching {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
        self.handle_tray(ctx);
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        self.handle_close(ctx);
        self.handle_keys(ctx);
        self.tick(ctx);

        CentralPanel::default()
            .frame(Frame::none().fill(BG))
            .show(ctx, |ui| self.dashboard(ui));

        self.show_reminder(ctx);
        self.schedule_repaint(ctx);
    }
}

fn draw_reminder(ui: &mut egui::Ui, active: &ActiveReminder) -> Option<PopupAction> {
    let painter = ui.painter().clone();
    let rect = ui.max_rect();
    painter.rect(rect, 0.0, BG, Stroke::new(1.0_f32, BORDER));

    let category = active.category;
    let accent = category
        .map(|category| ui::rgb(category.color()))
        .unwrap_or(ACCENT);
    let name = category
        .map(|category| category.name().to_lowercase())
        .unwrap_or_else(|| "reminder".to_string());

    painter.circle_filled(pos2(rect.left() + 20.0, rect.top() + 24.0), 3.5, accent);
    ui::text(
        &painter,
        pos2(rect.left() + 30.0, rect.top() + 24.0),
        Align2::LEFT_CENTER,
        name,
        9.5,
        Weight::Regular,
        MUTED,
    );

    let message_pos = pos2(rect.left() + 18.0, rect.top() + 50.0);
    let button_top = rect.bottom() - 18.0 - 30.0;
    let message_area = Rect::from_min_size(
        message_pos,
        vec2(
            rect.width() - 36.0,
            (button_top - 8.0 - message_pos.y).max(0.0),
        ),
    );
    let clipped = painter.with_clip_rect(message_area);
    let galley = clipped.layout(
        active.message.clone(),
        ui::font_id(18.0, Weight::Regular),
        TEXT,
        message_area.width(),
    );
    clipped.galley(message_pos, galley, TEXT);

    ui::text(
        &painter,
        pos2(rect.left() + 18.0, button_top + 15.0),
        Align2::LEFT_CENTER,
        "esc  ·  s",
        9.0,
        Weight::Regular,
        FAINT,
    );

    let done_rect = Rect::from_min_size(
        pos2(rect.right() - 18.0 - 64.0, button_top),
        vec2(64.0, 30.0),
    );
    let snooze_rect = Rect::from_min_size(
        pos2(done_rect.left() - 8.0 - 100.0, button_top),
        vec2(100.0, 30.0),
    );

    let mut action = None;
    let snooze = ui::button(
        ui,
        snooze_rect,
        ui.id().with("reminder-snooze"),
        &format!("Snooze {}m", active.snooze_minutes),
        ui::Icon::Clock,
        false,
        true,
    );
    if snooze.clicked() {
        action = Some(PopupAction::Snooze);
    }
    let done = ui::button(
        ui,
        done_rect,
        ui.id().with("reminder-done"),
        "Done",
        ui::Icon::Check,
        true,
        true,
    );
    if done.clicked() {
        action = Some(PopupAction::Done);
    }

    if action.is_none() {
        if ui.input(|i| {
            i.key_pressed(Key::Escape) || i.key_pressed(Key::Enter) || i.key_pressed(Key::Space)
        }) {
            action = Some(PopupAction::Done);
        } else if ui.input(|i| i.key_pressed(Key::S)) {
            action = Some(PopupAction::Snooze);
        }
    }

    action
}

fn countdown_text(remaining: Duration) -> String {
    let total = remaining.as_secs();
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::countdown_text;
    use std::time::Duration;

    #[test]
    fn countdown_formats_minutes_and_hours() {
        assert_eq!(countdown_text(Duration::from_secs(30 * 60)), "30:00");
        assert_eq!(countdown_text(Duration::from_secs(59)), "00:59");
        assert_eq!(countdown_text(Duration::from_secs(3661)), "1:01:01");
    }
}
