//! Procedural artwork. Every texture in the game is painted at startup with a tiny
//! software rasterizer so the project is self-contained and has no borrowed art.

use bevy::prelude::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::model::GEM_SIZE;

pub const GOLD: [f32; 3] = [0.96, 0.79, 0.42];
pub const GOLD_LIGHT: [f32; 3] = [1.0, 0.92, 0.68];
pub const GOLD_DARK: [f32; 3] = [0.45, 0.28, 0.08];
pub const INK: [f32; 3] = [0.035, 0.05, 0.11];
pub const CREAM: [f32; 3] = [0.98, 0.95, 0.86];
pub const ICE: [f32; 3] = [0.66, 0.82, 1.0];

pub struct GemPalette {
    pub base: [f32; 3],
    pub light: [f32; 3],
    pub dark: [f32; 3],
    pub glow: [f32; 3],
}

pub const GEM_PALETTES: [GemPalette; 7] = [
    // Ruby
    GemPalette {
        base: [0.93, 0.09, 0.28],
        light: [1.0, 0.62, 0.72],
        dark: [0.39, 0.015, 0.12],
        glow: [1.0, 0.18, 0.38],
    },
    // Topaz
    GemPalette {
        base: [1.0, 0.49, 0.08],
        light: [1.0, 0.84, 0.55],
        dark: [0.48, 0.14, 0.0],
        glow: [1.0, 0.61, 0.16],
    },
    // Citrine
    GemPalette {
        base: [1.0, 0.80, 0.08],
        light: [1.0, 0.97, 0.62],
        dark: [0.47, 0.31, 0.0],
        glow: [1.0, 0.88, 0.24],
    },
    // Emerald
    GemPalette {
        base: [0.07, 0.77, 0.44],
        light: [0.64, 1.0, 0.82],
        dark: [0.0, 0.28, 0.16],
        glow: [0.22, 1.0, 0.61],
    },
    // Sapphire
    GemPalette {
        base: [0.11, 0.48, 0.98],
        light: [0.65, 0.86, 1.0],
        dark: [0.0, 0.16, 0.47],
        glow: [0.26, 0.62, 1.0],
    },
    // Amethyst
    GemPalette {
        base: [0.60, 0.28, 1.0],
        light: [0.88, 0.74, 1.0],
        dark: [0.24, 0.045, 0.48],
        glow: [0.73, 0.42, 1.0],
    },
    // Diamond
    GemPalette {
        base: [0.72, 0.90, 1.0],
        light: [1.0, 1.0, 1.0],
        dark: [0.28, 0.46, 0.58],
        glow: [0.82, 0.96, 1.0],
    },
];

#[derive(Resource, Clone)]
pub struct Art {
    pub gems: [Handle<Image>; 7],
    pub flame_rings: [Vec<Handle<Image>>; 7],
    pub vortex: Handle<Image>,
    pub hyper: Handle<Image>,
    pub flame_badge: Handle<Image>,
    pub star_badge: Handle<Image>,
    pub clock_badge: Handle<Image>,
    pub hyper_halo: Handle<Image>,
    pub selection: Handle<Image>,
    pub hint: Handle<Image>,
    pub glow: Handle<Image>,
    pub spark: Handle<Image>,
    pub shard: Handle<Image>,
    pub ring: Handle<Image>,
    pub white: Handle<Image>,
    pub background: Handle<Image>,
    pub frame: Handle<Image>,
    pub floor: Handle<Image>,
    pub hud_panel: Handle<Image>,
    pub dialog: Handle<Image>,
    pub dialog_wide: Handle<Image>,
    pub cards: [Handle<Image>; 3],
    pub button: Handle<Image>,
    pub button_primary: Handle<Image>,
    pub pill: Handle<Image>,
    pub banner: Handle<Image>,
    pub toast: Handle<Image>,
    pub ornament: Handle<Image>,
    pub font_title: Handle<Font>,
    pub font_ui: Handle<Font>,
    pub font_bold: Handle<Font>,
}

pub fn setup_art(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    assets: Res<AssetServer>,
) {
    let mut gem_handles = Vec::new();
    for i in 0..7 {
        let img = make_gem(i, 512);
        gem_handles.push(images.add(canvas_image(img)));
    }
    let gems: [Handle<Image>; 7] = gem_handles.try_into().unwrap();
    let flame_rings: [Vec<Handle<Image>>; 7] = std::array::from_fn(|color| {
        (0..12)
            .map(|frame| images.add(canvas_image(make_flame_ring(192, color, frame))))
            .collect()
    });

    let art = Art {
        gems,
        flame_rings,
        vortex: images.add(canvas_image(make_vortex(640))),
        hyper: images.add(canvas_image(make_hyper(512))),
        flame_badge: images.add(canvas_image(make_flame_badge(160))),
        star_badge: images.add(canvas_image(make_star_badge(160))),
        clock_badge: images.add(canvas_image(make_clock_badge(144))),
        hyper_halo: images.add(canvas_image(make_hyper_halo(256))),
        selection: images.add(canvas_image(make_selection(240))),
        hint: images.add(canvas_image(make_hint(220))),
        glow: images.add(canvas_image(make_glow(256, 2.1))),
        spark: images.add(canvas_image(make_spark(160))),
        shard: images.add(canvas_image(make_shard(64))),
        ring: images.add(canvas_image(make_ring(256))),
        white: images.add(canvas_image(Canvas::solid(4, 4, [1.0, 1.0, 1.0, 1.0]))),
        background: images.add(canvas_image(make_background(2000, 1250))),
        frame: images.add(canvas_image(make_frame(860))),
        floor: images.add(canvas_image(make_floor(760))),
        hud_panel: images.add(canvas_image(make_hud_panel())),
        dialog: images.add(canvas_image(make_dialog(700, 560))),
        dialog_wide: images.add(canvas_image(make_dialog(820, 640))),
        cards: [
            images.add(canvas_image(make_card(360, 380, [0.92, 0.12, 0.30]))),
            images.add(canvas_image(make_card(360, 380, [1.0, 0.58, 0.12]))),
            images.add(canvas_image(make_card(360, 380, [0.12, 0.80, 0.48]))),
        ],
        button: images.add(canvas_image(make_button(320, 64, false))),
        button_primary: images.add(canvas_image(make_button(320, 64, true))),
        pill: images.add(canvas_image(make_pill(260, 48))),
        banner: images.add(canvas_image(make_banner(900, 170))),
        toast: images.add(canvas_image(make_toast(620, 62))),
        ornament: images.add(canvas_image(make_ornament(640, 30))),
        font_title: assets.load("fonts/Cinzel.ttf"),
        font_ui: assets.load("fonts/Lato-Regular.ttf"),
        font_bold: assets.load("fonts/Lato-Bold.ttf"),
    };
    commands.insert_resource(art);
}

