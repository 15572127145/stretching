use std::f32::consts::PI;

use eframe::egui::{
    Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Painter, Pos2, Rect, Response,
    Rounding, Sense, Shape, Stroke, Ui, pos2, vec2,
};

pub const BG: Color32 = Color32::BLACK;
pub const TEXT: Color32 = Color32::from_rgb(0xe8, 0xe8, 0xe8);
pub const MUTED: Color32 = Color32::from_rgb(0x8a, 0x8a, 0x8a);
pub const FAINT: Color32 = Color32::from_rgb(0x55, 0x55, 0x55);
pub const BORDER: Color32 = Color32::from_rgb(0x1e, 0x1e, 0x1e);
pub const ACCENT: Color32 = Color32::from_rgb(0x8f, 0xe3, 0xbc);
pub const WARNING: Color32 = Color32::from_rgb(0xf4, 0xc0, 0x7f);

pub fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

#[derive(Copy, Clone)]
pub enum Weight {
    Regular,
    Medium,
    SemiBold,
    Display,
}

pub fn font_id(size: f32, weight: Weight) -> FontId {
    let family = match weight {
        Weight::Regular => FontFamily::Proportional,
        Weight::Medium => FontFamily::Name("inter-medium".into()),
        Weight::SemiBold => FontFamily::Name("inter-semibold".into()),
        Weight::Display => FontFamily::Name("inter-display".into()),
    };
    FontId::new(size, family)
}

pub fn setup_fonts(ctx: &eframe::egui::Context) {
    let mut fonts = FontDefinitions::default();
    let fallbacks = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    fonts.font_data.insert(
        "inter-regular".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/Inter-Regular.ttf")),
    );
    fonts.font_data.insert(
        "inter-medium".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/Inter-Medium.ttf")),
    );
    fonts.font_data.insert(
        "inter-semibold".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/Inter-SemiBold.ttf")),
    );
    fonts.font_data.insert(
        "inter-display".to_owned(),
        FontData::from_static(include_bytes!("../assets/fonts/InterDisplay-SemiBold.ttf")),
    );

    let mut proportional = fallbacks.clone();
    proportional.insert(0, "inter-regular".to_owned());
    fonts
        .families
        .insert(FontFamily::Proportional, proportional);

    for (family, key) in [
        ("inter-medium", "inter-medium"),
        ("inter-semibold", "inter-semibold"),
        ("inter-display", "inter-display"),
    ] {
        let mut list = fallbacks.clone();
        list.insert(0, key.to_owned());
        fonts.families.insert(FontFamily::Name(family.into()), list);
    }

    ctx.set_fonts(fonts);
}

pub fn text(
    painter: &Painter,
    pos: Pos2,
    anchor: Align2,
    value: impl ToString,
    size: f32,
    weight: Weight,
    color: Color32,
) -> Rect {
    painter.text(pos, anchor, value, font_id(size, weight), color)
}

