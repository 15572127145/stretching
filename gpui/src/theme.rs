use gpui::{Hsla, rgb};

pub const BG: u32 = 0x000000;
pub const TEXT: u32 = 0xe8e8e8;
pub const MUTED: u32 = 0x8a8a8a;
pub const FAINT: u32 = 0x555555;
pub const BORDER: u32 = 0x1e1e1e;
pub const ACCENT: u32 = 0x8fe3bc;
pub const WARNING: u32 = 0xf4c07f;

pub fn solid(hex: u32) -> Hsla {
    rgb(hex).into()
}

pub fn tint(hex: u32, alpha: f32) -> Hsla {
    let mut color = Hsla::from(rgb(hex));
    color.a = alpha;
    color
}