fn canvas_image(canvas: Canvas) -> Image {
    Image::new(
        Extent3d {
            width: canvas.w,
            height: canvas.h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        canvas.rgba8(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
}

#[derive(Clone)]
pub struct Canvas {
    pub w: u32,
    pub h: u32,
    px: Vec<[f32; 4]>,
}

impl Canvas {
    pub fn new(w: u32, h: u32) -> Self {
        Self {
            w,
            h,
            px: vec![[0.0; 4]; (w * h) as usize],
        }
    }

    pub fn solid(w: u32, h: u32, color: [f32; 4]) -> Self {
        Self {
            w,
            h,
            px: vec![color; (w * h) as usize],
        }
    }

    #[inline]
    fn idx(&self, x: u32, y: u32) -> usize {
        (y * self.w + x) as usize
    }

    #[inline]
    fn blend(&mut self, x: i32, y: i32, color: [f32; 4]) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let a = color[3].clamp(0.0, 1.0);
        if a <= 0.0001 {
            return;
        }
        let i = self.idx(x as u32, y as u32);
        let d = &mut self.px[i];
        let out_a = a + d[3] * (1.0 - a);
        if out_a <= 0.0001 {
            return;
        }
        for c in 0..3 {
            d[c] = (color[c] * a + d[c] * d[3] * (1.0 - a)) / out_a;
        }
        d[3] = out_a;
    }

    pub fn gradient<F: Fn(f32, f32) -> [f32; 4]>(&mut self, f: F) {
        for y in 0..self.h {
            for x in 0..self.w {
                let u = x as f32 / self.w as f32;
                let v = y as f32 / self.h as f32;
                let c = f(u, v);
                if c[3] > 0.0 {
                    let i = self.idx(x, y);
                    self.px[i] = c;
                }
            }
        }
    }

    pub fn rgba8(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.px.len() * 4);
        for p in &self.px {
            out.push((p[0].clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
            out.push((p[1].clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
            out.push((p[2].clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
            out.push((p[3].clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
        }
        out
    }

    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, color: [f32; 4]) {
        let minx = x0.min(x1) - width - 1.0;
        let maxx = x0.max(x1) + width + 1.0;
        let miny = y0.min(y1) - width - 1.0;
        let maxy = y0.max(y1) + width + 1.0;
        let x0i = minx.floor().max(0.0) as i32;
        let x1i = maxx.ceil().min(self.w as f32) as i32;
        let y0i = miny.floor().max(0.0) as i32;
        let y1i = maxy.ceil().min(self.h as f32) as i32;
        for y in y0i..y1i {
            for x in x0i..x1i {
                let px = x as f32 + 0.5;
                let py = y as f32 + 0.5;
                let d = dist_to_segment(px, py, x0, y0, x1, y1);
                let a = ((width * 0.5 + 0.7 - d) / 1.4).clamp(0.0, 1.0);
                if a > 0.0 {
                    let mut c = color;
                    c[3] *= a;
                    self.blend(x, y, c);
                }
            }
        }
    }

    fn rect(&mut self, x0: f32, y0: f32, w: f32, h: f32, color: [f32; 4]) {
        for y in y0.max(0.0) as i32..(y0 + h).min(self.h as f32) as i32 {
            for x in x0.max(0.0) as i32..(x0 + w).min(self.w as f32) as i32 {
                self.blend(x, y, color);
            }
        }
    }

    fn circle(&mut self, cx: f32, cy: f32, radius: f32, color: [f32; 4], softness: f32) {
        let x0 = (cx - radius - 2.0).floor().max(0.0) as i32;
        let x1 = (cx + radius + 2.0).ceil().min(self.w as f32) as i32;
        let y0 = (cy - radius - 2.0).floor().max(0.0) as i32;
        let y1 = (cy + radius + 2.0).ceil().min(self.h as f32) as i32;
        for y in y0..y1 {
            for x in x0..x1 {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                let a = ((radius + softness * 0.5 - d) / softness).clamp(0.0, 1.0);
                if a > 0.0 {
                    let mut c = color;
                    c[3] *= a;
                    self.blend(x, y, c);
                }
            }
        }
    }

    fn soft_glow(&mut self, cx: f32, cy: f32, radius: f32, color: [f32; 4], falloff: f32) {
        let x0 = (cx - radius).floor().max(0.0) as i32;
        let x1 = (cx + radius).ceil().min(self.w as f32) as i32;
        let y0 = (cy - radius).floor().max(0.0) as i32;
        let y1 = (cy + radius).ceil().min(self.h as f32) as i32;
        for y in y0..y1 {
            for x in x0..x1 {
                let dx = (x as f32 + 0.5 - cx) / radius;
                let dy = (y as f32 + 0.5 - cy) / radius;
                let r = (dx * dx + dy * dy).sqrt();
                if r >= 1.0 {
                    continue;
                }
                let a = (1.0 - r).powf(falloff) * color[3];
                let mut c = color;
                c[3] = a;
                self.blend(x, y, c);
            }
        }
    }

    fn diamond(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, color: [f32; 4]) {
        let x0 = (cx - rx - 2.0).max(0.0) as i32;
        let x1 = (cx + rx + 2.0).min(self.w as f32) as i32;
        let y0 = (cy - ry - 2.0).max(0.0) as i32;
        let y1 = (cy + ry + 2.0).min(self.h as f32) as i32;
        for y in y0..y1 {
            for x in x0..x1 {
                let dx = (x as f32 + 0.5 - cx).abs() / rx;
                let dy = (y as f32 + 0.5 - cy).abs() / ry;
                let d = dx + dy;
                let a = ((1.0 - d) * rx.min(ry)).clamp(0.0, 1.0);
                if a > 0.0 {
                    let mut c = color;
                    c[3] *= a;
                    self.blend(x, y, c);
                }
            }
        }
    }

    fn arc(
        &mut self,
        cx: f32,
        cy: f32,
        radius: f32,
        width: f32,
        a0: f32,
        a1: f32,
        color: [f32; 4],
    ) {
        let pad = width + 2.0;
        let x0 = (cx - radius - pad).max(0.0) as i32;
        let x1 = (cx + radius + pad).min(self.w as f32) as i32;
        let y0 = (cy - radius - pad).max(0.0) as i32;
        let y1 = (cy + radius + pad).min(self.h as f32) as i32;
        for y in y0..y1 {
            for x in x0..x1 {
                let dx = x as f32 + 0.5 - cx;
                let dy = y as f32 + 0.5 - cy;
                let r = (dx * dx + dy * dy).sqrt();
                let mut ang = dy.atan2(dx);
                if ang < 0.0 {
                    ang += std::f32::consts::TAU;
                }
                let in_angle = if a0 <= a1 {
                    ang >= a0 && ang <= a1
                } else {
                    ang >= a0 || ang <= a1
                };
                if !in_angle {
                    continue;
                }
                let d = (r - radius).abs();
                let a = ((width * 0.5 + 0.75 - d) / 1.5).clamp(0.0, 1.0);
                if a > 0.0 {
                    let mut c = color;
                    c[3] *= a;
                    self.blend(x, y, c);
                }
            }
        }
    }
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn mul3(a: [f32; 3], m: f32) -> [f32; 3] {
    [a[0] * m, a[1] * m, a[2] * m]
}

fn add3(mut a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    a[0] += b[0];
    a[1] += b[1];
    a[2] += b[2];
    a
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash2(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ seed;
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let xf = x - xi as f32;
    let yf = y - yi as f32;
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);
    let a = hash2(xi as u32, yi as u32, seed);
    let b = hash2((xi + 1) as u32, yi as u32, seed);
    let c = hash2(xi as u32, (yi + 1) as u32, seed);
    let d = hash2((xi + 1) as u32, (yi + 1) as u32, seed);
    (a + (b - a) * u) * (1.0 - v) + (c + (d - c) * u) * v
}

fn fbm(mut x: f32, mut y: f32, octaves: u32, seed: u32) -> f32 {
    let mut amp = 0.5;
    let mut sum = 0.0;
    for i in 0..octaves {
        sum += value_noise(x, y, seed + i * 17) * amp;
        x = x * 2.03 + 13.7;
        y = y * 2.03 - 7.1;
        amp *= 0.5;
    }
    sum
}

fn dist_to_segment(px: f32, py: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let vx = x1 - x0;
    let vy = y1 - y0;
    let wx = px - x0;
    let wy = py - y0;
    let len2 = vx * vx + vy * vy;
    let t = if len2 <= 1e-6 {
        0.0
    } else {
        ((wx * vx + wy * vy) / len2).clamp(0.0, 1.0)
    };
    let dx = wx - vx * t;
    let dy = wy - vy * t;
    (dx * dx + dy * dy).sqrt()
}

fn point_in_poly(px: f32, py: f32, poly: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if ((yi > py) != (yj > py)) && (px < (xj - xi) * (py - yi) / (yj - yi) + xi) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn poly_sdf(px: f32, py: f32, poly: &[(f32, f32)]) -> f32 {
    let mut min_d = f32::MAX;
    for i in 0..poly.len() {
        let (x0, y0) = poly[i];
        let (x1, y1) = poly[(i + 1) % poly.len()];
        min_d = min_d.min(dist_to_segment(px, py, x0, y0, x1, y1));
    }
    if point_in_poly(px, py, poly) {
        -min_d
    } else {
        min_d
    }
}

fn scaled_poly(poly: &[(f32, f32)], scale: f32, ox: f32, oy: f32) -> Vec<(f32, f32)> {
    poly.iter()
        .map(|(x, y)| (x * scale + ox, y * scale + oy))
        .collect()
}

fn shape_for(i: usize) -> Vec<(f32, f32)> {
    match i {
        0 => vec![
            (0.0, -0.95),
            (0.56, -0.66),
            (0.84, 0.0),
            (0.56, 0.66),
            (0.0, 0.96),
            (-0.56, 0.66),
            (-0.84, 0.0),
            (-0.56, -0.66),
        ],
        1 => {
            let mut v = Vec::new();
            for k in 0..14 {
                let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::TAU / 14.0;
                v.push((a.cos() * 0.9, a.sin() * 0.92));
            }
            v
        }
        2 => vec![
            (-0.66, -0.84),
            (0.66, -0.84),
            (0.88, -0.56),
            (0.88, 0.56),
            (0.66, 0.84),
            (-0.66, 0.84),
            (-0.88, 0.56),
            (-0.88, -0.56),
        ],
        3 => vec![
            (0.0, -0.95),
            (0.74, -0.48),
            (0.78, 0.42),
            (0.0, 0.95),
            (-0.78, 0.42),
            (-0.74, -0.48),
        ],
        4 => vec![
            (0.0, -0.97),
            (0.48, -0.38),
            (0.79, 0.12),
            (0.54, 0.68),
            (0.0, 0.94),
            (-0.54, 0.68),
            (-0.79, 0.12),
            (-0.48, -0.38),
        ],
        5 => vec![
            (0.0, -0.96),
            (0.52, -0.42),
            (0.76, 0.0),
            (0.42, 0.62),
            (0.0, 0.94),
            (-0.42, 0.62),
            (-0.76, 0.0),
            (-0.52, -0.42),
        ],
        _ => vec![
            (0.0, -0.96),
            (0.42, -0.58),
            (0.88, -0.30),
            (0.58, 0.18),
            (0.0, 0.94),
            (-0.58, 0.18),
            (-0.88, -0.30),
            (-0.42, -0.58),
        ],
    }
}

fn make_gem(color_index: usize, size: u32) -> Canvas {
    let pal = &GEM_PALETTES[color_index];
    let shape = shape_for(color_index);
    let inner = scaled_poly(&shape, 0.54, -0.02, 0.02);
    let mut canvas = Canvas::new(size, size);
    let s = size as f32;
    let scale = s * 0.40;
    let light_dir = (-0.55f32, -0.84f32);
    let facets = 6.0 + color_index as f32 * 0.7;

    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let nx = (px - s * 0.5) / scale;
            let ny = (py - s * 0.5) / scale;
            let sd = poly_sdf(nx, ny, &shape);

            // A restrained colored bloom keeps the jewel edge crisp.
            if sd > 0.0 {
                let halo = (-(sd * 4.4).powi(2)).exp() * 0.09;
                if halo > 0.003 {
                    canvas.blend(
                        x as i32,
                        y as i32,
                        [pal.glow[0], pal.glow[1], pal.glow[2], halo],
                    );
                }
            }

            let coverage = (0.5 - sd * scale / 1.9).clamp(0.0, 1.0);
            if coverage <= 0.0 {
                continue;
            }
            if sd > 0.04 {
                continue;
            }

            let t = (ny * 0.5 + 0.5).clamp(0.0, 1.0);
            let mut col = lerp3(pal.base, pal.dark, t * 0.58);
            col = lerp3(col, pal.light, (1.0 - t) * 0.20);
            let angle = (ny - 0.02).atan2(nx);
            let facet = 0.5 + 0.5 * (angle * facets + color_index as f32 * 0.9).sin();
            let facet_mix = (facet - 0.5) * 0.40;
            if facet_mix >= 0.0 {
                col = lerp3(col, pal.light, facet_mix);
            } else {
                col = lerp3(col, pal.dark, -facet_mix);
            }
            let glow = smoothstep(0.08, 1.1, -sd);
            col = add3(col, mul3(pal.glow, glow * 0.055));

            // Inner table.
            let inner_sd = poly_sdf(nx, ny, &inner);
            if inner_sd < 0.0 {
                col = lerp3(col, pal.base, 0.20);
                col = lerp3(col, pal.light, 0.07 + 0.08 * facet);
                col = lerp3(col, pal.dark, t * 0.08);
            }
            let inner_edge = inner_sd.abs();
            if inner_edge < 0.010 {
                col = lerp3(col, pal.light, 0.38);
            }

            // Facet cuts from center to rim.
            for k in 0..shape.len() {
                if k % 2 != 0 {
                    continue;
                }
                let (vx, vy) = shape[k];
                let d = dist_to_segment(nx, ny, 0.0, 0.0, vx * 0.95, vy * 0.95);
                if d < 0.007 {
                    col = lerp3(col, pal.light, 0.18);
                }
            }

            // Bright, slightly directional bevel.
            let edge_dist = (-sd).max(0.0);
            let bevel = smoothstep(0.11, 0.0, edge_dist);
            if bevel > 0.0 {
                let radial = (nx * light_dir.0 + ny * light_dir.1).clamp(-1.0, 1.0);
                if radial > 0.0 {
                    col = lerp3(col, pal.light, bevel * 0.54 * radial);
                    col = add3(col, mul3(pal.glow, bevel * 0.045));
                } else {
                    col = lerp3(col, pal.dark, bevel * 0.62 * -radial);
                }
            }

            // Dark outer contour for definition against every background.
            if sd > -0.030 {
                let edge = smoothstep(-0.030, 0.005, sd);
                col = lerp3(col, pal.dark, edge * 0.72);
            }
            if edge_dist < 0.020 {
                col = lerp3(col, pal.dark, 0.38);
            }

            // Primary specular ellipse, smaller and punchier.
            let hx = nx + 0.25;
            let hy = ny + 0.39;
            let ca = 0.72;
            let sa = 0.69;
            let ex = hx * ca - hy * sa;
            let ey = hx * sa + hy * ca;
            let spec = (-(ex * ex) / 0.021 - (ey * ey) / 0.0045).exp();
            col = add3(col, mul3([1.0, 1.0, 1.0], spec * 0.72 * (1.0 - t * 0.35)));

            // Small glint low right.
            let gx = nx - 0.29;
            let gy = ny - 0.25;
            let glint = (-(gx * gx) / 0.0035 - (gy * gy) / 0.0014).exp();
            col = add3(col, mul3([1.0, 0.98, 0.9], glint * 0.48));

            // Four-point sparkle on the table.
            let sx = (nx + 0.23).abs();
            let sy = (ny + 0.35).abs();
            let star = ((sx * 22.0 + sy * 1.3).min(sy * 22.0 + sx * 1.3)).clamp(0.0, 1.0);
            let star_glow = (-(sx * sx + sy * sy) * 19.0).exp();
            col = add3(col, mul3([1.0; 3], star * star_glow * 0.45));

            canvas.blend(x as i32, y as i32, [col[0], col[1], col[2], coverage]);
        }
    }
    canvas
}

fn make_hyper(size: u32) -> Canvas {
    let mut canvas = Canvas::new(size, size);
    let shape = shape_for(0);
    let s = size as f32;
    let scale = s * 0.40;
    for y in 0..size {
        for x in 0..size {
            let nx = (x as f32 + 0.5 - s * 0.5) / scale;
            let ny = (y as f32 + 0.5 - s * 0.5) / scale;
            let sd = poly_sdf(nx, ny, &shape);
            if sd > 0.0 {
                let halo = (-(sd * 2.4).powi(2)).exp() * 0.34;
                if halo > 0.003 {
                    let hue = (nx.atan2(ny) / std::f32::consts::TAU + 1.0) % 1.0;
                    let c = hsv(hue, 0.7, 1.0);
                    canvas.blend(x as i32, y as i32, [c[0], c[1], c[2], halo]);
                }
            }
            let coverage = (0.5 - sd * scale / 1.9).clamp(0.0, 1.0);
            if coverage <= 0.0 || sd > 0.04 {
                continue;
            }
            let angle = ny.atan2(nx);
            let hue =
                ((angle / std::f32::consts::TAU + 0.5) * 1.35 + (nx * nx + ny * ny) * 0.4) % 1.0;
            let mut col = hsv(hue, 0.82, 1.0);
            let facet = 0.5 + 0.5 * (angle * 9.0).sin();
            col = lerp3(col, [1.0; 3], facet * 0.18);
            col = lerp3(col, [0.15, 0.03, 0.35], smoothstep(0.8, 0.0, -sd) * 0.25);
            let edge = smoothstep(0.13, 0.0, (-sd).max(0.0));
            if edge > 0.0 {
                col = lerp3(col, [1.0; 3], edge * 0.5);
            }
            let core = (-(nx * nx + ny * ny) * 1.7).exp();
            col = add3(col, mul3([1.0; 3], core * 0.32));
            let sx = (nx - 0.18).abs();
            let sy = (ny + 0.20).abs();
            let star = ((sx * 22.0 + sy).min(sy * 22.0 + sx)).clamp(0.0, 1.0);
            let star_glow = (-(sx * sx + sy * sy) * 20.0).exp();
            col = add3(col, mul3([1.0; 3], star * star_glow * 0.8));
            canvas.blend(x as i32, y as i32, [col[0], col[1], col[2], coverage]);
        }
    }
    // Rotating-color halo ring.
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 + 0.5 - s * 0.5) / (s * 0.5);
            let dy = (y as f32 + 0.5 - s * 0.5) / (s * 0.5);
            let r = (dx * dx + dy * dy).sqrt();
            if r > 0.72 && r < 0.95 {
                let hue = (dx.atan2(dy) / std::f32::consts::TAU + 1.0) % 1.0;
                let c = hsv(hue, 0.7, 1.0);
                let a = (1.0 - (r - 0.82).abs() / 0.10).max(0.0) * 0.45;
                canvas.blend(x as i32, y as i32, [c[0], c[1], c[2], a]);
            }
        }
    }
    canvas
}

fn hsv(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h = h.fract() * 6.0;
    let i = h.floor() as i32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i.rem_euclid(6) {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

/// The on-screen size of a gem's fire outline. The ring is generated against
/// each gem shape so it hugs the silhouette instead of floating as a circle.
pub const FLAME_RING_SIZE: f32 = 132.0;

/// One frame of a thin fire outline for one jewel shape. The outline is drawn
/// just outside the polygon silhouette, with small animated tongues.
fn make_flame_ring(size: u32, color_index: usize, frame: usize) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let half = s * 0.5;
    let phase = frame as f32 / 12.0 * std::f32::consts::TAU;
    let seed = 47 + color_index as u32 * 101 + frame as u32 * 7;
    let shape = shape_for(color_index);
    // Map texture coordinates into the shape's coordinate system. The visible
    // gem radius is GEM_SIZE * 0.40 because of the texture's transparent margin.
    let shape_scale = (FLAME_RING_SIZE * 0.5) / (GEM_SIZE * 0.40);

    for y in 0..size {
        for x in 0..size {
            let nx = (x as f32 + 0.5 - half) / half;
            let ny = (y as f32 + 0.5 - half) / half;
            let sx = nx * shape_scale;
            let sy = ny * shape_scale;
            let sd = poly_sdf(sx, sy, &shape);
            if sd < -0.01 || sd > 0.20 {
                continue;
            }
            let noise = fbm(
                sx * 3.4 + phase.cos() * 0.28,
                sy * 3.4 - phase.sin() * 0.28,
                3,
                seed,
            );
            let fine = fbm(
                sx * 8.5 - phase.sin() * 0.35,
                sy * 8.5 + phase.cos() * 0.26,
                2,
                seed + 53,
            );
            let top = (-sy).clamp(0.0, 1.0);
            let d = sd.max(0.0);
            let tongue = smoothstep(0.46, 0.68, fine) * (0.045 + 0.085 * top);
            let reach = (0.090 + (noise - 0.5) * 0.028 + tongue + top * 0.022).clamp(0.055, 0.185);
            if d > reach + 0.012 {
                continue;
            }
            let u = (d / reach.max(0.001)).clamp(0.0, 1.0);
            // Keep the fire mostly opaque so its orange does not blend into the
            // blue board and turn into a neon-purple halo.
            let alpha = (1.0 - smoothstep(0.80, 1.0, u)) * 0.97;
            if alpha <= 0.004 {
                continue;
            }
            let mut col = lerp3(
                [1.0, 0.92, 0.40],
                [1.0, 0.48, 0.012],
                smoothstep(0.0, 0.52, u),
            );
            col = lerp3(col, [1.0, 0.15, 0.002], smoothstep(0.52, 1.0, u));
            let hot = (1.0 - smoothstep(0.0, 0.022, d)) * 0.6;
            col = lerp3(col, [1.0, 1.0, 0.76], hot);
            c.blend(x as i32, y as i32, [col[0], col[1], col[2], alpha]);
        }
    }
    c
}

/// A swirling portal used by the level transition. The dark centre reads as a
/// hole in the board; the arms and embers pull the eye inward.
fn make_vortex(size: u32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let half = s * 0.5;
    for y in 0..size {
        for x in 0..size {
            let nx = (x as f32 + 0.5 - half) / half;
            let ny = (y as f32 + 0.5 - half) / half;
            let r = (nx * nx + ny * ny).sqrt();
            if r > 1.02 {
                continue;
            }
            let angle = ny.atan2(nx);
            let noise = fbm(angle * 2.0 + r * 4.0 + 2.2, r * 5.0 - angle * 0.8, 4, 811);
            let spiral = (angle * 3.0 + (r + 0.06).ln() * 8.4 + 0.8).sin();
            let arms = smoothstep(0.38, 0.92, spiral * 0.5 + 0.5 + (noise - 0.5) * 0.45);
            let veil = smoothstep(0.20, 0.42, r) * (1.0 - smoothstep(0.86, 1.0, r));
            let rim = (1.0 - smoothstep(0.0, 0.035, (r - 0.18).abs())) * 0.45;
            let outer_rim = (1.0 - smoothstep(0.0, 0.025, (r - 0.84).abs())) * 0.35;

            let mut color = lerp3(
                [0.20, 0.65, 1.0],
                [1.0, 0.72, 0.28],
                (0.5 + 0.5 * (angle * 2.0 + 1.6).sin()).clamp(0.0, 1.0),
            );
            let mut alpha = arms * veil * 0.62;
            alpha += rim * 0.9;
            alpha += outer_rim * 0.5;
            // A hot inner lip around the throat of the tunnel.
            if r > 0.15 && r < 0.27 {
                let lip = 1.0 - smoothstep(0.0, 0.08, (r - 0.21).abs());
                color = lerp3(color, [0.72, 0.92, 1.0], lip * 0.7);
                alpha += lip * 0.35;
            }
            let core = 1.0 - smoothstep(0.0, 0.18, r);
            if core > 0.0 {
                color = lerp3(color, [0.005, 0.01, 0.035], core);
                alpha = alpha.max(core * 0.98);
            }
            // Sparse star flecks inside the swirl.
            let fleck = hash2(x / 2, y / 2, 97);
            if r > 0.25 && r < 0.92 && fleck > 0.993 {
                color = [1.0, 0.95, 0.72];
                alpha = 0.9;
            }
            if alpha > 0.004 {
                c.blend(
                    x as i32,
                    y as i32,
                    [color[0], color[1], color[2], alpha.clamp(0.0, 1.0)],
                );
            }
        }
    }
    c
}

fn make_flame_badge(size: u32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let cx = s * 0.5;
    let cy = s * 0.5;
    c.soft_glow(cx, cy, s * 0.5, [1.0, 0.38, 0.04, 0.34], 2.1);
    c.circle(cx, cy, s * 0.41, [0.10, 0.035, 0.02, 0.34], s * 0.02);
    c.arc(
        cx,
        cy,
        s * 0.405,
        s * 0.025,
        0.0,
        std::f32::consts::TAU,
        [1.0, 0.62, 0.12, 0.95],
    );
    c.arc(
        cx,
        cy,
        s * 0.36,
        s * 0.009,
        0.0,
        std::f32::consts::TAU,
        [1.0, 0.90, 0.55, 0.50],
    );

    // A bold, readable flame silhouette with a dark contour.
    let outer = [
        (0.50, 0.14),
        (0.61, 0.31),
        (0.72, 0.50),
        (0.68, 0.70),
        (0.57, 0.86),
        (0.50, 0.90),
        (0.42, 0.86),
        (0.30, 0.71),
        (0.27, 0.53),
        (0.36, 0.33),
        (0.41, 0.45),
        (0.46, 0.26),
    ];
    let outer: Vec<(f32, f32)> = outer.iter().map(|(x, y)| (x * s, y * s)).collect();
    let inner = [
        (0.50, 0.35),
        (0.59, 0.56),
        (0.60, 0.72),
        (0.50, 0.82),
        (0.40, 0.71),
        (0.41, 0.55),
    ];
    let inner: Vec<(f32, f32)> = inner.iter().map(|(x, y)| (x * s, y * s)).collect();

    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let sd = poly_sdf(px, py, &outer);
            if sd > 2.0 {
                continue;
            }
            if sd < 0.0 {
                let t = ((py / s) - 0.2).clamp(0.0, 1.0);
                let mut col = lerp3([1.0, 0.92, 0.40], [1.0, 0.19, 0.015], t);
                let hot =
                    (-((px - s * 0.5).powi(2) + (py - s * 0.68).powi(2)) / (s * s * 0.012)).exp();
                col = add3(col, [hot * 0.55, hot * 0.48, hot * 0.22]);
                c.blend(x as i32, y as i32, [col[0], col[1], col[2], 0.97]);
            }
            let edge = (sd.abs() - 1.6).max(0.0);
            if sd > 0.0 && sd < 3.2 {
                let a = (1.0 - edge / 1.6).clamp(0.0, 1.0) * 0.9;
                c.blend(x as i32, y as i32, [0.16, 0.03, 0.0, a]);
            }
            // Inner pale-hot flame.
            let isd = poly_sdf(px, py, &inner);
            if isd < 0.8 {
                let a = (0.8 - isd).clamp(0.0, 1.0);
                c.blend(x as i32, y as i32, [1.0, 0.95, 0.65, a * 0.95]);
            }
        }
    }
    // Embers.
    for (x, y, r) in [
        (0.28, 0.32, 2.6),
        (0.72, 0.38, 2.0),
        (0.69, 0.24, 1.5),
        (0.31, 0.68, 1.4),
    ] {
        c.circle(x * s, y * s, r * (s / 160.0), [1.0, 0.78, 0.28, 0.95], 1.0);
    }
    c
}

fn make_star_badge(size: u32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let cx = s * 0.5;
    let cy = s * 0.5;
    c.circle(cx, cy, s * 0.4, [1.0, 0.84, 0.35, 0.16], s * 0.08);
    c.arc(
        cx,
        cy,
        s * 0.4,
        2.0,
        0.0,
        std::f32::consts::TAU,
        [1.0, 0.88, 0.5, 0.75],
    );
    let mut pts = Vec::new();
    for k in 0..16 {
        let r = if k % 2 == 0 { s * 0.34 } else { s * 0.12 };
        let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::TAU / 16.0;
        pts.push((cx + a.cos() * r, cy + a.sin() * r));
    }
    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            let sd = poly_sdf(px, py, &pts);
            if sd < 0.8 {
                let cov = (0.8 - sd).clamp(0.0, 1.0) * 0.95;
                let col = lerp3(
                    [1.0, 0.57, 0.12],
                    [1.0, 0.99, 0.78],
                    smoothstep(0.0, s * 0.25, s * 0.5 - sd),
                );
                c.blend(x as i32, y as i32, [col[0], col[1], col[2], cov]);
            }
        }
    }
    c.soft_glow(cx, cy, s * 0.5, [1.0, 0.8, 0.35, 0.28], 2.4);
    c
}

fn make_clock_badge(size: u32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let cx = s * 0.5;
    let cy = s * 0.5;
    c.soft_glow(cx, cy, s * 0.5, [0.2, 0.9, 1.0, 0.20], 2.2);
    c.circle(cx, cy, s * 0.36, [0.02, 0.16, 0.28, 0.92], 1.5);
    c.arc(
        cx,
        cy,
        s * 0.36,
        s * 0.035,
        0.0,
        std::f32::consts::TAU,
        [0.55, 0.96, 1.0, 1.0],
    );
    c.arc(
        cx,
        cy,
        s * 0.30,
        1.5,
        0.0,
        std::f32::consts::TAU,
        [0.35, 0.75, 0.9, 0.5],
    );
    c.circle(cx, cy, s * 0.035, [1.0, 1.0, 1.0, 1.0], 1.2);
    c.line(cx, cy, cx, cy - s * 0.20, s * 0.035, [0.8, 1.0, 1.0, 0.95]);
    c.line(
        cx,
        cy,
        cx + s * 0.15,
        cy + s * 0.07,
        s * 0.03,
        [0.8, 1.0, 1.0, 0.95],
    );
    for k in 0..12 {
        let a = k as f32 * std::f32::consts::TAU / 12.0;
        let r0 = s * 0.27;
        let r1 = s * 0.29;
        c.line(
            cx + a.cos() * r0,
            cy + a.sin() * r0,
            cx + a.cos() * r1,
            cy + a.sin() * r1,
            1.2,
            [0.6, 0.95, 1.0, 0.7],
        );
    }
    c
}

fn make_hyper_halo(size: u32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let cx = s * 0.5;
    let cy = s * 0.5;
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 + 0.5 - cx) / (s * 0.5);
            let dy = (y as f32 + 0.5 - cy) / (s * 0.5);
            let r = (dx * dx + dy * dy).sqrt();
            if r < 0.55 || r > 1.0 {
                continue;
            }
            let hue = (dx.atan2(dy) / std::f32::consts::TAU + 1.0) % 1.0;
            let col = hsv(hue, 0.65, 1.0);
            let a = ((1.0 - r) * 1.8).clamp(0.0, 1.0) * ((r - 0.55) * 5.0).clamp(0.0, 1.0) * 0.5;
            c.blend(x as i32, y as i32, [col[0], col[1], col[2], a]);
        }
    }
    c
}

