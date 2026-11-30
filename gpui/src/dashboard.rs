use std::time::{Duration, SystemTime};

use gpui::{
    ClickEvent, Context, Entity, FocusHandle, FontWeight, KeyDownEvent, MouseButton, Render,
    SharedString, Subscription, Window, WindowKind, WindowOptions, div, point, prelude::*, px,
    relative, size, svg,
};

use crate::model::{
    ALLOWED_SNOOZE_MINUTES, AppState, Category, MAX_INTERVAL_MINUTES, MIN_INTERVAL_MINUTES,
    Settings,
};
use crate::reminder::ReminderView;
use crate::theme::{ACCENT, BG, BORDER, FAINT, MUTED, TEXT, WARNING, solid, tint};

const WINDOW_WIDTH: f32 = 400.;
const WINDOW_HEIGHT: f32 = 440.;

pub struct Dashboard {
    state: Entity<AppState>,
    focus: FocusHandle,
    window_active: bool,
    ticker_running: bool,
    ticker_gen: u64,
    _subscriptions: Vec<Subscription>,
}

#[derive(Clone)]
struct Snapshot {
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

impl Dashboard {
    pub fn new(state: Entity<AppState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus);

        let mut this = Self {
            state: state.clone(),
            focus: focus.clone(),
            window_active: window.is_window_active(),
            ticker_running: false,
            ticker_gen: 0,
            _subscriptions: Vec::new(),
        };

        let state_subscription = cx.observe(&state, |this, state, cx| {
            let needs_tick = {
                let state = state.read(cx);
                !state.paused && !state.popup_open && state.next_due.is_some()
            };
            if needs_tick {
                this.ensure_ticker(cx);
            }
            cx.notify();
        });
        this._subscriptions.push(state_subscription);

        let activation_subscription = cx.observe_window_activation(window, |this, window, cx| {
            this.window_active = window.is_window_active();
            cx.notify();
        });
        this._subscriptions.push(activation_subscription);

        this.ensure_ticker(cx);
        this
    }

    fn window_bounds(cx: &mut gpui::App) -> gpui::Bounds<gpui::Pixels> {
        gpui::Bounds::centered(None, size(px(WINDOW_WIDTH), px(WINDOW_HEIGHT)), cx)
    }

