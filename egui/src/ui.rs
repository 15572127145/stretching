use std::f32::consts::PI;

use eframe::egui::{
    self, Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Mesh, Painter, Pos2,
    Rect, Response, Rounding, Sense, Shape, Stroke, Ui, pos2, vec2,
};

pub const BG_TOP: Color32 = Color32::from_rgb(0x0c, 0x16, 0x18);
pub const BG_BOTTOM: Color32 = Color32::from_rgb(0x08, 0x0b, 0x0e);
pub const SURFACE: Color32 = Color32::from_rgb(0x11, 0x19, 0x20);
pub const TEXT: Color32 = Color32::from_rgb(0xea, 0xf1, 0xf5);
pub const MUTED: Color32 = Color32::from_rgb(0x93, 0xa2, 0xb0);
pub const FAINT: Color32 = Color32::from_rgb(0x64, 0x71, 0x7d);
pub const ACCENT: Color32 = Color32::from_rgb(0x8f, 0xe3, 0xbc);
pub const ACCENT_HOVER: Color32 = Color32::from_rgb(0xa8, 0xf2, 0xd0);
pub const ACCENT_DEEP: Color32 = Color32::from_rgb(0x53, 0xb8, 0x98);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x0a, 0x17, 0x12);
pub const WARNING: Color32 = Color32::from_rgb(0xf4, 0xc0, 0x7f);

pub fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

pub fn with_alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

pub fn blend(base: Color32, top: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        mix(base.r(), top.r()),
        mix(base.g(), top.g()),
        mix(base.b(), top.b()),
        255,
    )
}

#[derive(Copy, Clone)]
pub enum Weight {
    Regular,
    Medium,
    SemiBold,
    Display,
    Serif,
}

pub fn font_id(size: f32, weight: Weight) -> FontId {
    let family = match weight {
        Weight::Regular => FontFamily::Proportional,
        Weight::Medium => FontFamily::Name("inter-medium".into()),
        Weight::SemiBold => FontFamily::Name("inter-semibold".into()),
        Weight::Display => FontFamily::Name("inter-display".into()),
        Weight::Serif => FontFamily::Name("instrument-serif".into()),
    };
    FontId::new(size, family)
}