fn make_glow(size: u32, falloff: f32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 + 0.5 - s * 0.5) / (s * 0.5);
            let dy = (y as f32 + 0.5 - s * 0.5) / (s * 0.5);
            let r = (dx * dx + dy * dy).sqrt();
            if r > 1.0 {
                continue;
            }
            let a = (1.0 - r).powf(falloff);
            c.blend(x as i32, y as i32, [1.0, 1.0, 1.0, a]);
        }
    }
    c
}

fn make_spark(size: u32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let cx = s * 0.5;
    let cy = s * 0.5;
    c.soft_glow(cx, cy, s * 0.5, [1.0, 1.0, 1.0, 0.5], 2.8);
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 + 0.5 - cx) / (s * 0.5);
            let dy = (y as f32 + 0.5 - cy) / (s * 0.5);
            let core = (-(dx * dx + dy * dy) * 24.0).exp();
            let rays = ((dx.abs() * 14.0 + dy.abs() * 1.1).min(dy.abs() * 14.0 + dx.abs() * 1.1))
                * (-(dx * dx + dy * dy) * 4.0).exp();
            let a = (core * 0.9 + rays * 0.8).clamp(0.0, 1.0);
            if a > 0.002 {
                c.blend(x as i32, y as i32, [1.0, 1.0, 1.0, a]);
            }
        }
    }
    c
}

