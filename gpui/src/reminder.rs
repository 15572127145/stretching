use gpui::{
    ClickEvent, Context, Entity, FocusHandle, FontWeight, KeyDownEvent, Render, Window, div,
    prelude::*, px,
};

use crate::model::{ActiveReminder, AppState, FALLBACK_CATEGORY_NAME};
use crate::theme::{ACCENT, BG, BORDER, FAINT, MUTED, TEXT, solid};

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
        let name = category
            .map(|category| category.name().to_lowercase())
            .unwrap_or_else(|| FALLBACK_CATEGORY_NAME.to_lowercase());
        let snooze_label = format!("Snooze {}m", self.active.snooze_minutes);

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(solid(BG))
            .border_1()
            .border_color(solid(BORDER))
            .text_color(solid(TEXT))
            .font_family("Inter")
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .px(px(18.))
                    .pt(px(18.))
                    .child(div().size(px(6.)).rounded_full().bg(solid(accent)))
                    .child(
                        div()
                            .text_size(px(9.5))
                            .text_color(solid(MUTED))
                            .child(name),
                    ),
            )
            .child(
                div()
                    .mt(px(10.))
                    .px(px(18.))
                    .flex_1()
                    .text_size(px(18.))
                    .line_height(px(24.))
                    .text_color(solid(TEXT))
                    .child(self.active.message.clone()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .px(px(18.))
                    .pb(px(16.))
                    .h(px(30.))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(9.))
                            .text_color(solid(FAINT))
                            .child("esc  ·  s"),
                    )
                    .child(popup_button(
                        "reminder-snooze",
                        snooze_label,
                        false,
                        cx.listener(|this, _: &ClickEvent, window, cx| this.snooze(window, cx)),
                    ))
                    .child(popup_button(
                        "reminder-done",
                        "Done".to_string(),
                        true,
                        cx.listener(|this, _: &ClickEvent, window, cx| this.done(window, cx)),
                    )),
            )
    }
}

fn popup_button(
    id: &'static str,
    label: String,
    primary: bool,
    handler: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let fill = if primary { TEXT } else { BG };
    let text_color = if primary { 0x000000 } else { MUTED };
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(if primary { 64. } else { 100. }))
        .h(px(30.))
        .rounded(px(4.))
        .bg(solid(fill))
        .border_1()
        .border_color(solid(if primary { TEXT } else { BORDER }))
        .text_size(px(10.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(solid(text_color))
        .cursor_pointer()
        .hover(|style| style.bg(solid(if primary { 0xffffff } else { 0x111111 })))
        .on_click(handler)
        .child(label)
}
