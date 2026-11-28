use eframe::egui::IconData;

const ICON_SIZE: u32 = 64;

pub fn icon_data() -> IconData {
    IconData {
        rgba: icon_rgba(),
        width: ICON_SIZE,
        height: ICON_SIZE,
    }
}

pub fn icon_rgba() -> Vec<u8> {
    let size = ICON_SIZE as usize;
    let mut out = vec![0u8; size * size * 4];
    let center = 32.0f32;
    let radius = 30.0f32;
    let mint = [0x8f, 0xe3, 0xbc];
    let dark = [0x0a, 0x1a, 0x14];

    let stem_start = (20.0, 46.0);
    let stem_end = (46.0, 18.0);
    let mut barbs = Vec::new();
    for t in [0.24f32, 0.42, 0.60, 0.76] {
        let x = stem_start.0 + (stem_end.0 - stem_start.0) * t;
        let y = stem_start.1 + (stem_end.1 - stem_start.1) * t;
        barbs.push(((x, y), (x - 9.5, y - 4.0)));
        barbs.push(((x, y), (x - 10.0, y + 2.5)));
    }

    for py in 0..size {
        for px in 0..size {
            let mut accum = [0u32; 4];
            // 3x3 supersampling keeps the small icon legible when the OS
            // downscales it to 16 or 24 pixels.
            for sy in 0..3 {
                for sx in 0..3 {
                    let x = px as f32 + (sx as f32 + 0.5) / 3.0;
                    let y = py as f32 + (sy as f32 + 0.5) / 3.0;
                    if (x - center).powi(2) + (y - center).powi(2) > radius * radius {
                        continue;
                    }
                    let on_feather = distance_to_segment(x, y, stem_start, stem_end) < 1.55
                        || barbs
                            .iter()
                            .any(|(a, b)| distance_to_segment(x, y, *a, *b) < 1.25);
                    let color = if on_feather { dark } else { mint };
                    accum[0] += color[0] as u32;
                    accum[1] += color[1] as u32;
                    accum[2] += color[2] as u32;
                    accum[3] += 255;
                }
            }
            let i = (py * size + px) * 4;
            out[i] = (accum[0] / 9) as u8;
            out[i + 1] = (accum[1] / 9) as u8;
            out[i + 2] = (accum[2] / 9) as u8;
            out[i + 3] = (accum[3] / 9) as u8;
        }
    }
    out
}

fn distance_to_segment(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (ax, ay) = a;
    let (bx, by) = b;
    let dx = bx - ax;
    let dy = by - ay;
    let length_squared = dx * dx + dy * dy;
    if length_squared == 0.0 {
        return ((x - ax).powi(2) + (y - ay).powi(2)).sqrt();
    }
    let t = (((x - ax) * dx + (y - ay) * dy) / length_squared).clamp(0.0, 1.0);
    let px = ax + t * dx;
    let py = ay + t * dy;
    ((x - px).powi(2) + (y - py).powi(2)).sqrt()
}