    pub fn open_window(cx: &mut gpui::App) {
        let state = cx.new(|_| AppState::new());
        let bounds = Self::window_bounds(cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some(SharedString::from("Stretching")),
                    ..Default::default()
                }),
                kind: WindowKind::Normal,
                is_resizable: false,
                is_minimizable: true,
                focus: true,
                show: true,
                app_id: Some("stretching".to_string()),
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(|cx| Dashboard::new(state, window, cx));
                window.on_window_should_close(cx, |_, cx| {
                    cx.quit();
                    true
                });
                view
            },
        )
        .expect("failed to open the dashboard window");
        cx.activate(true);
    }

    fn snapshot(&self, cx: &Context<Self>) -> Snapshot {
        let state = self.state.read(cx);
        Snapshot {
            settings: state.settings.clone(),
            paused: state.paused,
            popup_open: state.popup_open,
            remaining: state.remaining(),
            progress: state.progress(),
            next_category: state.next_category,
            note: state.note.clone(),
            available: state.available_categories().len(),
            next_snoozed: state.is_snoozed(state.next_category),
        }
    }

    fn ensure_ticker(&mut self, cx: &mut Context<Self>) {
        if self.ticker_running {
            return;
        }
        {
            let state = self.state.read(cx);
            if state.paused || state.popup_open || state.next_due.is_none() {
                return;
            }
        }

        self.ticker_running = true;
        self.ticker_gen = self.ticker_gen.wrapping_add(1);
        let generation = self.ticker_gen;

        cx.spawn(async move |this, cx| {
            loop {
                let wait = match this.update(cx, |this, cx| {
                    if this.ticker_gen != generation {
                        return None;
                    }
                    this.next_wait(cx)
                }) {
                    Ok(Some(wait)) => wait,
                    _ => break,
                };

                cx.background_executor().timer(wait).await;

                let keep_going = this.update(cx, |this, cx| {
                    if this.ticker_gen != generation {
                        return false;
                    }
                    this.on_tick(cx);
                    this.ticker_running && this.next_wait(cx).is_some()
                });
                if !matches!(keep_going, Ok(true)) {
                    break;
                }
            }

            let _ = this.update(cx, |this, _| {
                if this.ticker_gen == generation {
                    this.ticker_running = false;
                }
            });
        })
        .detach();
    }

    fn next_wait(&self, cx: &Context<Self>) -> Option<Duration> {
        let state = self.state.read(cx);
        if state.paused || state.popup_open {
            return None;
        }
        let due = state.next_due?;
        let remaining = due
            .duration_since(SystemTime::now())
            .unwrap_or(Duration::ZERO);
        let cap = if self.window_active {
            Duration::from_secs(1)
        } else {
            Duration::from_secs(5)
        };
        Some(remaining.min(cap).max(Duration::from_millis(80)))
    }

    fn on_tick(&mut self, cx: &mut Context<Self>) {
        let due = {
            let state = self.state.read(cx);
            !state.paused
                && !state.popup_open
                && state
                    .next_due
                    .map(|due| due <= SystemTime::now())
                    .unwrap_or(false)
        };

        if due {
            self.open_reminder(cx);
        } else {
            cx.notify();
        }
    }

    fn open_reminder(&mut self, cx: &mut Context<Self>) {
        let active = self.state.update(cx, |state, cx| {
            let active = state.start_reminder();
            cx.notify();
            active
        });

        let display_bounds = cx
            .primary_display()
            .map(|display| display.bounds())
            .unwrap_or_else(|| gpui::Bounds::new(point(px(0.), px(0.)), size(px(1440.), px(900.))));
        let popup_width = 360.0;
        let popup_height = 190.0;
        let margin = 24.0;
        let x = f32::from(display_bounds.origin.x) + f32::from(display_bounds.size.width)
            - popup_width
            - margin;
        let y = f32::from(display_bounds.origin.y) + f32::from(display_bounds.size.height)
            - popup_height
            - margin;
        let bounds = gpui::Bounds::new(
            point(px(x.max(0.0)), px(y.max(0.0))),
            size(px(popup_width), px(popup_height)),
        );

        let state = self.state.clone();
        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
                titlebar: None,
                focus: true,
                show: true,
                kind: WindowKind::PopUp,
                is_movable: false,
                is_resizable: false,
                is_minimizable: false,
                app_id: Some("stretching-reminder".to_string()),
                ..Default::default()
            },
            move |window, cx| {
                let view = cx.new(|cx| ReminderView::new(state.clone(), active.clone(), cx));
                let weak_view = view.downgrade();
                window.on_window_should_close(cx, move |_, cx| {
                    let _ = weak_view.update(cx, |view, cx| view.settle(false, cx));
                    true
                });
                let focus = view.read(cx).focus.clone();
                window.activate_window();
                window.focus(&focus);
                window.defer(cx, move |window, _| window.focus(&focus));
                view
            },
        );

        if result.is_err() {
            self.state.update(cx, |state, cx| {
                state.cancel_reminder();
                cx.notify();
            });
            self.state.update(cx, |state, cx| {
                state.note = Some("Could not open the reminder window.".to_string());
                cx.notify();
            });
        }
    }

    fn toggle_pause(&mut self, cx: &mut Context<Self>) {
        self.state.update(cx, |state, cx| {
            if state.popup_open {
                return;
            }
            state.toggle_pause();
            cx.notify();
        });
        cx.notify();
    }

    fn remind_now(&mut self, cx: &mut Context<Self>) {
        if self.state.read(cx).popup_open {
            return;
        }
        self.open_reminder(cx);
        cx.notify();
    }

    fn bump_interval(&mut self, category: Category, delta: i32, cx: &mut Context<Self>) {
        self.state.update(cx, |state, cx| {
            let current = state.settings.interval(category) as i32;
            let next =
                (current + delta).clamp(MIN_INTERVAL_MINUTES as i32, MAX_INTERVAL_MINUTES as i32);
            state.set_interval(category, next as u32);
            cx.notify();
        });
        cx.notify();
    }

    fn set_snooze(&mut self, minutes: u32, cx: &mut Context<Self>) {
        self.state.update(cx, |state, cx| {
            state.set_snooze(minutes);
            cx.notify();
        });
        cx.notify();
    }

    fn toggle_category(&mut self, category: Category, cx: &mut Context<Self>) {
        self.state.update(cx, |state, cx| {
            state.toggle_category(category);
            cx.notify();
        });
        cx.notify();
    }

    fn reload_messages(&mut self, cx: &mut Context<Self>) {
        self.state.update(cx, |state, cx| {
            state.reload_messages();
            cx.notify();
        });
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.control
            || event.keystroke.modifiers.platform
            || event.keystroke.modifiers.alt
        {
            return;
        }
        match event.keystroke.key.as_str() {
            "space" => self.toggle_pause(cx),
            "r" => self.remind_now(cx),
            _ => {}
        }
    }

    fn render_header(&self, view: &Snapshot) -> impl IntoElement {
        let (status_text, status_color) = if view.paused {
            ("paused", WARNING)
        } else if view.popup_open {
            ("reminding", ACCENT)
        } else {
            ("active", ACCENT)
        };

        div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(16.))
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(solid(TEXT))
                    .child("stretching"),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .child(div().size(px(5.)).rounded_full().bg(solid(status_color)))
                    .child(
                        div()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(solid(status_color))
                            .child(status_text),
                    ),
            )
    }

    fn render_countdown(&self, view: &Snapshot) -> impl IntoElement {
        let countdown = if view.paused {
            "paused".to_string()
        } else if view.popup_open {
            "on screen".to_string()
        } else {
            view.remaining
                .map(countdown_text)
                .unwrap_or_else(|| "--:--".to_string())
        };

        div().h(px(52.)).flex().items_center().child(
            div()
                .text_size(px(44.))
                .line_height(px(52.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(solid(if view.paused { MUTED } else { TEXT }))
                .child(countdown),
        )
    }

    fn render_progress(&self, view: &Snapshot) -> impl IntoElement {
        let progress = if view.paused {
            0.0
        } else if view.popup_open {
            1.0
        } else {
            view.progress.clamp(0.0, 1.0)
        };
        div().h(px(2.)).w_full().bg(solid(BORDER)).child(
            div()
                .h_full()
                .w(relative(progress.max(0.001)))
                .bg(solid(ACCENT)),
        )
    }

    fn render_caption(&self, view: &Snapshot) -> impl IntoElement {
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

        div()
            .h(px(20.))
            .flex()
            .items_center()
            .text_size(px(9.5))
            .text_color(solid(MUTED))
            .child(caption)
    }

    fn render_actions(&self, view: &Snapshot, cx: &mut Context<Self>) -> impl IntoElement {
        let enabled = !view.popup_open;
        let pause_label = if view.paused { "Resume" } else { "Pause" };
        let pause_icon = if view.paused {
            "icons/play.svg"
        } else {
            "icons/pause.svg"
        };

        div()
            .flex()
            .gap(px(8.))
            .h(px(32.))
            .mt(px(8.))
            .child(minimal_button(
                "toggle-pause",
                pause_label,
                pause_icon,
                true,
                enabled,
                cx.listener(|this, _: &ClickEvent, _window, cx| this.toggle_pause(cx)),
            ))
            .child(minimal_button(
                "remind-now",
                "Now",
                "icons/zap.svg",
                false,
                enabled,
                cx.listener(|this, _: &ClickEvent, _window, cx| this.remind_now(cx)),
            ))
    }

    fn render_categories(&self, view: &Snapshot, cx: &mut Context<Self>) -> impl IntoElement {
        let mut list = div().flex().flex_col().mt(px(12.));
        for category in Category::ALL {
            list = list.child(self.render_category_row(category, view, cx));
        }
        list
    }

    fn render_category_row(
        &self,
        category: Category,
        view: &Snapshot,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let enabled = view.settings.enabled(category);
        let interval = view.settings.interval(category);
        let color = category.color();
        let name_id = SharedString::from(format!("cat-name-{}", category.key()));
        let toggle_id = SharedString::from(format!("cat-toggle-{}", category.key()));
        let down_id = SharedString::from(format!("cat-down-{}", category.key()));
        let up_id = SharedString::from(format!("cat-up-{}", category.key()));

        div()
            .flex()
            .items_center()
            .h(px(38.))
            .w_full()
            .border_b_1()
            .border_color(solid(BORDER))
            .child(
                div()
                    .id(name_id)
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .pl(px(4.))
                    .h_full()
                    .flex_1()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                        this.toggle_category(category, cx)
                    }))
                    .child(div().size(px(6.)).rounded_full().bg(solid(if enabled {
                        color
                    } else {
                        FAINT
                    })))
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(solid(if enabled { TEXT } else { MUTED }))
                            .child(category.name()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .h_full()
                    .child(mini_step(
                        down_id,
                        "-",
                        cx.listener(move |this, _: &ClickEvent, _window, cx| {
                            this.bump_interval(category, -5, cx)
                        }),
                    ))
                    .child(
                        div()
                            .w(px(30.))
                            .flex()
                            .justify_center()
                            .text_size(px(9.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(solid(if enabled { MUTED } else { FAINT }))
                            .child(format!("{interval}m")),
                    )
                    .child(mini_step(
                        up_id,
                        "+",
                        cx.listener(move |this, _: &ClickEvent, _window, cx| {
                            this.bump_interval(category, 5, cx)
                        }),
                    ))
                    .child(div().w(px(8.)))
                    .child(
                        div()
                            .id(toggle_id)
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                                this.toggle_category(category, cx)
                            }))
                            .child(minimal_toggle(enabled)),
                    ),
            )
    }

    fn render_snooze(&self, view: &Snapshot, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(34.))
            .mt(px(12.))
            .child(
                div()
                    .text_size(px(9.5))
                    .text_color(solid(MUTED))
                    .child("snooze"),
            )
            .child(
                div().flex().gap(px(4.)).children(
                    ALLOWED_SNOOZE_MINUTES
                        .iter()
                        .map(|minutes| {
                            snooze_chip(
                                SharedString::from(format!("snooze-{minutes}")),
                                format!("{minutes}m"),
                                view.settings.snooze_minutes == *minutes,
                                cx.listener(move |this, _: &ClickEvent, _window, cx| {
                                    this.set_snooze(*minutes, cx)
                                }),
                            )
                        })
                        .collect::<Vec<_>>(),
                ),
            )
    }

    fn render_footer(&self, view: &Snapshot, cx: &mut Context<Self>) -> impl IntoElement {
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

        div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(16.))
            .child(
                div()
                    .text_size(px(9.))
                    .text_color(solid(note_color))
                    .child(label),
            )
            .child(
                div()
                    .id("reload-messages")
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .text_size(px(9.))
                    .text_color(solid(FAINT))
                    .cursor_pointer()
                    .hover(|style| style.text_color(solid(TEXT)))
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _window, cx| this.reload_messages(cx)),
                    )
                    .child(
                        svg()
                            .path("icons/refresh-cw.svg")
                            .size(px(10.))
                            .text_color(solid(FAINT)),
                    )
                    .child("reload"),
            )
    }
}