pub fn setup_fonts(ctx: &egui::Context) {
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
    fonts.font_data.insert(
        "instrument-serif".to_owned(),
        FontData::from_static(include_bytes!(
            "../assets/fonts/InstrumentSerif-Regular.ttf"
        )),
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
        ("instrument-serif", "instrument-serif"),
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

pub fn gradient(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

pub fn horizontal_gradient(painter: &Painter, rect: Rect, left: Color32, right: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), left);
    mesh.colored_vertex(rect.right_top(), right);
    mesh.colored_vertex(rect.right_bottom(), right);
    mesh.colored_vertex(rect.left_bottom(), left);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Icon {
    Feather,
    Posture,
    Stretch,
    Movement,
    Water,
    Clock,
    Pause,
    Play,
    Zap,
    Check,
    Moon,
    Refresh,
    Plus,
    Minus,
}

pub fn icon(
    painter: &Painter,
    icon: Icon,
    center: Pos2,
    size: f32,
    color: Color32,
    background: Color32,
) {
    let s = size * 0.5;
    let stroke_width = (size * 0.085).clamp(1.0, 2.2);
    let stroke = Stroke::new(stroke_width, color);

    match icon {
        Icon::Pause => {
            let width = (s * 0.32).max(1.4);
            let height = s * 1.05;
            painter.rect_filled(
                Rect::from_center_size(center + vec2(-s * 0.3, 0.0), vec2(width, height)),
                1.0,
                color,
            );
            painter.rect_filled(
                Rect::from_center_size(center + vec2(s * 0.3, 0.0), vec2(width, height)),
                1.0,
                color,
            );
        }
        Icon::Play => {
            painter.add(Shape::convex_polygon(
                vec![
                    center + vec2(-s * 0.35, -s * 0.6),
                    center + vec2(-s * 0.35, s * 0.6),
                    center + vec2(s * 0.55, 0.0),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Zap => {
            painter.add(Shape::convex_polygon(
                vec![
                    center + vec2(0.05 * s, -s * 0.95),
                    center + vec2(0.62 * s, -s * 0.05),
                    center + vec2(0.16 * s, -s * 0.05),
                    center + vec2(0.32 * s, s * 0.95),
                    center + vec2(-s * 0.62, 0.02 * s),
                    center + vec2(-s * 0.1, 0.02 * s),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Check => {
            painter.add(Shape::line(
                vec![
                    center + vec2(-s * 0.7, 0.0),
                    center + vec2(-s * 0.15, s * 0.5),
                    center + vec2(s * 0.75, -s * 0.55),
                ],
                stroke,
            ));
        }
        Icon::Clock => {
            painter.circle_stroke(center, s * 0.8, stroke);
            painter.line_segment([center, center + vec2(0.0, -s * 0.45)], stroke);
            painter.line_segment([center, center + vec2(s * 0.36, 0.0)], stroke);
        }
        Icon::Posture => {
            painter.circle_stroke(center + vec2(0.0, -s * 0.43), s * 0.27, stroke);
            painter.add(Shape::line(
                vec![
                    center + vec2(-s * 0.58, s * 0.62),
                    center + vec2(-s * 0.18, s * 0.24),
                    center + vec2(s * 0.18, s * 0.24),
                    center + vec2(s * 0.58, s * 0.62),
                ],
                stroke,
            ));
        }
        Icon::Stretch => {
            for (dx, dy) in [(1.0, -1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let from = center + vec2(dx * s * 0.2, dy * s * 0.2);
                let to = center + vec2(dx * s * 0.78, dy * s * 0.78);
                painter.line_segment([from, to], stroke);
                let along = vec2(-dx * stroke_width * 2.4, -dy * stroke_width * 2.4);
                let across = vec2(-dy * stroke_width * 1.7, dx * stroke_width * 1.7);
                painter.line_segment([to, to + along + across], stroke);
                painter.line_segment([to, to + along - across], stroke);
            }
        }
        Icon::Movement => {
            for (index, dy) in [-0.42, 0.0, 0.42].into_iter().enumerate() {
                let points = (0..=8)
                    .map(|i| {
                        let x = -s * 0.82 + i as f32 * s * 0.205;
                        let wave = ((i as f32 + index as f32 * 0.7) / 2.0 * PI).sin() * s * 0.14;
                        center + vec2(x, dy * s + wave)
                    })
                    .collect();
                painter.add(Shape::line(points, stroke));
            }
        }
        Icon::Water => {
            painter.add(Shape::convex_polygon(
                vec![
                    center + vec2(0.0, -s * 0.92),
                    center + vec2(-s * 0.5, s * 0.06),
                    center + vec2(s * 0.5, s * 0.06),
                ],
                color,
                Stroke::NONE,
            ));
            painter.circle_filled(center + vec2(0.0, s * 0.24), s * 0.52, color);
        }
        Icon::Feather => {
            let tail = center + vec2(-s * 0.62, s * 0.68);
            let tip = center + vec2(s * 0.52, -s * 0.7);
            painter.line_segment([tail, tip], stroke);
            for t in [0.18, 0.38, 0.58, 0.78] {
                let point = tail + (tip - tail) * t;
                painter.line_segment(
                    [point, point + vec2(-s * 0.42, -s * 0.28)],
                    Stroke::new(stroke_width * 0.8, color),
                );
                painter.line_segment(
                    [point, point + vec2(-s * 0.5, s * 0.03)],
                    Stroke::new(stroke_width * 0.8, color),
                );
            }
        }
        Icon::Moon => {
            painter.circle_filled(center + vec2(-s * 0.08, 0.0), s * 0.68, color);
            painter.circle_filled(center + vec2(s * 0.28, -s * 0.14), s * 0.62, background);
        }
        Icon::Refresh => {
            let radius = s * 0.62;
            let start = -0.35 * PI;
            let sweep = 1.65 * PI;
            let points = (0..=14)
                .map(|i| {
                    let angle = start + sweep * (i as f32 / 14.0);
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
                    end - tangent * stroke_width * 2.4 + normal * stroke_width * 1.6,
                ],
                stroke,
            );
            painter.line_segment(
                [
                    end,
                    end - tangent * stroke_width * 2.4 - normal * stroke_width * 1.6,
                ],
                stroke,
            );
        }
        Icon::Plus => {
            let stroke = Stroke::new(stroke_width.max(1.6), color);
            painter.line_segment(
                [center + vec2(-s * 0.48, 0.0), center + vec2(s * 0.48, 0.0)],
                stroke,
            );
            painter.line_segment(
                [center + vec2(0.0, -s * 0.48), center + vec2(0.0, s * 0.48)],
                stroke,
            );
        }
        Icon::Minus => {
            let stroke = Stroke::new(stroke_width.max(1.6), color);
            painter.line_segment(
                [center + vec2(-s * 0.48, 0.0), center + vec2(s * 0.48, 0.0)],
                stroke,
            );
        }
    }
}

pub fn set_pointer_cursor(ui: &Ui, response: &Response) {
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

pub fn button(
    ui: &Ui,
    rect: Rect,
    id: egui::Id,
    label: &str,
    icon_kind: Icon,
    primary: bool,
    enabled: bool,
) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let base = rgb(0x10171c);
    let fill = if !enabled {
        blend(base, Color32::WHITE, 0.03)
    } else if primary {
        if pressed {
            ACCENT_DEEP
        } else if hovered {
            ACCENT_HOVER
        } else {
            ACCENT
        }
    } else if pressed {
        blend(base, Color32::WHITE, 0.09)
    } else if hovered {
        blend(base, Color32::WHITE, 0.11)
    } else {
        blend(base, Color32::WHITE, 0.055)
    };
    let stroke_color = if primary {
        Color32::TRANSPARENT
    } else {
        blend(base, Color32::WHITE, 0.08)
    };
    let text_color = if !enabled {
        FAINT
    } else if primary {
        ON_ACCENT
    } else {
        TEXT
    };

    let painter = ui.painter();
    painter.rect(
        rect,
        Rounding::same(13.0),
        fill,
        Stroke::new(1.0_f32, stroke_color),
    );
    let icon_background = fill;

    let label_width = text_width(painter, label, 12.5, Weight::Medium);
    let icon_width = 14.0;
    let gap = 7.0;
    let total = icon_width + gap + label_width;
    let start = rect.center().x - total * 0.5;
    icon(
        painter,
        icon_kind,
        pos2(start + icon_width * 0.5, rect.center().y),
        icon_width,
        text_color,
        icon_background,
    );
    text(
        painter,
        pos2(start + icon_width + gap, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        12.5,
        Weight::Medium,
        text_color,
    );

    set_pointer_cursor(ui, &response);
    response
}

pub fn chip(
    ui: &Ui,
    rect: Rect,
    id: egui::Id,
    label: &str,
    selected: bool,
    accent: Color32,
    enabled: bool,
) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    let hovered = enabled && response.hovered();
    let base = rgb(0x0d1417);
    let (fill, border, text_color) = if !enabled {
        (
            blend(base, Color32::WHITE, 0.025),
            blend(base, Color32::WHITE, 0.05),
            FAINT,
        )
    } else if selected {
        (blend(base, accent, 0.15), blend(base, accent, 0.32), accent)
    } else if hovered {
        (
            blend(base, Color32::WHITE, 0.09),
            blend(base, Color32::WHITE, 0.12),
            TEXT,
        )
    } else {
        (
            blend(base, Color32::WHITE, 0.045),
            blend(base, Color32::WHITE, 0.07),
            MUTED,
        )
    };

    let painter = ui.painter();
    painter.rect(
        rect,
        Rounding::same(8.0),
        fill,
        Stroke::new(1.0_f32, border),
    );
    text(
        painter,
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        9.5,
        Weight::Medium,
        text_color,
    );
    set_pointer_cursor(ui, &response);
    response
}

pub fn toggle(painter: &Painter, rect: Rect, on: bool, accent: Color32) {
    let track = if on {
        blend(SURFACE, accent, 0.85)
    } else {
        blend(SURFACE, Color32::WHITE, 0.10)
    };
    painter.rect(
        rect,
        Rounding::same(rect.height() * 0.5),
        track,
        Stroke::NONE,
    );
    let radius = rect.height() * 0.5 - 2.0;
    let x = if on {
        rect.right() - 2.0 - radius
    } else {
        rect.left() + 2.0 + radius
    };
    let knob = if on {
        rgb(0x10231d)
    } else {
        blend(track, Color32::WHITE, 0.55)
    };
    painter.circle_filled(pos2(x, rect.center().y), radius, knob);
}

pub fn pill(painter: &Painter, rect: Rect, label: &str, color: Color32, dot: bool) {
    let width = if dot {
        let text_width = text_width(painter, label, 10.5, Weight::Medium);
        rect.width().max(20.0 + 7.0 + text_width)
    } else {
        rect.width()
    };
    let actual = Rect::from_min_size(
        pos2(rect.right() - width, rect.top()),
        vec2(width, rect.height()),
    );
    painter.rect(
        actual,
        Rounding::same(actual.height() * 0.5),
        blend(BG_TOP, color, 0.10),
        Stroke::new(1.0_f32, blend(BG_TOP, color, 0.22)),
    );
    let mut x = actual.left() + 10.0;
    if dot {
        painter.circle_filled(pos2(x, actual.center().y), 3.0, color);
        x += 7.0;
    }
    text(
        painter,
        pos2(x, actual.center().y),
        Align2::LEFT_CENTER,
        label,
        10.5,
        Weight::Medium,
        color,
    );
}