fn make_shard(size: u32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let cx = s * 0.5;
    let cy = s * 0.5;
    let pd = [
        (cx, cy - s * 0.48),
        (cx + s * 0.22, cy),
        (cx, cy + s * 0.48),
        (cx - s * 0.22, cy),
    ];
    for y in 0..size {
        for x in 0..size {
            let sd = poly_sdf(x as f32 + 0.5, y as f32 + 0.5, &pd);
            if sd < 0.5 {
                let cov = (0.5 - sd).clamp(0.0, 1.0);
                let t = (y as f32 / s).clamp(0.0, 1.0);
                let col = lerp3([1.0, 1.0, 1.0], [0.65, 0.8, 1.0], t);
                c.blend(x as i32, y as i32, [col[0], col[1], col[2], cov]);
            }
        }
    }
    c
}

fn make_ring(size: u32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let cx = s * 0.5;
    let cy = s * 0.5;
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 + 0.5 - cx) / (s * 0.5);
            let dy = (y as f32 + 0.5 - cy) / (s * 0.5);
            let r = (dx * dx + dy * dy).sqrt();
            let d = (r - 0.72).abs();
            let a = (1.0 - d * 14.0).clamp(0.0, 1.0) + (1.0 - d * 3.8).clamp(0.0, 1.0) * 0.20;
            if a > 0.0 && r < 0.95 {
                c.blend(x as i32, y as i32, [1.0, 0.96, 0.85, a.clamp(0.0, 1.0)]);
            }
        }
    }
    c
}

