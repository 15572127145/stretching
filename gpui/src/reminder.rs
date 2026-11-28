use gpui::{
    ClickEvent, Context, Entity, FocusHandle, FontWeight, KeyDownEvent, Render, Window, div,
    linear_color_stop, linear_gradient, prelude::*, px, svg,
};

use crate::model::{ActiveReminder, AppState, FALLBACK_CATEGORY_NAME};
use crate::theme::{
    ACCENT, ACCENT_DEEP, FAINT, MUTED, ON_ACCENT, SURFACE, TEXT, hairline, solid, tint,
};

pub struct ReminderView {
    state: Entity<AppState>,
    active: ActiveReminder,
    pub(crate) focus: FocusHandle,
}

impl ReminderView {
    pub fn new(state: Entity<AppState>, active: ActiveReminder, cx: &mut Context<Self>) -> Self {
        Self {
            state,
            active,
            focus: cx.focus_handle(),
        }
    }

    pub(crate) fn settle(&mut self, snooze: bool, cx: &mut Context<Self>) {
        let state = self.state.clone();
        state.update(cx, |state, cx| {
            if snooze {
                state.snooze();
            } else {
                state.dismiss();
            }
            cx.notify();
        });
    }

    fn done(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settle(false, cx);
        window.remove_window();
    }

    fn snooze(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settle(true, cx);
        window.remove_window();
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.control
            || event.keystroke.modifiers.platform
            || event.keystroke.modifiers.alt
        {
            return;
        }
        match event.keystroke.key.as_str() {
            "escape" | "enter" | "return" | "space" => self.done(window, cx),
            "s" => self.snooze(window, cx),
            _ => {}
        }
    }
}

impl Render for ReminderView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focus.is_focused(window) {
            window.focus(&self.focus);
        }
        let category = self.active.category;
        let accent = category.map(|category| category.color()).unwrap_or(ACCENT);
        let category_name = category
            .map(|category| category.name())
            .unwrap_or(FALLBACK_CATEGORY_NAME);
        let icon = category
            .map(|category| category.icon())
            .unwrap_or("icons/clock.svg");
        let snooze_label = format!("Snooze {}", self.active.snooze_minutes);

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(solid(SURFACE))
            .text_color(solid(TEXT))
            .font_family("Inter")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .child(div().h(px(3.)).w_full().bg(solid(accent)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .px(px(22.))
                    .pt(px(18.))
                    .pb(px(18.))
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
                                    .size(px(40.))
                                    .rounded(px(13.))
                                    .bg(linear_gradient(
                                        145.,
                                        linear_color_stop(tint(accent, 0.22), 0.),
                                        linear_color_stop(tint(accent, 0.08), 1.),
                                    ))
                                    .border_1()
                                    .border_color(tint(accent, 0.2))
                                    .child(
                                        svg().path(icon).size(px(19.)).text_color(solid(accent)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(1.))
                                    .child(
                                        div()
                                            .text_size(px(10.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(solid(accent))
                                            .child(category_name.to_uppercase()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .text_color(solid(FAINT))
                                            .child("a small pause for you"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .mt(px(14.))
                            .flex_1()
                            .text_size(px(21.))
                            .line_height(px(29.))
                            .text_color(solid(TEXT))
                            .child(self.active.message.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(
                                div()
                                    .flex_1()
                                    .text_size(px(9.5))
                                    .text_color(tint(FAINT, 0.85))
                                    .child("esc to dismiss  ·  s to snooze"),
                            )
                            .child(
                                div()
                                    .id("snooze-button")
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .h(px(38.))
                                    .px(px(13.))
                                    .rounded(px(11.))
                                    .bg(tint(0xffffff, 0.05))
                                    .border_1()
                                    .border_color(hairline(0.08))
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(solid(MUTED))
                                    .cursor_pointer()
                                    .hover(|style| {
                                        style.bg(tint(0xffffff, 0.09)).text_color(solid(TEXT))
                                    })
                                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                        this.snooze(window, cx)
                                    }))
                                    .child(
                                        svg()
                                            .path("icons/moon.svg")
                                            .size(px(13.))
                                            .text_color(solid(MUTED)),
                                    )
                                    .child(snooze_label),
                            )
                            .child(
                                div()
                                    .id("done-button")
                                    .flex()
                                    .items_center()
                                    .gap(px(6.))
                                    .h(px(38.))
                                    .px(px(15.))
                                    .rounded(px(11.))
                                    .bg(solid(ACCENT))
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(solid(ON_ACCENT))
                                    .cursor_pointer()
                                    .hover(|style| style.bg(solid(0xa8f2d0)))
                                    .active(|style| style.bg(solid(ACCENT_DEEP)))
                                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                                        this.done(window, cx)
                                    }))
                                    .child(
                                        svg()
                                            .path("icons/check.svg")
                                            .size(px(13.))
                                            .text_color(solid(ON_ACCENT)),
                                    )
                                    .child("Done"),
                            ),
                    ),
            )
    }
}
