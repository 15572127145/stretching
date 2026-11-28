use gpui::{Hsla, rgb};

pub const BG_TOP: u32 = 0x0c1618;
pub const BG_BOTTOM: u32 = 0x080b0e;
pub const SURFACE: u32 = 0x111920;
pub const TEXT: u32 = 0xeaf1f5;
pub const MUTED: u32 = 0x93a2b0;
pub const FAINT: u32 = 0x64717d;
pub const ACCENT: u32 = 0x8fe3bc;
pub const ACCENT_DEEP: u32 = 0x53b898;
pub const ON_ACCENT: u32 = 0x0a1712;
pub const WARNING: u32 = 0xf4c07f;

pub fn solid(hex: u32) -> Hsla {
    rgb(hex).into()
}

pub fn tint(hex: u32, alpha: f32) -> Hsla {
    let mut color = Hsla::from(rgb(hex));
    color.a = alpha;
    color
}

pub fn hairline(alpha: f32) -> Hsla {
    tint(0xffffff, alpha)
}