fn make_selection(size: u32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let cx = s * 0.5;
    let cy = s * 0.5;
    c.soft_glow(cx, cy, s * 0.5, [1.0, 0.82, 0.40, 0.22], 2.0);
    c.arc(
        cx,
        cy,
        s * 0.41,
        2.2,
        0.0,
        std::f32::consts::TAU,
        [1.0, 0.9, 0.62, 0.65],
    );
    c.arc(
        cx,
        cy,
        s * 0.36,
        1.4,
        0.15,
        std::f32::consts::TAU - 0.15,
        [1.0, 0.95, 0.8, 0.32],
    );
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::TAU / 8.0;
        let r = s * 0.415;
        let x = cx + a.cos() * r;
        let y = cy + a.sin() * r;
        c.diamond(x, y, 3.1, 6.2, [1.0, 0.93, 0.72, 0.95]);
    }
    c
}

fn make_hint(size: u32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let cx = s * 0.5;
    let cy = s * 0.5;
    c.soft_glow(cx, cy, s * 0.5, [0.45, 0.85, 1.0, 0.20], 2.2);
    c.arc(
        cx,
        cy,
        s * 0.40,
        2.0,
        0.0,
        std::f32::consts::TAU,
        [0.65, 0.92, 1.0, 0.55],
    );
    for k in 0..4 {
        let a = k as f32 * std::f32::consts::TAU / 4.0 + 0.78;
        c.diamond(
            cx + a.cos() * s * 0.4,
            cy + a.sin() * s * 0.4,
            2.5,
            7.0,
            [0.8, 0.97, 1.0, 0.9],
        );
    }
    c
}

