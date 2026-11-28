use std::time::{Duration, SystemTime};

use gpui::{
    ClickEvent, Context, Entity, FocusHandle, FontWeight, KeyDownEvent, MouseButton, Render,
    SharedString, Subscription, Window, WindowKind, WindowOptions, div, linear_color_stop,
    linear_gradient, point, prelude::*, px, relative, size, svg,
};

use crate::model::{
    ALLOWED_SNOOZE_MINUTES, AppState, Category, MAX_INTERVAL_MINUTES, MIN_INTERVAL_MINUTES,
    Settings,
};
use crate::reminder::ReminderView;
use crate::theme::{
    ACCENT, ACCENT_DEEP, BG_BOTTOM, BG_TOP, FAINT, MUTED, ON_ACCENT, SURFACE, TEXT, WARNING,
    hairline, solid, tint,
};

const WINDOW_WIDTH: f32 = 440.;
const WINDOW_HEIGHT: f32 = 720.;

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
        let popup_width = 420.0;
        let popup_height = 232.0;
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

    fn bump_interval(&mut self, delta: i32, cx: &mut Context<Self>) {
        self.state.update(cx, |state, cx| {
            let current = state.settings.reminder_interval_minutes as i32;
            let next =
                (current + delta).clamp(MIN_INTERVAL_MINUTES as i32, MAX_INTERVAL_MINUTES as i32);
            state.set_interval(next as u32);
            cx.notify();
        });
        cx.notify();
    }

    fn set_interval(&mut self, minutes: u32, cx: &mut Context<Self>) {
        self.state.update(cx, |state, cx| {
            state.set_interval(minutes);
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
            ("Paused", WARNING)
        } else if view.popup_open {
            ("Reminding", ACCENT)
        } else {
            ("Active", ACCENT)
        };

        div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(42.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(36.))
                            .rounded(px(12.))
                            .bg(linear_gradient(
                                145.,
                                linear_color_stop(solid(0xb2f2d4), 0.),
                                linear_color_stop(solid(ACCENT_DEEP), 1.),
                            ))
                            .child(
                                svg()
                                    .path("icons/feather.svg")
                                    .size(px(19.))
                                    .text_color(solid(0x0a1a14)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .child(
                                div()
                                    .font_family("Instrument Serif")
                                    .text_size(px(25.))
                                    .line_height(px(25.))
                                    .text_color(solid(TEXT))
                                    .child("Stretching"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(solid(FAINT))
                                    .child("small pauses, often"),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .px(px(10.))
                    .h(px(26.))
                    .rounded_full()
                    .bg(tint(status_color, 0.09))
                    .border_1()
                    .border_color(tint(status_color, 0.16))
                    .child(div().size(px(6.)).rounded_full().bg(solid(status_color)))
                    .child(
                        div()
                            .text_size(px(10.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(solid(status_color))
                            .child(status_text),
                    ),
            )
    }

    fn render_hero(&self, view: &Snapshot, cx: &mut Context<Self>) -> impl IntoElement {
        let category = view.next_category;
        let countdown = if view.paused {
            "Paused".to_string()
        } else if view.popup_open {
            "On screen".to_string()
        } else {
            view.remaining
                .map(countdown_text)
                .unwrap_or_else(|| "--:--".to_string())
        };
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

        let progress = if view.paused {
            0.0
        } else if view.popup_open {
            1.0
        } else {
            view.progress.clamp(0.02, 1.0)
        };

        let pause_label = if view.paused { "Resume" } else { "Pause" };
        let pause_icon = if view.paused {
            "icons/play.svg"
        } else {
            "icons/pause.svg"
        };
        let actions_enabled = !view.popup_open;

        div()
            .flex()
            .flex_col()
            .p(px(20.))
            .rounded(px(24.))
            .bg(linear_gradient(
                160.,
                linear_color_stop(solid(0x15232a), 0.),
                linear_color_stop(solid(SURFACE), 1.),
            ))
            .border_1()
            .border_color(hairline(0.07))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(10.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(solid(FAINT))
                            .child(if view.paused { "ON HOLD" } else { "NEXT PAUSE" }),
                    )
                    .child(category_chip(category, view.available > 0)),
            )
            .child(
                div()
                    .mt(px(6.))
                    .text_size(px(58.))
                    .line_height(px(64.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(solid(if view.paused { MUTED } else { TEXT }))
                    .child(countdown),
            )
            .child(
                div()
                    .mt(px(8.))
                    .h(px(6.))
                    .w_full()
                    .rounded_full()
                    .bg(hairline(0.07))
                    .overflow_hidden()
                    .child(div().h_full().w(relative(progress)).rounded_full().bg(
                        linear_gradient(
                            90.,
                            linear_color_stop(solid(ACCENT_DEEP), 0.),
                            linear_color_stop(solid(ACCENT), 1.),
                        ),
                    )),
            )
            .child(
                div()
                    .mt(px(10.))
                    .text_size(px(11.5))
                    .text_color(solid(FAINT))
                    .child(caption),
            )
            .child(
                div()
                    .mt(px(16.))
                    .flex()
                    .gap(px(8.))
                    .child(
                        div()
                            .id("pause-button")
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(7.))
                            .h(px(42.))
                            .flex_1()
                            .rounded(px(13.))
                            .bg(if actions_enabled {
                                solid(ACCENT)
                            } else {
                                tint(ACCENT, 0.3)
                            })
                            .text_color(solid(ON_ACCENT))
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .when(actions_enabled, |this| {
                                this.hover(|style| style.bg(solid(0xa8f2d0)))
                                    .active(|style| {
                                        style.bg(solid(ACCENT_DEEP)).text_color(solid(0xdff9ec))
                                    })
                            })
                            .when(actions_enabled, |this| {
                                this.on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                                    this.toggle_pause(cx)
                                }))
                            })
                            .child(
                                svg()
                                    .path(pause_icon)
                                    .size(px(14.))
                                    .text_color(solid(ON_ACCENT)),
                            )
                            .child(pause_label),
                    )
                    .child(
                        div()
                            .id("remind-button")
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(7.))
                            .h(px(42.))
                            .px(px(16.))
                            .rounded(px(13.))
                            .bg(tint(0xffffff, 0.045))
                            .border_1()
                            .border_color(hairline(0.08))
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(solid(if actions_enabled { TEXT } else { FAINT }))
                            .cursor_pointer()
                            .when(actions_enabled, |this| {
                                this.hover(|style| style.bg(tint(0xffffff, 0.08))).on_click(
                                    cx.listener(|this, _: &ClickEvent, _window, cx| {
                                        this.remind_now(cx)
                                    }),
                                )
                            })
                            .child(
                                svg()
                                    .path("icons/zap.svg")
                                    .size(px(14.))
                                    .text_color(solid(if actions_enabled { MUTED } else { FAINT })),
                            )
                            .child("Now"),
                    ),
            )
    }

    fn render_section_label(label: &'static str) -> impl IntoElement {
        div()
            .text_size(px(10.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(solid(FAINT))
            .child(label)
    }

    fn render_categories(&self, view: &Snapshot, cx: &mut Context<Self>) -> impl IntoElement {
        let mut rows = Vec::new();
        for pair in Category::ALL.chunks(2) {
            let mut row = div().flex().gap(px(10.));
            for category in pair {
                row = row.child(self.render_category_card(*category, view, cx));
            }
            rows.push(row);
        }

        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(Self::render_section_label("REMIND ME ABOUT"))
            .child(div().flex().flex_col().gap(px(10.)).children(rows))
    }

    fn render_category_card(
        &self,
        category: Category,
        view: &Snapshot,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let enabled = view.settings.enabled(category);
        let color = category.color();
        let empty = self.state.read(cx).messages.get(category).is_empty();

        div()
            .id(SharedString::from(format!("category-{}", category.key())))
            .flex()
            .items_center()
            .gap(px(10.))
            .h(px(64.))
            .flex_1()
            .px(px(12.))
            .rounded(px(16.))
            .bg(if enabled {
                tint(color, 0.05)
            } else {
                tint(0xffffff, 0.02)
            })
            .border_1()
            .border_color(if enabled {
                tint(color, 0.12)
            } else {
                hairline(0.04)
            })
            .cursor_pointer()
            .hover(|style| style.bg(tint(color, 0.08)))
            .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                this.toggle_category(category, cx)
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(30.))
                    .rounded(px(10.))
                    .bg(if enabled {
                        tint(color, 0.12)
                    } else {
                        tint(0xffffff, 0.04)
                    })
                    .child(
                        svg()
                            .path(category.icon())
                            .size(px(15.))
                            .text_color(solid(if enabled { color } else { FAINT })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(px(1.))
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(solid(if enabled { TEXT } else { MUTED }))
                            .child(category.name()),
                    )
                    .child(
                        div()
                            .text_size(px(9.5))
                            .text_color(if enabled {
                                solid(FAINT)
                            } else {
                                tint(FAINT, 0.7)
                            })
                            .child(if empty && enabled {
                                "no messages yet"
                            } else {
                                category.subtitle()
                            }),
                    ),
            )
            .child(toggle_switch(enabled, color))
    }

    fn render_rhythm(&self, view: &Snapshot, cx: &mut Context<Self>) -> impl IntoElement {
        let interval = view.settings.reminder_interval_minutes;

        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(Self::render_section_label("RHYTHM"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .px(px(14.))
                    .py(px(12.))
                    .rounded(px(16.))
                    .bg(tint(0xffffff, 0.025))
                    .border_1()
                    .border_color(hairline(0.05))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(solid(MUTED))
                                    .child("Remind me every"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .child(step_button(
                                        "interval-down",
                                        "minus",
                                        cx.listener(|this, _: &ClickEvent, _window, cx| {
                                            this.bump_interval(-5, cx)
                                        }),
                                    ))
                                    .child(
                                        div()
                                            .flex()
                                            .items_baseline()
                                            .gap(px(3.))
                                            .w(px(58.))
                                            .justify_center()
                                            .child(
                                                div()
                                                    .text_size(px(19.))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(solid(TEXT))
                                                    .child(interval.to_string()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(9.5))
                                                    .text_color(solid(FAINT))
                                                    .child("min"),
                                            ),
                                    )
                                    .child(step_button(
                                        "interval-up",
                                        "plus",
                                        cx.listener(|this, _: &ClickEvent, _window, cx| {
                                            this.bump_interval(5, cx)
                                        }),
                                    )),
                            ),
                    )
                    .child(div().mt(px(8.)).flex().gap(px(6.)).children(
                        [15u32, 30, 45, 60, 90].into_iter().map(|minutes| {
                            let selected = interval == minutes;
                            div()
                                .id(SharedString::from(format!("preset-{minutes}")))
                                .flex()
                                .flex_1()
                                .items_center()
                                .justify_center()
                                .h(px(24.))
                                .rounded(px(8.))
                                .bg(if selected {
                                    tint(ACCENT, 0.12)
                                } else {
                                    tint(0xffffff, 0.025)
                                })
                                .border_1()
                                .border_color(if selected {
                                    tint(ACCENT, 0.22)
                                } else {
                                    hairline(0.04)
                                })
                                .text_size(px(9.5))
                                .font_weight(if selected {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(solid(if selected { ACCENT } else { FAINT }))
                                .cursor_pointer()
                                .hover(|style| style.bg(tint(0xffffff, 0.06)))
                                .on_click(cx.listener(move |this, _: &ClickEvent, _window, cx| {
                                    this.set_interval(minutes, cx)
                                }))
                                .child(format!("{minutes}m"))
                        }),
                    ))
                    .child(div().my(px(10.)).h(px(1.)).w_full().bg(hairline(0.05)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(solid(MUTED))
                                    .child("Snooze for"),
                            )
                            .child(div().flex().gap(px(5.)).children(
                                ALLOWED_SNOOZE_MINUTES.iter().map(|minutes| {
                                    let selected = view.settings.snooze_minutes == *minutes;
                                    div()
                                        .id(SharedString::from(format!("snooze-{minutes}")))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .w(px(34.))
                                        .h(px(24.))
                                        .rounded(px(8.))
                                        .bg(if selected {
                                            tint(0xffffff, 0.08)
                                        } else {
                                            tint(0xffffff, 0.025)
                                        })
                                        .border_1()
                                        .border_color(if selected {
                                            hairline(0.12)
                                        } else {
                                            hairline(0.04)
                                        })
                                        .text_size(px(9.5))
                                        .font_weight(if selected {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::NORMAL
                                        })
                                        .text_color(solid(if selected { TEXT } else { FAINT }))
                                        .cursor_pointer()
                                        .hover(|style| style.bg(tint(0xffffff, 0.06)))
                                        .on_click(cx.listener(
                                            move |this, _: &ClickEvent, _window, cx| {
                                                this.set_snooze(*minutes, cx)
                                            },
                                        ))
                                        .child(format!("{minutes}m"))
                                }),
                            )),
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
            MUTED
        };

        div()
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(div().size(px(5.)).rounded_full().bg(solid(ACCENT_DEEP)))
                    .child(
                        div()
                            .text_size(px(9.5))
                            .text_color(solid(if view.note.is_some() {
                                note_color
                            } else {
                                FAINT
                            }))
                            .child(
                                view.note
                                    .clone()
                                    .unwrap_or_else(|| "Local only  ·  no network".to_string()),
                            ),
                    ),
            )
            .child(
                div()
                    .id("reload-messages")
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .rounded(px(7.))
                    .px(px(6.))
                    .py(px(3.))
                    .text_size(px(9.5))
                    .text_color(solid(FAINT))
                    .cursor_pointer()
                    .hover(|style| style.bg(tint(0xffffff, 0.05)).text_color(solid(MUTED)))
                    .on_click(
                        cx.listener(|this, _: &ClickEvent, _window, cx| this.reload_messages(cx)),
                    )
                    .child(
                        svg()
                            .path("icons/refresh-cw.svg")
                            .size(px(11.))
                            .text_color(solid(FAINT)),
                    )
                    .child("Reload messages"),
            )
    }
}

impl Render for Dashboard {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.snapshot(cx);

        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .px(px(22.))
            .pt(px(18.))
            .pb(px(16.))
            .bg(linear_gradient(
                175.,
                linear_color_stop(solid(BG_TOP), 0.),
                linear_color_stop(solid(BG_BOTTOM), 1.),
            ))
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
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .flex_1()
                    .child(self.render_header(&view))
                    .child(self.render_hero(&view, cx))
                    .child(self.render_categories(&view, cx))
                    .child(self.render_rhythm(&view, cx))
                    .child(div().flex_1())
                    .child(self.render_footer(&view, cx)),
            )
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

fn category_chip(category: Category, available: bool) -> impl IntoElement {
    let color = if available { category.color() } else { FAINT };
    div()
        .flex()
        .items_center()
        .gap(px(5.))
        .px(px(8.))
        .h(px(22.))
        .rounded_full()
        .bg(tint(color, 0.09))
        .border_1()
        .border_color(tint(color, 0.14))
        .child(
            svg()
                .path(if available {
                    category.icon()
                } else {
                    "icons/clock.svg"
                })
                .size(px(11.))
                .text_color(solid(color)),
        )
        .child(
            div()
                .text_size(px(10.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(solid(color))
                .child(if available {
                    category.name()
                } else {
                    "No reminders"
                }),
        )
}

fn toggle_switch(enabled: bool, color: u32) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .w(px(32.))
        .h(px(18.))
        .p(px(2.))
        .rounded_full()
        .bg(if enabled {
            tint(color, 0.85)
        } else {
            tint(0xffffff, 0.08)
        })
        .when(enabled, |this| this.justify_end())
        .child(div().size(px(14.)).rounded_full().bg(if enabled {
            solid(0x10231d)
        } else {
            tint(0xffffff, 0.55)
        }))
}

fn step_button(
    id: &'static str,
    kind: &'static str,
    handler: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .size(px(26.))
        .rounded(px(8.))
        .bg(tint(0xffffff, 0.04))
        .border_1()
        .border_color(hairline(0.06))
        .cursor_pointer()
        .hover(|style| style.bg(tint(0xffffff, 0.08)))
        .on_click(handler)
        .child(
            div()
                .text_size(px(15.))
                .line_height(px(15.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(solid(MUTED))
                .child(if kind == "plus" { "+" } else { "-" }),
        )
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