impl Render for Dashboard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.snapshot(cx);

        div()
            .flex()
            .flex_col()
            .size_full()
            .px(px(20.))
            .pt(px(20.))
            .pb(px(16.))
            .bg(solid(BG))
            .text_color(solid(TEXT))
            .font_family("Inter")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &gpui::MouseDownEvent, window, _cx| {
                    window.focus(&this.focus);
                }),
            )
            .child(self.render_header(&view))
            .child(div().h(px(12.)))
            .child(self.render_countdown(&view))
            .child(self.render_progress(&view))
            .child(self.render_caption(&view))
            .child(self.render_actions(&view, cx))
            .child(div().h(px(1.)).w_full().mt(px(16.)).bg(solid(BORDER)))
            .child(self.render_categories(&view, cx))
            .child(self.render_snooze(&view, cx))
            .child(div().flex_1())
            .child(self.render_footer(&view, cx))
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

fn minimal_button(
    id: &'static str,
    label: &'static str,
    icon_path: &'static str,
    primary: bool,
    enabled: bool,
    handler: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let text_color = if !enabled {
        FAINT
    } else if primary {
        0x000000
    } else {
        MUTED
    };
    let icon_color = text_color;
    let fill = if !enabled {
        0x171717
    } else if primary {
        TEXT
    } else {
        BG
    };
    let border = if !enabled { 0x171717 } else { BORDER };
    let hover_fill = if primary { 0xffffff } else { 0x111111 };

    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .w(px(if primary { 96. } else { 70. }))
        .h(px(32.))
        .rounded(px(4.))
        .bg(solid(fill))
        .border_1()
        .border_color(solid(border))
        .text_size(px(10.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(solid(text_color))
        .when(enabled, |this| {
            this.cursor_pointer()
                .hover(|style| style.bg(solid(hover_fill)))
                .on_click(handler)
        })
        .child(
            svg()
                .path(icon_path)
                .size(px(11.))
                .text_color(solid(icon_color)),
        )
        .child(label)
}

fn mini_step(
    id: SharedString,
    label: &'static str,
    handler: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(18.))
        .rounded(px(3.))
        .cursor_pointer()
        .hover(|style| style.bg(tint(0xffffff, 0.07)))
        .on_click(handler)
        .child(
            div()
                .text_size(px(11.))
                .line_height(px(11.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(solid(MUTED))
                .child(label),
        )
}

fn minimal_toggle(enabled: bool) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .w(px(30.))
        .h(px(16.))
        .p(px(2.))
        .rounded_full()
        .bg(solid(if enabled { ACCENT } else { BG }))
        .border_1()
        .border_color(solid(if enabled { ACCENT } else { BORDER }))
        .when(enabled, |this| this.justify_end())
        .child(
            div()
                .size(px(10.))
                .rounded_full()
                .bg(solid(if enabled { 0x000000 } else { MUTED })),
        )
}

fn snooze_chip(
    id: SharedString,
    label: String,
    selected: bool,
    handler: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(28.))
        .h(px(22.))
        .rounded(px(4.))
        .bg(solid(BG))
        .border_1()
        .border_color(solid(if selected { ACCENT } else { BORDER }))
        .text_size(px(9.))
        .font_weight(if selected {
            FontWeight::MEDIUM
        } else {
            FontWeight::NORMAL
        })
        .text_color(solid(if selected { ACCENT } else { MUTED }))
        .cursor_pointer()
        .hover(|style| style.border_color(solid(0x333333)).text_color(solid(TEXT)))
        .on_click(handler)
        .child(label)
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
