use std::time::{Duration, SystemTime};

use eframe::egui::{
    self, Align2, CentralPanel, Color32, Context, Frame, Key, Rect, Sense, Stroke, ViewportBuilder,
    ViewportCommand, ViewportId, pos2, vec2,
};

use crate::model::{
    ALLOWED_SNOOZE_MINUTES, ActiveReminder, AppState, Category, MAX_INTERVAL_MINUTES,
    MIN_INTERVAL_MINUTES, Settings,
};
use crate::ui::{
    self, ACCENT, ACCENT_DEEP, BG_BOTTOM, BG_TOP, FAINT, MUTED, SURFACE, TEXT, WARNING, Weight,
    blend, with_alpha,
};

pub const WINDOW_W: f32 = 440.0;
pub const WINDOW_H: f32 = 720.0;
const PAD: f32 = 22.0;
const CONTENT_W: f32 = WINDOW_W - PAD * 2.0;

const POPUP_W: f32 = 420.0;
const POPUP_H: f32 = 232.0;

pub struct Stretching {
    state: AppState,
    active: Option<ActiveReminder>,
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
    empty: [bool; 4],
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
        Self {
            state: AppState::new(),
            active: None,
        }
    }

    fn snapshot(&self) -> View {
        let empty = [
            self.state.messages.get(Category::Posture).is_empty(),
            self.state.messages.get(Category::Stretch).is_empty(),
            self.state.messages.get(Category::Movement).is_empty(),
            self.state.messages.get(Category::Water).is_empty(),
        ];
        View {
            settings: self.state.settings.clone(),
            paused: self.state.paused,
            popup_open: self.state.popup_open,
            remaining: self.state.remaining(),
            progress: self.state.progress(),
            next_category: self.state.next_category,
            note: self.state.note.clone(),
            available: self.state.available_categories().len(),
            empty,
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
        ui::gradient(&painter, full, BG_TOP, BG_BOTTOM);
        ui::horizontal_gradient(
            &painter,
            Rect::from_min_size(full.min, vec2(full.width(), 2.0)),
            with_alpha(ACCENT_DEEP, 150),
            with_alpha(ACCENT, 10),
        );

        let x = full.left() + PAD;
        let mut y = full.top() + 18.0;
        self.header(
            ui,
            &painter,
            &view,
            Rect::from_min_size(pos2(x, y), vec2(CONTENT_W, 36.0)),
        );
        y += 42.0 + 14.0;

        let hero_rect = Rect::from_min_size(pos2(x, y), vec2(CONTENT_W, 226.0));
        self.hero(ui, &painter, &view, hero_rect);
        y += 226.0 + 16.0;

        ui::text(
            &painter,
            pos2(x, y),
            Align2::LEFT_TOP,
            "REMIND ME ABOUT",
            10.0,
            Weight::SemiBold,
            FAINT,
        );
        y += 18.0;
        self.categories(ui, &painter, &view, x, y);
        y += 64.0 * 2.0 + 10.0 + 16.0;

        ui::text(
            &painter,
            pos2(x, y),
            Align2::LEFT_TOP,
            "RHYTHM",
            10.0,
            Weight::SemiBold,
            FAINT,
        );
        y += 18.0;
        self.rhythm(
            ui,
            &painter,
            &view,
            Rect::from_min_size(pos2(x, y), vec2(CONTENT_W, 132.0)),
        );

        self.footer(ui, &painter, &view, full);
    }

    fn header(&self, _ui: &egui::Ui, painter: &egui::Painter, view: &View, rect: Rect) {
        let logo = Rect::from_min_size(rect.min, vec2(36.0, 36.0));
        painter.rect_filled(logo, egui::Rounding::same(12.0), ACCENT);
        ui::icon(
            painter,
            ui::Icon::Feather,
            logo.center(),
            19.0,
            Color32::from_rgb(0x0a, 0x1a, 0x14),
            ACCENT,
        );

        let word_x = rect.left() + 48.0;
        ui::text(
            painter,
            pos2(word_x, rect.top() + 1.0),
            Align2::LEFT_TOP,
            "Stretching",
            25.0,
            Weight::Serif,
            TEXT,
        );
        ui::text(
            painter,
            pos2(word_x, rect.top() + 28.0),
            Align2::LEFT_TOP,
            "small pauses, often",
            10.0,
            Weight::Regular,
            FAINT,
        );

        let (label, color) = if view.paused {
            ("Paused", WARNING)
        } else if view.popup_open {
            ("Reminding", ACCENT)
        } else {
            ("Active", ACCENT)
        };
        ui::pill(
            painter,
            Rect::from_min_size(
                pos2(rect.right() - 100.0, rect.top() + 5.0),
                vec2(100.0, 26.0),
            ),
            label,
            color,
            true,
        );
    }

    fn hero(&mut self, ui: &mut egui::Ui, painter: &egui::Painter, view: &View, rect: Rect) {
        painter.rect(
            rect,
            egui::Rounding::same(24.0),
            Color32::from_rgb(0x13, 0x1d, 0x24),
            Stroke::new(
                1.0_f32,
                blend(Color32::from_rgb(0x13, 0x1d, 0x24), Color32::WHITE, 0.08),
            ),
        );

        let inner_left = rect.left() + 20.0;
        let inner_right = rect.right() - 20.0;
        let category = view.next_category;
        let accent = if view.available == 0 {
            FAINT
        } else {
            ui::rgb(category.color())
        };

        ui::text(
            painter,
            pos2(inner_left, rect.top() + 20.0),
            Align2::LEFT_TOP,
            if view.paused { "ON HOLD" } else { "NEXT PAUSE" },
            10.0,
            Weight::SemiBold,
            FAINT,
        );
        self.category_chip(painter, view, rect, accent, category);

        let countdown = if view.paused {
            "Paused".to_string()
        } else if view.popup_open {
            "On screen".to_string()
        } else {
            view.remaining
                .map(countdown_text)
                .unwrap_or_else(|| "--:--".to_string())
        };
        ui::text(
            painter,
            pos2(inner_left, rect.top() + 42.0),
            Align2::LEFT_TOP,
            countdown,
            58.0,
            Weight::Display,
            if view.paused { MUTED } else { TEXT },
        );

        let caption = if view.paused {
            "No nudges until you resume".to_string()
        } else if view.popup_open {
            "Waiting for you to dismiss it".to_string()
        } else if view.available == 0 {
            "Add messages to messages.json".to_string()
        } else {
            format!(
                "every {} min  ·  snooze {} min",
                view.settings.reminder_interval_minutes, view.settings.snooze_minutes
            )
        };

        let track = Rect::from_min_size(
            pos2(inner_left, rect.top() + 128.0),
            vec2(inner_right - inner_left, 6.0),
        );
        painter.rect_filled(
            track,
            egui::Rounding::same(3.0),
            blend(Color32::from_rgb(0x13, 0x1d, 0x24), Color32::WHITE, 0.07),
        );
        let progress = if view.paused {
            0.0
        } else if view.popup_open {
            1.0
        } else {
            view.progress.clamp(0.02, 1.0)
        };
        if progress > 0.0 {
            let fill_width = (track.width() * progress).max(6.0);
            let fill = Rect::from_min_size(track.min, vec2(fill_width, track.height()));
            ui::horizontal_gradient(painter, fill, ACCENT_DEEP, ACCENT);
        }
        ui::text(
            painter,
            pos2(inner_left, rect.top() + 144.0),
            Align2::LEFT_TOP,
            caption,
            11.5,
            Weight::Regular,
            FAINT,
        );

        let actions_enabled = !view.popup_open;
        let primary_w = 256.0;
        let gap = 8.0;
        let secondary_w = inner_right - inner_left - primary_w - gap;
        let primary_rect =
            Rect::from_min_size(pos2(inner_left, rect.top() + 170.0), vec2(primary_w, 42.0));
        let secondary_rect = Rect::from_min_size(
            pos2(primary_rect.right() + gap, primary_rect.top()),
            vec2(secondary_w, 42.0),
        );

        let primary_label = if view.paused { "Resume" } else { "Pause" };
        let primary_icon = if view.paused {
            ui::Icon::Play
        } else {
            ui::Icon::Pause
        };
        let primary = ui::button(
            ui,
            primary_rect,
            ui.id().with("toggle-pause"),
            primary_label,
            primary_icon,
            true,
            actions_enabled,
        );
        if actions_enabled && primary.clicked() {
            self.state.toggle_pause();
            ui.ctx().request_repaint();
        }

        let secondary = ui::button(
            ui,
            secondary_rect,
            ui.id().with("remind-now"),
            "Now",
            ui::Icon::Zap,
            false,
            actions_enabled,
        );
        if actions_enabled && secondary.clicked() {
            self.start_reminder_now(ui.ctx());
        }
    }

    fn category_chip(
        &self,
        painter: &egui::Painter,
        view: &View,
        hero: Rect,
        accent: Color32,
        category: Category,
    ) {
        let label = if view.available == 0 {
            "No reminders"
        } else {
            category.name()
        };
        let text_w = ui::text_width(painter, label, 10.0, Weight::Medium);
        let width = 16.0 + 11.0 + 5.0 + text_w;
        let rect = Rect::from_min_size(
            pos2(hero.right() - 20.0 - width, hero.top() + 14.0),
            vec2(width, 22.0),
        );
        painter.rect(
            rect,
            egui::Rounding::same(11.0),
            blend(Color32::from_rgb(0x13, 0x1d, 0x24), accent, 0.10),
            Stroke::new(
                1.0_f32,
                blend(Color32::from_rgb(0x13, 0x1d, 0x24), accent, 0.22),
            ),
        );
        ui::icon(
            painter,
            if view.available == 0 {
                ui::Icon::Clock
            } else {
                category_icon(category)
            },
            pos2(rect.left() + 10.0, rect.center().y),
            11.0,
            accent,
            accent,
        );
        ui::text(
            painter,
            pos2(rect.left() + 21.0, rect.center().y),
            Align2::LEFT_CENTER,
            label,
            10.0,
            Weight::Medium,
            accent,
        );
    }

    fn categories(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        view: &View,
        x: f32,
        top: f32,
    ) {
        let card_w = (CONTENT_W - 10.0) * 0.5;
        for (index, category) in Category::ALL.iter().enumerate() {
            let column = index % 2;
            let row = index / 2;
            let rect = Rect::from_min_size(
                pos2(x + column as f32 * (card_w + 10.0), top + row as f32 * 74.0),
                vec2(card_w, 64.0),
            );
            self.category_card(ui, painter, view, rect, *category, index);
        }
    }

    fn category_card(
        &mut self,
        ui: &mut egui::Ui,
        painter: &egui::Painter,
        view: &View,
        rect: Rect,
        category: Category,
        index: usize,
    ) {
        let enabled = view.settings.enabled(category);
        let empty = view.empty[index];
        let color = ui::rgb(category.color());
        let response = ui.interact(
            rect,
            ui.id().with(("category", category.key())),
            Sense::click(),
        );
        let hovered = response.hovered();
        let base = Color32::from_rgb(0x0a, 0x10, 0x13);
        let fill = if enabled {
            blend(base, color, if hovered { 0.10 } else { 0.06 })
        } else if hovered {
            blend(base, Color32::WHITE, 0.06)
        } else {
            blend(base, Color32::WHITE, 0.025)
        };
        let border = if enabled {
            blend(base, color, 0.22)
        } else {
            blend(base, Color32::WHITE, 0.06)
        };
        painter.rect(
            rect,
            egui::Rounding::same(16.0),
            fill,
            Stroke::new(1.0_f32, border),
        );

        let tile = Rect::from_min_size(
            pos2(rect.left() + 12.0, rect.center().y - 15.0),
            vec2(30.0, 30.0),
        );
        painter.rect(
            tile,
            egui::Rounding::same(10.0),
            if enabled {
                blend(base, color, 0.16)
            } else {
                blend(base, Color32::WHITE, 0.05)
            },
            Stroke::NONE,
        );
        ui::icon(
            painter,
            category_icon(category),
            tile.center(),
            15.0,
            if enabled { color } else { FAINT },
            color,
        );

        let text_x = tile.right() + 10.0;
        ui::text(
            painter,
            pos2(text_x, rect.center().y - 8.0),
            Align2::LEFT_CENTER,
            category.name(),
            12.5,
            Weight::Medium,
            if enabled { TEXT } else { MUTED },
        );
        ui::text(
            painter,
            pos2(text_x, rect.center().y + 8.0),
            Align2::LEFT_CENTER,
            if empty && enabled {
                "no messages yet"
            } else {
                category.subtitle()
            },
            9.5,
            Weight::Regular,
            if enabled {
                FAINT
            } else {
                with_alpha(FAINT, 180)
            },
        );

        let toggle_rect = Rect::from_min_size(
            pos2(rect.right() - 12.0 - 32.0, rect.center().y - 9.0),
            vec2(32.0, 18.0),
        );
        ui::toggle(painter, toggle_rect, enabled, color);

        ui::set_pointer_cursor(ui, &response);
        if response.clicked() {
            self.state.toggle_category(category);
            ui.ctx().request_repaint();
        }
    }

    fn rhythm(&mut self, ui: &mut egui::Ui, painter: &egui::Painter, view: &View, rect: Rect) {
        painter.rect(
            rect,
            egui::Rounding::same(16.0),
            blend(BG_BOTTOM, Color32::WHITE, 0.035),
            Stroke::new(1.0_f32, blend(BG_BOTTOM, Color32::WHITE, 0.07)),
        );

        let inner_left = rect.left() + 14.0;
        let inner_right = rect.right() - 14.0;
        ui::text(
            painter,
            pos2(inner_left, rect.top() + 25.0),
            Align2::LEFT_CENTER,
            "Remind me every",
            11.5,
            Weight::Regular,
            MUTED,
        );

        let plus = Rect::from_min_size(
            pos2(inner_right - 26.0, rect.top() + 12.0),
            vec2(26.0, 26.0),
        );
        let value = Rect::from_min_size(
            pos2(plus.left() - 6.0 - 58.0, rect.top() + 12.0),
            vec2(58.0, 26.0),
        );
        let minus = Rect::from_min_size(
            pos2(value.left() - 6.0 - 26.0, rect.top() + 12.0),
            vec2(26.0, 26.0),
        );
        if self.stepper(ui, painter, minus, "interval-minus", ui::Icon::Minus) {
            self.state.set_interval(
                view.settings
                    .reminder_interval_minutes
                    .saturating_sub(5)
                    .max(MIN_INTERVAL_MINUTES),
            );
            ui.ctx().request_repaint();
        }
        if self.stepper(ui, painter, plus, "interval-plus", ui::Icon::Plus) {
            self.state.set_interval(
                (view.settings.reminder_interval_minutes + 5).min(MAX_INTERVAL_MINUTES),
            );
            ui.ctx().request_repaint();
        }

        let number = view.settings.reminder_interval_minutes.to_string();
        let number_w = ui::text_width(painter, &number, 19.0, Weight::SemiBold);
        let min_w = ui::text_width(painter, "min", 9.5, Weight::Regular);
        let total = number_w + 3.0 + min_w;
        let start = value.center().x - total * 0.5;
        ui::text(
            painter,
            pos2(start, value.center().y),
            Align2::LEFT_CENTER,
            number,
            19.0,
            Weight::SemiBold,
            TEXT,
        );
        ui::text(
            painter,
            pos2(start + number_w + 3.0, value.center().y),
            Align2::LEFT_CENTER,
            "min",
            9.5,
            Weight::Regular,
            FAINT,
        );

        let presets = [15u32, 30, 45, 60, 90];
        let gap = 6.0;
        let chip_w = (inner_right - inner_left - gap * 4.0) / 5.0;
        for (i, minutes) in presets.into_iter().enumerate() {
            let chip_rect = Rect::from_min_size(
                pos2(inner_left + i as f32 * (chip_w + gap), rect.top() + 44.0),
                vec2(chip_w, 24.0),
            );
            let response = ui::chip(
                ui,
                chip_rect,
                ui.id().with(("preset", minutes)),
                &format!("{minutes}m"),
                view.settings.reminder_interval_minutes == minutes,
                ACCENT,
                true,
            );
            if response.clicked() {
                self.state.set_interval(minutes);
                ui.ctx().request_repaint();
            }
        }

        painter.rect_filled(
            Rect::from_min_size(
                pos2(inner_left, rect.top() + 77.0),
                vec2(inner_right - inner_left, 1.0),
            ),
            0.0,
            blend(BG_BOTTOM, Color32::WHITE, 0.08),
        );

        ui::text(
            painter,
            pos2(inner_left, rect.top() + 98.0),
            Align2::LEFT_CENTER,
            "Snooze for",
            11.5,
            Weight::Regular,
            MUTED,
        );
        let snooze_total = 34.0 * 4.0 + 5.0 * 3.0;
        let snooze_start = inner_right - snooze_total;
        for (i, minutes) in ALLOWED_SNOOZE_MINUTES.iter().enumerate() {
            let chip_rect = Rect::from_min_size(
                pos2(snooze_start + i as f32 * 39.0, rect.top() + 86.0),
                vec2(34.0, 24.0),
            );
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

    fn stepper(
        &self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        rect: Rect,
        id: &'static str,
        icon: ui::Icon,
    ) -> bool {
        let response = ui.interact(rect, ui.id().with(id), Sense::click());
        let hovered = response.hovered();
        painter.rect(
            rect,
            egui::Rounding::same(8.0),
            if hovered {
                blend(BG_BOTTOM, Color32::WHITE, 0.09)
            } else {
                blend(BG_BOTTOM, Color32::WHITE, 0.045)
            },
            Stroke::new(1.0_f32, blend(BG_BOTTOM, Color32::WHITE, 0.07)),
        );
        ui::icon(
            painter,
            icon,
            rect.center(),
            12.0,
            MUTED,
            blend(BG_BOTTOM, Color32::WHITE, 0.045),
        );
        ui::set_pointer_cursor(ui, &response);
        response.clicked()
    }

    fn footer(&mut self, ui: &mut egui::Ui, painter: &egui::Painter, view: &View, full: Rect) {
        let y = full.bottom() - 30.0;
        let x = full.left() + PAD;
        painter.circle_filled(pos2(x + 2.0, y + 7.0), 2.5, ACCENT_DEEP);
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
            .unwrap_or_else(|| "Local only  ·  no network".to_string());
        ui::text(
            painter,
            pos2(x + 11.0, y + 7.0),
            Align2::LEFT_CENTER,
            label,
            9.5,
            Weight::Regular,
            note_color,
        );

        let reload_label = "Reload messages";
        let reload_w = ui::text_width(painter, reload_label, 9.5, Weight::Regular);
        let reload_rect = Rect::from_min_size(
            pos2(full.right() - PAD - reload_w - 22.0, y),
            vec2(reload_w + 22.0, 16.0),
        );
        let response = ui.interact(reload_rect, ui.id().with("reload-messages"), Sense::click());
        let color = if response.hovered() { MUTED } else { FAINT };
        ui::icon(
            painter,
            ui::Icon::Refresh,
            pos2(reload_rect.left() + 5.5, reload_rect.center().y),
            11.0,
            color,
            Color32::TRANSPARENT,
        );
        ui::text(
            painter,
            pos2(reload_rect.left() + 16.0, reload_rect.center().y),
            Align2::LEFT_CENTER,
            reload_label,
            9.5,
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
                .frame(Frame::none().fill(SURFACE))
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
        self.handle_keys(ctx);
        self.tick(ctx);

        CentralPanel::default()
            .frame(Frame::none().fill(BG_BOTTOM))
            .show(ctx, |ui| self.dashboard(ui));

        self.show_reminder(ctx);
        self.schedule_repaint(ctx);
    }
}

fn draw_reminder(ui: &mut egui::Ui, active: &ActiveReminder) -> Option<PopupAction> {
    let painter = ui.painter().clone();
    let rect = ui.max_rect();
    painter.rect_filled(rect, 0.0, SURFACE);

    let category = active.category;
    let accent = category
        .map(|category| ui::rgb(category.color()))
        .unwrap_or(ACCENT);
    let name = category
        .map(|category| category.name())
        .unwrap_or("Reminder");
    let icon = category.map(category_icon).unwrap_or(ui::Icon::Clock);

    painter.rect_filled(
        Rect::from_min_size(rect.min, vec2(rect.width(), 3.0)),
        0.0,
        accent,
    );

    let top = rect.top() + 21.0;
    let tile = Rect::from_min_size(pos2(rect.left() + 22.0, top), vec2(40.0, 40.0));
    painter.rect(
        tile,
        egui::Rounding::same(13.0),
        blend(SURFACE, accent, 0.14),
        Stroke::new(1.0_f32, blend(SURFACE, accent, 0.24)),
    );
    ui::icon(
        &painter,
        icon,
        tile.center(),
        19.0,
        accent,
        blend(SURFACE, accent, 0.14),
    );

    ui::text(
        &painter,
        pos2(tile.right() + 12.0, top + 5.0),
        Align2::LEFT_TOP,
        name.to_uppercase(),
        10.0,
        Weight::SemiBold,
        accent,
    );
    ui::text(
        &painter,
        pos2(tile.right() + 12.0, top + 21.0),
        Align2::LEFT_TOP,
        "a small pause for you",
        10.5,
        Weight::Regular,
        FAINT,
    );

    let message_pos = pos2(rect.left() + 22.0, rect.top() + 77.0);
    let message_area = Rect::from_min_size(
        message_pos,
        vec2(
            rect.width() - 44.0,
            (rect.bottom() - 18.0 - 38.0 - 10.0 - message_pos.y).max(0.0),
        ),
    );
    let clipped = painter.with_clip_rect(message_area);
    let galley = clipped.layout(
        active.message.clone(),
        ui::font_id(21.0, Weight::Regular),
        TEXT,
        message_area.width(),
    );
    clipped.galley(message_pos, galley, TEXT);

    let snooze_width = 118.0;
    let done_width = 78.0;
    let done_rect = Rect::from_min_size(
        pos2(
            rect.right() - 22.0 - done_width,
            rect.bottom() - 18.0 - 38.0,
        ),
        vec2(done_width, 38.0),
    );
    let snooze_rect = Rect::from_min_size(
        pos2(done_rect.left() - 8.0 - snooze_width, done_rect.top()),
        vec2(snooze_width, 38.0),
    );

    ui::text(
        &painter,
        pos2(rect.left() + 22.0, done_rect.center().y),
        Align2::LEFT_CENTER,
        "esc to dismiss  ·  s to snooze",
        9.5,
        Weight::Regular,
        FAINT,
    );

    let mut action = None;
    let snooze = ui::button(
        ui,
        snooze_rect,
        ui.id().with("reminder-snooze"),
        &format!("Snooze {} min", active.snooze_minutes),
        ui::Icon::Moon,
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

fn category_icon(category: Category) -> ui::Icon {
    match category {
        Category::Posture => ui::Icon::Posture,
        Category::Stretch => ui::Icon::Stretch,
        Category::Movement => ui::Icon::Movement,
        Category::Water => ui::Icon::Water,
    }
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