pub fn text_width(painter: &Painter, value: &str, size: f32, weight: Weight) -> f32 {
    painter
        .layout_no_wrap(value.to_owned(), font_id(size, weight), TEXT)
        .size()
        .x
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Icon {
    Pause,
    Play,
    Zap,
    Check,
    Clock,
    Refresh,
    Plus,
    Minus,
}

pub fn icon(painter: &Painter, icon: Icon, center: Pos2, size: f32, color: Color32) {
    let s = size * 0.5;
    let stroke_width = (size * 0.09).clamp(1.0, 1.8);
    let stroke = Stroke::new(stroke_width, color);

    match icon {
        Icon::Pause => {
            let width = (s * 0.34).max(1.4);
            let height = s * 1.05;
            painter.rect_filled(
                Rect::from_center_size(center + vec2(-s * 0.3, 0.0), vec2(width, height)),
                0.0,
                color,
            );
            painter.rect_filled(
                Rect::from_center_size(center + vec2(s * 0.3, 0.0), vec2(width, height)),
                0.0,
                color,
            );
        }
        Icon::Play => {
            painter.add(Shape::convex_polygon(
                vec![
                    center + vec2(-s * 0.32, -s * 0.58),
                    center + vec2(-s * 0.32, s * 0.58),
                    center + vec2(s * 0.55, 0.0),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Zap => {
            painter.add(Shape::convex_polygon(
                vec![
                    center + vec2(0.05 * s, -s * 0.9),
                    center + vec2(0.58 * s, -s * 0.05),
                    center + vec2(0.15 * s, -s * 0.05),
                    center + vec2(0.3 * s, s * 0.9),
                    center + vec2(-s * 0.58, 0.02 * s),
                    center + vec2(-s * 0.1, 0.02 * s),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Check => {
            painter.add(Shape::line(
                vec![
                    center + vec2(-s * 0.68, 0.0),
                    center + vec2(-s * 0.14, s * 0.48),
                    center + vec2(s * 0.72, -s * 0.52),
                ],
                stroke,
            ));
        }
        Icon::Clock => {
            painter.circle_stroke(center, s * 0.78, stroke);
            painter.line_segment([center, center + vec2(0.0, -s * 0.42)], stroke);
            painter.line_segment([center, center + vec2(s * 0.34, 0.0)], stroke);
        }
        Icon::Refresh => {
            let radius = s * 0.6;
            let start = -0.35 * PI;
            let sweep = 1.65 * PI;
            let points = (0..=12)
                .map(|i| {
                    let angle = start + sweep * (i as f32 / 12.0);
                    center + vec2(angle.cos(), angle.sin()) * radius
                })
                .collect::<Vec<_>>();
            painter.add(Shape::line(points, stroke));
            let end = center + vec2(start.cos(), start.sin()) * radius;
            let tangent = vec2(-start.sin(), start.cos());
            let normal = vec2(start.cos(), start.sin());
            painter.line_segment(
                [
                    end,
                    end - tangent * stroke_width * 2.2 + normal * stroke_width * 1.5,
                ],
                stroke,
            );
            painter.line_segment(
                [
                    end,
                    end - tangent * stroke_width * 2.2 - normal * stroke_width * 1.5,
                ],
                stroke,
            );
        }
        Icon::Plus => {
            let stroke = Stroke::new(stroke_width.max(1.4), color);
            painter.line_segment(
                [center + vec2(-s * 0.45, 0.0), center + vec2(s * 0.45, 0.0)],
                stroke,
            );
            painter.line_segment(
                [center + vec2(0.0, -s * 0.45), center + vec2(0.0, s * 0.45)],
                stroke,
            );
        }
        Icon::Minus => {
            let stroke = Stroke::new(stroke_width.max(1.4), color);
            painter.line_segment(
                [center + vec2(-s * 0.45, 0.0), center + vec2(s * 0.45, 0.0)],
                stroke,
            );
        }
    }
}

pub fn set_pointer_cursor(ui: &Ui, response: &Response) {
    if response.hovered() {
        ui.ctx()
            .set_cursor_icon(eframe::egui::CursorIcon::PointingHand);
    }
}

pub fn button(
    ui: &Ui,
    rect: Rect,
    id: eframe::egui::Id,
    label: &str,
    icon_kind: Icon,
    primary: bool,
    enabled: bool,
) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();

    let (fill, border, text_color) = if !enabled {
        (BG, rgb(0x171717), FAINT)
    } else if primary {
        (
            if pressed {
                rgb(0xd6d6d6)
            } else if hovered {
                Color32::WHITE
            } else {
                TEXT
            },
            Color32::TRANSPARENT,
            BG,
        )
    } else if pressed {
        (rgb(0x181818), rgb(0x333333), TEXT)
    } else if hovered {
        (rgb(0x111111), rgb(0x333333), TEXT)
    } else {
        (BG, BORDER, MUTED)
    };

    let painter = ui.painter();
    painter.rect(
        rect,
        Rounding::same(4.0),
        fill,
        Stroke::new(1.0_f32, border),
    );

    let label_width = text_width(painter, label, 10.5, Weight::Medium);
    let icon_width = 11.0;
    let gap = 6.0;
    let total = icon_width + gap + label_width;
    let start = rect.center().x - total * 0.5;
    icon(
        painter,
        icon_kind,
        pos2(start + icon_width * 0.5, rect.center().y),
        icon_width,
        text_color,
    );
    text(
        painter,
        pos2(start + icon_width + gap, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        10.5,
        Weight::Medium,
        text_color,
    );

    set_pointer_cursor(ui, &response);
    response
}

pub fn chip(
    ui: &Ui,
    rect: Rect,
    id: eframe::egui::Id,
    label: &str,
    selected: bool,
    accent: Color32,
    enabled: bool,
) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    let hovered = enabled && response.hovered();
    let (fill, border, text_color) = if !enabled {
        (BG, rgb(0x141414), FAINT)
    } else if selected {
        (BG, accent, accent)
    } else if hovered {
        (rgb(0x101010), rgb(0x333333), TEXT)
    } else {
        (BG, BORDER, MUTED)
    };

    let painter = ui.painter();
    painter.rect(
        rect,
        Rounding::same(4.0),
        fill,
        Stroke::new(1.0_f32, border),
    );
    text(
        painter,
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        9.0,
        Weight::Medium,
        text_color,
    );
    set_pointer_cursor(ui, &response);
    response
}

pub fn toggle(painter: &Painter, rect: Rect, on: bool, accent: Color32) {
    let fill = if on { accent } else { BG };
    let border = if on { accent } else { BORDER };
    painter.rect(
        rect,
        Rounding::same(rect.height() * 0.5),
        fill,
        Stroke::new(1.0_f32, border),
    );
    let radius = (rect.height() * 0.5 - 2.5).max(2.0);
    let x = if on {
        rect.right() - 2.0 - radius
    } else {
        rect.left() + 2.0 + radius
    };
    let knob = if on { BG } else { MUTED };
    painter.circle_filled(pos2(x, rect.center().y), radius, knob);
}

pub fn pill(painter: &Painter, rect: Rect, label: &str, color: Color32, dot: bool) {
    let text_width = text_width(painter, label, 9.5, Weight::Medium);
    let width = if dot { 10.0 + text_width } else { text_width };
    let x = rect.right() - width;
    let mut text_x = x;
    if dot {
        painter.circle_filled(pos2(x + 2.0, rect.center().y), 2.5, color);
        text_x += 10.0;
    }
    text(
        painter,
        pos2(text_x, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        9.5,
        Weight::Medium,
        color,
    );
}