fn make_background(w: u32, h: u32) -> Canvas {
    let mut c = Canvas::new(w, h);
    let cloud_center = (w as f32 * 0.29, h as f32 * 0.55);
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;
            let mut col = lerp3(
                [0.015, 0.025, 0.075],
                [0.055, 0.022, 0.105],
                smoothstep(0.0, 1.0, v),
            );
            col = lerp3(col, [0.02, 0.055, 0.10], smoothstep(0.55, 0.0, v) * 0.35);

            let n1 = fbm(u * 4.2 + 3.7, v * 3.0 - 1.4, 5, 11);
            let n2 = fbm(u * 2.2 - 5.1, v * 2.6 + 4.8, 4, 91);
            let cloud = smoothstep(0.48, 0.83, n1);
            col = add3(col, mul3([0.12, 0.045, 0.24], cloud * 0.55));
            let teal = smoothstep(0.55, 0.85, n2);
            col = add3(col, mul3([0.01, 0.12, 0.16], teal * 0.42));

            // Soft luminous area behind the board.
            let dx = (x as f32 - cloud_center.0) / (w as f32 * 0.47);
            let dy = (y as f32 - cloud_center.1) / (h as f32 * 0.55);
            let rad = (dx * dx + dy * dy).sqrt();
            let board_glow = (-rad * rad * 2.1).exp();
            col = add3(col, mul3([0.04, 0.09, 0.18], board_glow));

            // Warm halo behind the HUD.
            let hx = (x as f32 - w as f32 * 0.72) / (w as f32 * 0.36);
            let hy = (y as f32 - h as f32 * 0.48) / (h as f32 * 0.42);
            let hr = (hx * hx + hy * hy).sqrt();
            col = add3(
                col,
                mul3([0.10, 0.045, 0.055], (-hr * hr * 2.6).exp() * 0.35),
            );

            // Vignette.
            let dx = (u - 0.5) * 1.9;
            let dy = (v - 0.5) * 1.7;
            let vig = smoothstep(0.42, 1.18, (dx * dx + dy * dy).sqrt());
            col = mul3(col, 1.0 - 0.68 * vig);

            // Subtle dithering to avoid banding.
            let dither = (hash2(x, y, 7) - 0.5) * 0.008;
            col = add3(col, [dither; 3]);
            c.blend(x as i32, y as i32, [col[0], col[1], col[2], 1.0]);
        }
    }

    // Stars.
    let mut rng = crate::board::Rng::new(0xBEEF_CAFE);
    for _ in 0..520 {
        let x = rng.range(0.02, 0.98) * w as f32;
        let y = rng.range(0.02, 0.98) * h as f32;
        let r = rng.range(0.35, 1.9);
        let tint = if rng.chance(0.78) {
            [1.0, 0.94, 0.80]
        } else if rng.chance(0.5) {
            [0.65, 0.8, 1.0]
        } else {
            [1.0, 0.75, 0.9]
        };
        let a = rng.range(0.12, 0.8);
        c.soft_glow(x, y, r * 4.5, [tint[0], tint[1], tint[2], a * 0.26], 2.2);
        c.circle(x, y, r, [tint[0], tint[1], tint[2], a], 0.9);
        if rng.chance(0.08) {
            let len = r * rng.range(4.0, 9.0);
            c.line(
                x - len,
                y,
                x + len,
                y,
                0.6,
                [tint[0], tint[1], tint[2], a * 0.35],
            );
            c.line(
                x,
                y - len,
                x,
                y + len,
                0.6,
                [tint[0], tint[1], tint[2], a * 0.35],
            );
        }
    }

    // Whisper-faint orbital arcs behind the board.
    let cx = w as f32 * 0.31;
    let cy = h as f32 * 0.55;
    for r in [w as f32 * 0.33, w as f32 * 0.42] {
        c.arc(
            cx,
            cy,
            r,
            1.0,
            0.0,
            std::f32::consts::TAU,
            [0.95, 0.78, 0.45, 0.025],
        );
    }
    c
}

fn rounded_rect_sdf(px: f32, py: f32, w: f32, h: f32, r: f32) -> f32 {
    let qx = (px - w * 0.5).abs() - (w * 0.5 - r);
    let qy = (py - h * 0.5).abs() - (h * 0.5 - r);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r
}

fn make_frame(size: u32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let pad = 12.0;
    let w = s - pad * 2.0;
    let r = 38.0;
    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5 - pad;
            let py = y as f32 + 0.5 - pad;
            let sd = rounded_rect_sdf(px, py, w, w, r);
            if sd > 1.0 {
                continue;
            }
            let cov = (0.5 - sd).clamp(0.0, 1.0);
            let t = py / w;
            let mut col = lerp3([0.055, 0.07, 0.16], [0.018, 0.024, 0.07], t);
            let grain = (hash2(x / 3, y / 3, 5) - 0.5) * 0.012;
            col = add3(col, [grain; 3]);
            // Inner shadow around the play field.
            let inner = (px - 50.0).max(0.0)
                + (py - 50.0).max(0.0)
                + (w - 50.0 - px).max(0.0)
                + (w - 50.0 - py).max(0.0);
            if px > 40.0 && py > 40.0 && px < w - 40.0 && py < w - 40.0 {
                let edge_glow = smoothstep(70.0, 46.0, inner);
                col = add3(col, mul3([0.13, 0.22, 0.38], edge_glow * 0.10));
            }
            c.blend(x as i32, y as i32, [col[0], col[1], col[2], cov]);
        }
    }

    // Border bands.
    for y in 0..size {
        for x in 0..size {
            let px = x as f32 + 0.5 - pad;
            let py = y as f32 + 0.5 - pad;
            let sd = rounded_rect_sdf(px, py, w, w, r);
            let outer = (sd + 2.4).abs();
            let inner = (sd + 14.0).abs();
            if outer < 1.9 {
                let a = (1.0 - outer / 1.9).clamp(0.0, 1.0);
                let t = py / w;
                let gold = lerp3(GOLD_LIGHT, GOLD_DARK, smoothstep(0.0, 1.0, t) * 0.8);
                c.blend(x as i32, y as i32, [gold[0], gold[1], gold[2], a * 0.95]);
            }
            if inner < 0.8 {
                let a = (1.0 - inner / 0.8).clamp(0.0, 1.0);
                c.blend(x as i32, y as i32, [GOLD[0], GOLD[1], GOLD[2], a * 0.35]);
            }
        }
    }

    // Corner flourishes.
    let corners = [
        (pad + 34.0, pad + 34.0, 0.0),
        (pad + w - 34.0, pad + 34.0, std::f32::consts::FRAC_PI_2),
        (pad + w - 34.0, pad + w - 34.0, std::f32::consts::PI),
        (pad + 34.0, pad + w - 34.0, std::f32::consts::PI * 1.5),
    ];
    for (i, (cx, cy, base)) in corners.iter().enumerate() {
        let a = 24.0;
        let gold = [GOLD[0], GOLD[1], GOLD[2], 0.65];
        c.arc(
            *cx,
            *cy,
            a,
            1.3,
            *base,
            *base + std::f32::consts::FRAC_PI_2,
            gold,
        );
        c.arc(
            *cx,
            *cy,
            a - 6.0,
            1.0,
            *base + 0.2,
            *base + std::f32::consts::FRAC_PI_2 - 0.2,
            [GOLD_LIGHT[0], GOLD_LIGHT[1], GOLD_LIGHT[2], 0.25],
        );
        c.diamond(
            *cx,
            *cy,
            3.0,
            5.5,
            [GOLD_LIGHT[0], GOLD_LIGHT[1], GOLD_LIGHT[2], 0.9],
        );
        let _ = i;
    }
    // Top and bottom crests.
    c.diamond(s * 0.5, 24.0, 16.0, 10.0, [GOLD[0], GOLD[1], GOLD[2], 0.85]);
    c.diamond(s * 0.5, 35.0, 6.0, 5.0, [0.95, 0.2, 0.3, 0.95]);
    c.diamond(
        s * 0.5,
        s - 24.0,
        16.0,
        10.0,
        [GOLD[0], GOLD[1], GOLD[2], 0.85],
    );
    c.diamond(s * 0.5, s - 35.0, 6.0, 5.0, [0.2, 0.6, 1.0, 0.9]);
    c
}

fn make_floor(size: u32) -> Canvas {
    let mut c = Canvas::new(size, size);
    let s = size as f32;
    let pad = 16.0;
    let cell = 92.0;
    let well = 82.0;
    // Panel plate.
    for y in 0..size {
        for x in 0..size {
            let sd = rounded_rect_sdf(x as f32 + 0.5, y as f32 + 0.5, s, s, 26.0);
            if sd < 0.8 {
                let cov = (0.8 - sd).clamp(0.0, 1.0);
                let t = y as f32 / s;
                let col = lerp3([0.03, 0.04, 0.10], [0.015, 0.02, 0.055], t);
                c.blend(x as i32, y as i32, [col[0], col[1], col[2], cov * 0.96]);
            }
        }
    }
    // Wells.
    for row in 0..8 {
        for col in 0..8 {
            let x0 = pad + col as f32 * cell + (cell - well) * 0.5;
            let y0 = pad + row as f32 * cell + (cell - well) * 0.5;
            let sd0 = rounded_rect_sdf(0.0, 0.0, 1.0, 1.0, 0.3);
            let _ = sd0;
            for y in y0 as i32 - 1..(y0 + well) as i32 + 1 {
                for x in x0 as i32 - 1..(x0 + well) as i32 + 1 {
                    if x < 0 || y < 0 || x >= size as i32 || y >= size as i32 {
                        continue;
                    }
                    let lx = x as f32 + 0.5 - x0;
                    let ly = y as f32 + 0.5 - y0;
                    let sd = rounded_rect_sdf(lx, ly, well, well, 13.0);
                    if sd > 1.0 {
                        continue;
                    }
                    let cov = (0.5 - sd).clamp(0.0, 1.0);
                    let alt = ((row + col) % 2) as f32;
                    let mut colr = lerp3([0.012, 0.016, 0.045], [0.022, 0.028, 0.065], alt);
                    // Inner shadow at top, light at bottom.
                    let top = smoothstep(14.0, 0.0, ly);
                    let bottom = smoothstep(well - 13.0, well, ly);
                    colr = add3(colr, mul3([0.0, 0.0, 0.0], top * 0.6));
                    colr = add3(colr, mul3([0.15, 0.22, 0.40], bottom * 0.055));
                    c.blend(x, y, [colr[0], colr[1], colr[2], cov * 0.92]);
                    if sd > -1.6 {
                        c.blend(x, y, [GOLD[0], GOLD[1], GOLD[2], cov * 0.11]);
                    }
                }
            }
        }
    }
    // Border.
    for y in 0..size {
        for x in 0..size {
            let sd = rounded_rect_sdf(x as f32 + 0.5, y as f32 + 0.5, s, s, 26.0);
            let d = (sd + 1.5).abs();
            if d < 1.0 {
                c.blend(
                    x as i32,
                    y as i32,
                    [GOLD[0], GOLD[1], GOLD[2], (1.0 - d) * 0.30],
                );
            }
        }
    }
    c
}

fn panel_base<F: Fn(f32, f32) -> [f32; 4]>(
    w: u32,
    h: u32,
    radius: f32,
    fill: F,
    border: [f32; 4],
    glow: Option<([f32; 4], f32)>,
) -> Canvas {
    let mut c = Canvas::new(w, h);
    let ww = w as f32;
    let hh = h as f32;
    if let Some((gc, strength)) = glow {
        c.soft_glow(ww * 0.5, hh * 0.45, ww * 0.72, gc, strength);
    }
    for y in 0..h {
        for x in 0..w {
            let sd = rounded_rect_sdf(x as f32 + 0.5, y as f32 + 0.5, ww, hh, radius);
            if sd < 1.0 {
                let cov = (0.5 - sd).clamp(0.0, 1.0);
                let mut col = fill(x as f32 / ww, y as f32 / hh);
                let inner = (sd + 9.0).abs();
                if inner < 1.5 {
                    let rgb = lerp3(
                        [col[0], col[1], col[2]],
                        GOLD_LIGHT,
                        0.10 * (1.0 - inner / 1.5),
                    );
                    col[0] = rgb[0];
                    col[1] = rgb[1];
                    col[2] = rgb[2];
                }
                col[3] *= cov;
                c.blend(x as i32, y as i32, col);
            }
            let d = (sd + 2.0).abs();
            if d < 1.8 {
                let a = (1.0 - d / 1.8).clamp(0.0, 1.0);
                c.blend(
                    x as i32,
                    y as i32,
                    [border[0], border[1], border[2], border[3] * a],
                );
            }
        }
    }
    c
}

fn make_hud_panel() -> Canvas {
    let w = 560;
    let h = 800;
    let mut c = panel_base(
        w,
        h,
        30.0,
        |u, v| {
            let top = lerp3([0.075, 0.095, 0.20], [0.035, 0.045, 0.11], v);
            let sheen = smoothstep(0.3, 0.0, (u - 0.18).abs()) * 0.03 * (1.0 - v);
            [top[0] + sheen, top[1] + sheen, top[2] + sheen * 1.2, 0.92]
        },
        [GOLD[0], GOLD[1], GOLD[2], 0.72],
        Some(([0.10, 0.18, 0.36, 0.20], 2.0)),
    );
    // Ornaments.
    c.rect(
        w as f32 * 0.5 - 150.0,
        65.0,
        300.0,
        1.0,
        [GOLD[0], GOLD[1], GOLD[2], 0.20],
    );
    c.rect(
        w as f32 * 0.5 - 150.0,
        h as f32 - 54.0,
        300.0,
        1.0,
        [GOLD[0], GOLD[1], GOLD[2], 0.16],
    );
    c.diamond(
        w as f32 * 0.5,
        65.0,
        4.0,
        7.0,
        [GOLD_LIGHT[0], GOLD_LIGHT[1], GOLD_LIGHT[2], 0.8],
    );
    c.diamond(
        w as f32 * 0.5,
        h as f32 - 54.0,
        4.0,
        7.0,
        [GOLD_LIGHT[0], GOLD_LIGHT[1], GOLD_LIGHT[2], 0.6],
    );
    // Corner ticks.
    for &(x, y, sx, sy) in &[
        (34.0, 34.0, 1.0, 1.0),
        (w as f32 - 34.0, 34.0, -1.0, 1.0),
        (34.0, h as f32 - 34.0, 1.0, -1.0),
        (w as f32 - 34.0, h as f32 - 34.0, -1.0, -1.0),
    ] {
        c.line(
            x,
            y,
            x + 18.0 * sx,
            y,
            1.0,
            [GOLD[0], GOLD[1], GOLD[2], 0.4],
        );
        c.line(
            x,
            y,
            x,
            y + 18.0 * sy,
            1.0,
            [GOLD[0], GOLD[1], GOLD[2], 0.4],
        );
    }
    c
}

fn make_dialog(w: u32, h: u32) -> Canvas {
    let ww = w as f32;
    let hh = h as f32;
    let mut c = panel_base(
        w,
        h,
        30.0,
        |_u, v| {
            let col = lerp3([0.07, 0.09, 0.19], [0.022, 0.03, 0.075], v);
            [col[0], col[1], col[2], 0.97]
        },
        [GOLD[0], GOLD[1], GOLD[2], 0.8],
        Some(([0.10, 0.18, 0.34, 0.20], 2.0)),
    );
    c.arc(
        ww * 0.5,
        hh * 0.52,
        ww * 0.47,
        1.1,
        0.0,
        std::f32::consts::TAU,
        [GOLD[0], GOLD[1], GOLD[2], 0.10],
    );
    c.arc(
        ww * 0.5,
        hh * 0.52,
        ww * 0.44,
        1.0,
        0.0,
        std::f32::consts::TAU,
        [GOLD[0], GOLD[1], GOLD[2], 0.06],
    );
    c.rect(
        ww * 0.5 - 120.0,
        44.0,
        240.0,
        1.0,
        [GOLD[0], GOLD[1], GOLD[2], 0.25],
    );
    c.diamond(
        ww * 0.5,
        44.0,
        5.0,
        8.0,
        [GOLD_LIGHT[0], GOLD_LIGHT[1], GOLD_LIGHT[2], 0.9],
    );
    c.diamond(
        ww * 0.5,
        hh - 40.0,
        5.0,
        8.0,
        [GOLD_LIGHT[0], GOLD_LIGHT[1], GOLD_LIGHT[2], 0.7],
    );
    for &(x, y, sx, sy) in &[
        (26.0, 26.0, 1.0, 1.0),
        (ww - 26.0, 26.0, -1.0, 1.0),
        (26.0, hh - 26.0, 1.0, -1.0),
        (ww - 26.0, hh - 26.0, -1.0, -1.0),
    ] {
        c.line(
            x,
            y,
            x + 16.0 * sx,
            y,
            1.0,
            [GOLD[0], GOLD[1], GOLD[2], 0.5],
        );
        c.line(
            x,
            y,
            x,
            y + 16.0 * sy,
            1.0,
            [GOLD[0], GOLD[1], GOLD[2], 0.5],
        );
    }
    c
}

fn make_card(w: u32, h: u32, accent: [f32; 3]) -> Canvas {
    let ww = w as f32;
    let hh = h as f32;
    let mut c = panel_base(
        w,
        h,
        26.0,
        |_u, v| {
            let top = lerp3(
                [
                    0.075 + accent[0] * 0.06,
                    0.075 + accent[1] * 0.04,
                    0.16 + accent[2] * 0.05,
                ],
                [0.025, 0.03, 0.075],
                v,
            );
            [top[0], top[1], top[2], 0.94]
        },
        [accent[0], accent[1], accent[2], 0.55],
        Some(([accent[0], accent[1], accent[2], 0.12], 2.0)),
    );
    c.soft_glow(
        ww * 0.5,
        hh * 0.24,
        ww * 0.40,
        [accent[0], accent[1], accent[2], 0.16],
        2.2,
    );
    c.arc(
        ww * 0.5,
        hh * 0.30,
        ww * 0.28,
        1.2,
        std::f32::consts::PI,
        std::f32::consts::TAU,
        [accent[0], accent[1], accent[2], 0.28],
    );
    c.rect(
        ww * 0.5 - 80.0,
        46.0,
        160.0,
        1.0,
        [GOLD[0], GOLD[1], GOLD[2], 0.22],
    );
    c.rect(
        ww * 0.5 - 110.0,
        hh - 54.0,
        220.0,
        1.0,
        [GOLD[0], GOLD[1], GOLD[2], 0.18],
    );
    c.diamond(
        ww * 0.5,
        46.0,
        4.0,
        7.0,
        [GOLD_LIGHT[0], GOLD_LIGHT[1], GOLD_LIGHT[2], 0.8],
    );
    // Corner ticks.
    for &(x, y, sx, sy) in &[
        (24.0, 24.0, 1.0, 1.0),
        (ww - 24.0, 24.0, -1.0, 1.0),
        (24.0, hh - 24.0, 1.0, -1.0),
        (ww - 24.0, hh - 24.0, -1.0, -1.0),
    ] {
        c.line(
            x,
            y,
            x + 14.0 * sx,
            y,
            1.0,
            [GOLD[0], GOLD[1], GOLD[2], 0.4],
        );
        c.line(
            x,
            y,
            x,
            y + 14.0 * sy,
            1.0,
            [GOLD[0], GOLD[1], GOLD[2], 0.4],
        );
    }
    c
}

fn make_button(w: u32, h: u32, primary: bool) -> Canvas {
    let ww = w as f32;
    let hh = h as f32;
    let mut c = Canvas::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let sd = rounded_rect_sdf(x as f32 + 0.5, y as f32 + 0.5, ww, hh, 15.0);
            if sd < 1.0 {
                let cov = (0.5 - sd).clamp(0.0, 1.0);
                let t = y as f32 / hh;
                let col = if primary {
                    lerp3([0.85, 0.62, 0.24], [0.48, 0.30, 0.08], t)
                } else {
                    lerp3([0.12, 0.16, 0.30], [0.045, 0.06, 0.14], t)
                };
                let sheen = smoothstep(0.0, 0.55, 1.0 - t) * 0.12;
                c.blend(
                    x as i32,
                    y as i32,
                    [col[0] + sheen, col[1] + sheen, col[2] + sheen, cov * 0.94],
                );
            }
            let d = (sd + 1.6).abs();
            if d < 1.2 {
                let a = (1.0 - d / 1.2).clamp(0.0, 1.0);
                let gold = if primary {
                    [1.0, 0.94, 0.74]
                } else {
                    GOLD_LIGHT
                };
                c.blend(x as i32, y as i32, [gold[0], gold[1], gold[2], a * 0.75]);
            }
        }
    }
    c.rect(18.0, 2.0, ww - 36.0, 1.0, [1.0, 0.97, 0.86, 0.18]);
    c
}

fn make_pill(w: u32, h: u32) -> Canvas {
    let ww = w as f32;
    let hh = h as f32;
    let mut c = Canvas::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let sd = rounded_rect_sdf(x as f32 + 0.5, y as f32 + 0.5, ww, hh, hh * 0.5);
            if sd < 1.0 {
                let cov = (0.5 - sd).clamp(0.0, 1.0);
                c.blend(x as i32, y as i32, [0.03, 0.045, 0.105, cov * 0.9]);
            }
            let d = (sd + 1.2).abs();
            if d < 1.0 {
                c.blend(
                    x as i32,
                    y as i32,
                    [GOLD[0], GOLD[1], GOLD[2], (1.0 - d) * 0.45],
                );
            }
        }
    }
    c
}

fn make_toast(w: u32, h: u32) -> Canvas {
    let ww = w as f32;
    let hh = h as f32;
    let mut c = Canvas::new(w, h);
    c.soft_glow(ww * 0.5, hh * 0.5, ww * 0.6, [0.1, 0.25, 0.5, 0.12], 2.0);
    for y in 0..h {
        for x in 0..w {
            let sd = rounded_rect_sdf(x as f32 + 0.5, y as f32 + 0.5, ww, hh, 26.0);
            if sd < 1.0 {
                let cov = (0.5 - sd).clamp(0.0, 1.0);
                c.blend(x as i32, y as i32, [0.025, 0.04, 0.09, cov * 0.88]);
            }
            let d = (sd + 1.4).abs();
            if d < 1.1 {
                c.blend(
                    x as i32,
                    y as i32,
                    [GOLD[0], GOLD[1], GOLD[2], (1.0 - d) * 0.5],
                );
            }
        }
    }
    c
}

fn make_banner(w: u32, h: u32) -> Canvas {
    let mut c = Canvas::new(w, h);
    let ww = w as f32;
    let hh = h as f32;
    c.soft_glow(ww * 0.5, hh * 0.55, ww * 0.55, [1.0, 0.72, 0.26, 0.18], 2.0);
    // Main ribbon.
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / ww;
            let v = y as f32 / hh;
            let taper = (0.04 + 0.10 * smoothstep(0.0, 0.18, (u - 0.5).abs() * 2.0)).min(0.13);
            let in_ribbon = v > taper && v < 1.0 - taper;
            if in_ribbon {
                let edge = ((v - taper).min(1.0 - taper - v) / taper).clamp(0.0, 1.0);
                let col = lerp3([0.10, 0.08, 0.10], [0.035, 0.03, 0.05], v);
                let a = smoothstep(0.0, 0.18, edge);
                c.blend(x as i32, y as i32, [col[0], col[1], col[2], a * 0.94]);
            }
            let top = (v - taper).abs();
            let bottom = (v - (1.0 - taper)).abs();
            if top < 0.012 || bottom < 0.012 {
                let a = if top < 0.012 {
                    1.0 - top / 0.012
                } else {
                    1.0 - bottom / 0.012
                };
                c.blend(x as i32, y as i32, [GOLD[0], GOLD[1], GOLD[2], a * 0.75]);
            }
        }
    }
    // Chevron ends.
    for side in [0.0, 1.0] {
        let bx = if side == 0.0 { 0.0 } else { ww };
        let dir = if side == 0.0 { 1.0 } else { -1.0 };
        for k in 0..3 {
            let off = 16.0 + k as f32 * 10.0;
            c.line(
                bx + dir * off,
                hh * 0.5 - 22.0,
                bx + dir * (off + 20.0),
                hh * 0.5,
                2.0,
                [GOLD[0], GOLD[1], GOLD[2], 0.5],
            );
            c.line(
                bx + dir * (off + 20.0),
                hh * 0.5,
                bx + dir * off,
                hh * 0.5 + 22.0,
                2.0,
                [GOLD[0], GOLD[1], GOLD[2], 0.5],
            );
        }
    }
    c.diamond(
        ww * 0.5,
        hh * 0.5,
        10.0,
        18.0,
        [GOLD_LIGHT[0], GOLD_LIGHT[1], GOLD_LIGHT[2], 0.18],
    );
    c
}

fn make_ornament(w: u32, h: u32) -> Canvas {
    let mut c = Canvas::new(w, h);
    let ww = w as f32;
    let cy = h as f32 * 0.5;
    for k in 0..2 {
        let dir = if k == 0 { -1.0 } else { 1.0 };
        for i in 0..130 {
            let t = i as f32 / 130.0;
            let x = ww * 0.5 + dir * (34.0 + t * (ww * 0.5 - 40.0));
            let a = (1.0 - t).powf(1.6) * 0.55;
            let y = cy + (t * std::f32::consts::PI).sin() * 1.3;
            c.circle(x, y, 1.0, [GOLD[0], GOLD[1], GOLD[2], a], 1.0);
        }
        c.line(
            ww * 0.5 + dir * 30.0,
            cy,
            ww * 0.5 + dir * (ww * 0.5 - 34.0),
            cy,
            1.0,
            [GOLD[0], GOLD[1], GOLD[2], 0.22],
        );
    }
    c.diamond(
        ww * 0.5,
        cy,
        8.0,
        12.0,
        [GOLD_LIGHT[0], GOLD_LIGHT[1], GOLD_LIGHT[2], 0.95],
    );
    c.diamond(ww * 0.5, cy, 18.0, 3.0, [GOLD[0], GOLD[1], GOLD[2], 0.5]);
    c.diamond(
        ww * 0.5 - 38.0,
        cy,
        3.0,
        6.0,
        [GOLD[0], GOLD[1], GOLD[2], 0.8],
    );
    c.diamond(
        ww * 0.5 + 38.0,
        cy,
        3.0,
        6.0,
        [GOLD[0], GOLD[1], GOLD[2], 0.8],
    );
    c
}
