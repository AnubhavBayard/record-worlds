//! Draws one frame: the room, the spinning record, the world on top of it and the tonearm.
//!
//! A world is a cloud of small coloured points. Each frame turns the points with the record, finds
//! which ones are in shadow, and paints them at twice the final size with a depth check. The
//! result is halved, bright parts get a glow, and a grid of tiny characters is laid over it.

use crate::player::{tonearm, Dab, Part, Scene, ROWS};
use crate::world::{wave, Dot, Kind, World, RADIUS};

pub const W: usize = 405;
pub const H: usize = 290;
pub const SW: usize = W * 2;
pub const SH: usize = H * 2;

pub type V3 = [f32; 3];

/// Record radius and centre, in double-size pixels.
pub const R: f32 = 268.0;
pub const CX: f32 = 361.0;
pub const CY: f32 = 326.0;
/// The camera looks down at the record from about 33 degrees.
pub const SIN: f32 = 0.545;
pub const COS: f32 = 0.838;

/// Direction towards the light. It stays put while the world turns, so shadows sweep round.
pub const SUN: V3 = [-0.52, 0.74, 0.43];
const SUN_U: V3 = [0.637, 0.0, 0.771];
const SUN_V: V3 = [0.571, 0.675, -0.472];
const SHADOW: usize = 176;

/// 3x5 characters, one row per group of bits.
const GLYPHS: [u16; 16] = [
    0b111_101_101_101_111,
    0b010_110_010_010_111,
    0b111_001_010_010_010,
    0b000_010_111_010_000,
    0b101_010_111_010_101,
    0b000_111_000_111_000,
    0b001_001_010_100_100,
    0b001_010_100_010_001,
    0b100_010_001_010_100,
    0b110_100_100_100_110,
    0b011_001_001_001_011,
    0b011_010_110_010_011,
    0b110_010_011_010_110,
    0b101_111_101_111_101,
    0b011_110_010_011_110,
    0b101_001_010_100_101,
];

pub fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x = (x ^ (x >> 15)).wrapping_mul(0x85eb_ca6b);
    x = (x ^ (x >> 13)).wrapping_mul(0xc2b2_ae35);
    ((x ^ (x >> 16)) >> 8) as f32 / 16_777_216.0
}

pub fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let k = ((x - from) / (to - from)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

pub fn mix(a: V3, b: V3, k: f32) -> V3 {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn unit(a: V3) -> V3 {
    let l = dot(a, a).sqrt().max(1e-6);
    [a[0] / l, a[1] / l, a[2] / l]
}

/// Where a place shows up in the picture, and how near it is.
pub fn screen(p: V3) -> (f32, f32, f32) {
    (CX + p[0] * R, CY + (p[2] * SIN - p[1] * COS) * R, p[2] * COS + p[1] * SIN)
}

/// What changes from frame to frame.
pub struct Moment {
    /// Seconds of play, for everything that moves inside the world.
    pub time: f32,
    /// How far the record has turned, in radians.
    pub angle: f32,
    /// 0 is a bare record, 1 is a fully grown world.
    pub grown: f32,
    /// 0 is the tonearm at rest, 1 is the needle on the record.
    pub arm: f32,
}

pub struct Canvas {
    scene: Scene,
    /// The player and the room as lit by the lamp's present colour.
    back: Vec<V3>,
    /// Brightness of each pixel's place in its character, and the rounded corners.
    ink: Vec<(f32, f32, f32)>,
    color: Vec<V3>,
    depth: Vec<f32>,
    shadow: Vec<f32>,
    placed: Vec<(V3, V3, usize)>,
    dots: Vec<Dot>,
    /// The tonearm, and the position it was worked out for.
    dabs: Vec<Dab>,
    dabs_at: f32,
    half: Vec<V3>,
    lamp: V3,
    pub pixels: Vec<u8>,
}

impl Canvas {
    pub fn new() -> Self {
        Canvas {
            scene: Scene::new(),
            back: vec![[0.0; 3]; SW * SH],
            ink: ink(),
            color: vec![[0.0; 3]; SW * SH],
            depth: vec![0.0; SW * SH],
            shadow: vec![0.0; SHADOW * SHADOW],
            placed: Vec::new(),
            dots: Vec::new(),
            dabs: Vec::new(),
            dabs_at: -1.0,
            half: vec![[0.0; 3]; W * H],
            lamp: [0.0; 3],
            pixels: vec![0; W * H * 4],
        }
    }

    pub fn draw(&mut self, world: &World, now: &Moment) {
        let lamp = mix([1.0, 0.62, 0.28], world.lamp, now.grown);
        if lamp != self.lamp {
            self.lamp = lamp;
            for (out, (own, l)) in self.back.iter_mut().zip(self.scene.own.iter().zip(&self.scene.lamp)) {
                *out = [own[0] + l[0] * lamp[0], own[1] + l[1] * lamp[1], own[2] + l[2] * lamp[2]];
            }
        }
        self.color.copy_from_slice(&self.back);
        self.depth.fill(-9.0);
        self.draw_record(now);
        self.draw_world(world, now);
        self.draw_arm(now.arm);
        self.finish();
    }

    /// What turns with the record: the label, the vinyl's unevenness and the platter's dots.
    fn draw_record(&mut self, now: &Moment) {
        // A grown world hides the middle of the record.
        let hidden = if now.grown >= 1.0 { self.scene.turning.partition_point(|p| p.r < 0.70) } else { 0 };
        let (sin3, cos3) = (now.angle * 3.0).sin_cos();
        let rows = ROWS.map(|n| (now.angle * n).sin_cos());
        for p in &self.scene.turning[hidden..] {
            let c = &mut self.color[p.at];
            match p.part {
                // A pressing is never perfectly even: this faint patch shows that it turns.
                Part::Vinyl => {
                    let k = 1.0 + 0.16 * (p.wave.0 * cos3 - p.wave.1 * sin3);
                    *c = c.map(|v| v * k);
                }
                Part::Dots(row) => {
                    if p.wave.0 * rows[row].1 - p.wave.1 * rows[row].0 > 0.10 {
                        let own = [0.16 + 1.1 * p.red, 0.15 + 0.26 * p.red, 0.15 + 0.06 * p.red];
                        *c = std::array::from_fn(|k| c[k] * 0.8 + own[k] + 0.20 * self.lamp[k]);
                    }
                }
                Part::Label => {
                    let swirl = ((p.turn - now.angle) * 4.0 + p.r * 16.0).sin();
                    let paint = if p.r < 0.022 {
                        [1.3, 1.3, 1.35]
                    } else if p.r > 0.305 || (p.r - 0.10).abs() < 0.006 || swirl > 0.0 {
                        [0.86, 0.36, 0.10]
                    } else {
                        [0.96, 0.86, 0.70]
                    };
                    *c = std::array::from_fn(|k| c[k] * 0.5 + paint[k] * (0.42 + 0.30 * self.lamp[k]));
                }
            }
        }
    }

    fn draw_world(&mut self, world: &World, now: &Moment) {
        let (sin, cos) = now.angle.sin_cos();
        let turn = |p: V3| [p[0] * cos + p[2] * sin, p[1], p[2] * cos - p[0] * sin];
        let rise = |born: f32| {
            let k = ((now.grown * 1.35 - born) / 0.35).clamp(0.0, 1.0);
            1.0 - (1.0 - k).powi(3)
        };

        self.placed.clear();
        self.shadow.fill(-9.0);
        for (i, q) in world.points.iter().enumerate() {
            let up = rise(q.born);
            if up <= 0.0 {
                continue;
            }
            let (mut p, mut n) = (q.p, q.n);
            match q.kind {
                Kind::Sway => {
                    let s = (now.time * 1.6 + q.seed * 2.0 + p[0] * 5.0).sin() * 0.022 * p[1];
                    p[0] += s;
                    p[2] += s * 0.6;
                }
                Kind::Sea => {
                    let (y, slope_x, slope_z) = wave(p[0], p[2], now.time);
                    p[1] *= 1.0 + y / 0.12;
                    if n[1] > 0.5 {
                        n = unit([-slope_x, 1.0, -slope_z]);
                    }
                }
                _ => {}
            }
            p[1] *= up;
            let (p, n) = (turn(p), turn(n));
            if let Some(cell) = shadow_cell(p) {
                self.shadow[cell] = self.shadow[cell].max(dot(p, SUN));
            }
            self.placed.push((p, n, i));
        }

        let flash = if world.storm { lightning(now.time) } else { 0.0 };
        for k in 0..self.placed.len() {
            let (p, n, i) = self.placed[k];
            let q = &world.points[i];
            // The far side of a wall or a ball is always behind its near side.
            if q.kind != Kind::Sway && n[1] * SIN + n[2] * COS < -0.15 {
                continue;
            }
            let c = match q.kind {
                Kind::Glow => q.c,
                Kind::Lava => {
                    let k = 0.80 + 0.30 * (q.p[1] * 75.0 + now.time * 2.2 + q.seed * 1.6).sin();
                    [q.c[0] * k, q.c[1] * k, q.c[2] * k]
                }
                Kind::Flicker => {
                    // Windows go dark and light up again now and then.
                    let on = (now.time * 0.11 + q.seed * 7.0).sin() > -0.75;
                    if on { q.c } else { [q.c[0] * 0.1, q.c[1] * 0.1, q.c[2] * 0.12] }
                }
                _ => {
                    let lit = shadow_cell(p).is_none_or(|cell| self.shadow[cell] < dot(p, SUN) + 0.035);
                    let sun = if lit { dot(n, SUN).max(0.0) } else { 0.0 };
                    let mut base = q.c;
                    if q.kind == Kind::Water {
                        // Bent waves, or the sparkles would sit in a grid.
                        let (x, z) = (q.p[0], q.p[2]);
                        let bend = 2.2 * (x * 7.0 - z * 11.0 + now.time * 0.4).sin();
                        let s = (x * 34.0 + bend + now.time * 1.3).sin() * (z * 41.0 - bend * 1.4 - now.time * 1.7).sin();
                        base = mix(base, [0.62, 0.80, 0.88], smooth(0.55, 1.0, s) * 0.7 + 0.08);
                    } else if q.kind == Kind::Sea {
                        let crest = wave(q.p[0], q.p[2], now.time).0 + (q.seed - 0.5) * 0.02;
                        base = mix(base, [0.80, 0.90, 0.92], smooth(0.022, 0.05, crest) * 0.85);
                    }
                    let (a, s) = (world.ambient, world.sun);
                    [
                        base[0] * (a[0] + s[0] * sun + flash) + q.lit[0],
                        base[1] * (a[1] + s[1] * sun + flash) + q.lit[1],
                        base[2] * (a[2] + s[2] * sun + flash * 1.15) + q.lit[2],
                    ]
                }
            };
            self.splat(p, c, 4, 1.0);
            // The cut edge of the world is mirrored in the polished vinyl.
            if n[1] == 0.0 && q.p[0].hypot(q.p[2]) > RADIUS - 0.001 {
                self.mirror(p, c);
            }
        }

        self.dots.clear();
        (world.live)(now.time, &mut self.dots);
        let shown = smooth(0.75, 1.0, now.grown);
        for k in 0..self.dots.len() {
            let d = self.dots[k];
            if shown > 0.0 {
                self.splat(turn(d.p), d.c, d.size, d.alpha * shown);
            }
        }
    }

    fn draw_arm(&mut self, play: f32) {
        let mut dabs = std::mem::take(&mut self.dabs);
        if play != self.dabs_at {
            dabs.clear();
            tonearm(play, &mut dabs);
            self.dabs_at = play;
        }
        for d in &dabs {
            let c = std::array::from_fn(|k| d.own[k] + d.lamp[k] * self.lamp[k]);
            self.splat(d.p, c, d.size, if d.dark > 0.0 { d.dark } else { 1.0 });
        }
        self.dabs = dabs;
    }

    fn mirror(&mut self, p: V3, c: V3) {
        let on_record = p[0].hypot(p[2] + p[1] * COS / SIN);
        let k = 0.30 * (1.0 - p[1] / 0.17);
        if on_record > 0.985 || k <= 0.0 {
            return;
        }
        let (x, y, _) = screen([p[0], -p[1], p[2]]);
        for yy in y as usize - 1..y as usize + 2 {
            for at in yy * SW + x as usize - 2..yy * SW + x as usize + 2 {
                if self.depth[at] < -8.0 {
                    let b = self.back[at];
                    self.color[at] = [b[0] + c[0] * k, b[1] + c[1] * k, b[2] + c[2] * k];
                }
            }
        }
    }

    fn splat(&mut self, p: V3, c: V3, size: i32, alpha: f32) {
        let (x, y, d) = screen(p);
        let (x, y) = (x as i32 - size / 2, y as i32 - size / 2);
        let (left, right) = (x.max(0) as usize, (x + size).clamp(0, SW as i32) as usize);
        if left >= right {
            return;
        }
        for yy in y.max(0)..(y + size).min(SH as i32) {
            let row = yy as usize * SW;
            let depth = &mut self.depth[row + left..row + right];
            for (deep, color) in depth.iter_mut().zip(&mut self.color[row + left..row + right]) {
                if d < *deep {
                    continue;
                }
                if alpha >= 1.0 {
                    *deep = d;
                    *color = c;
                } else {
                    *color = mix(*color, c, alpha);
                }
            }
        }
    }

    fn finish(&mut self) {
        for y in 0..H {
            for x in 0..W {
                let a = y * 2 * SW + x * 2;
                let quad = [self.color[a], self.color[a + 1], self.color[a + SW], self.color[a + SW + 1]];
                self.half[y * W + x] =
                    std::array::from_fn(|k| (quad[0][k] + quad[1][k] + quad[2][k] + quad[3][k]) * 0.25);
            }
        }
        let glow = glow(&self.half);
        let rows = self.half.as_chunks::<W>().0.iter().zip(self.ink.as_chunks::<W>().0).zip(self.pixels.as_chunks_mut::<{ W * 4 }>().0);
        for (y, ((half, ink), pixels)) in rows.enumerate() {
            // The glow is five times smaller than the picture: blend between its cells.
            let (y0, ky) = (y.saturating_sub(2) / 5, (y.saturating_sub(2) % 5) as f32 * 0.2);
            let y1 = (y0 + 1).min(GH - 1);
            let line: [V3; GW] = std::array::from_fn(|i| mix(glow[y0 * GW + i], glow[y1 * GW + i], ky));
            for (x, ((c, (gain, lift, cover)), out)) in half.iter().zip(ink).zip(pixels.as_chunks_mut::<4>().0).enumerate() {
                let (x0, kx) = (x.saturating_sub(2) / 5, (x.saturating_sub(2) % 5) as f32 * 0.2);
                let g = mix(line[x0], line[(x0 + 1).min(GW - 1)], kx);
                for k in 0..3 {
                    let v = (c[k] + g[k] * 0.55) * gain + lift;
                    // Soft shoulder, so bright windows keep their colour.
                    let v = if v > 0.8 { 0.8 + (v - 0.8) / (1.0 + (v - 0.8) * 3.0) } else { v };
                    out[k] = (v.clamp(0.0, 1.0) * cover * 255.0) as u8;
                }
                out[3] = (cover * 255.0) as u8;
            }
        }
    }
}

fn shadow_cell(p: V3) -> Option<usize> {
    let u = ((dot(p, SUN_U) + 1.1) / 2.2 * SHADOW as f32) as i32;
    let v = ((dot(p, SUN_V) + 1.1) / 2.2 * SHADOW as f32) as i32;
    let inside = |k: i32| (0..SHADOW as i32).contains(&k);
    (inside(u) && inside(v)).then(|| v as usize * SHADOW + u as usize)
}

/// Two quick flickers, about every seven seconds.
fn lightning(t: f32) -> f32 {
    let s = t % 7.3;
    let pulse = |at: f32, len: f32| if s > at { (1.0 - (s - at) / len).max(0.0) } else { 0.0 };
    pulse(4.0, 0.12).max(pulse(4.2, 0.45)) * 1.1
}

/// Rounded corners.
fn corner(x: usize, y: usize) -> f32 {
    const ROUND: f32 = 12.0;
    let away = |v: usize, size: usize| {
        let v = v as f32 + 0.5;
        (ROUND - v).max(v - (size as f32 - ROUND)).max(0.0)
    };
    (ROUND + 0.5 - away(x, W).hypot(away(y, H))).clamp(0.0, 1.0)
}

/// For every pixel: how much its character brightens it, what it adds, and the corner's cover.
fn ink() -> Vec<(f32, f32, f32)> {
    let mut all = Vec::with_capacity(W * H);
    for y in 0..H {
        for x in 0..W {
            let (gx, gy) = (x % 4, y % 6);
            let glyph = GLYPHS[(hash((y / 6 * 1000 + x / 4) as u32) * 16.0) as usize];
            let ink = gx < 3 && gy < 5 && glyph >> (14 - gy * 3 - gx) & 1 == 1;
            all.push(if ink { (1.20, 0.018, corner(x, y)) } else { (0.84, 0.0, corner(x, y)) });
        }
    }
    all
}

const GW: usize = W / 5;
const GH: usize = H / 5;

/// Bright parts, shrunk and blurred.
fn glow(img: &[V3]) -> Vec<V3> {
    let mut small = vec![[0.0f32; 3]; GW * GH];
    for y in 0..H {
        for x in 0..W {
            let c = img[y * W + x];
            let peak = c[0].max(c[1]).max(c[2]);
            let k = smooth(0.72, 1.15, peak) / 25.0;
            for (s, v) in small[y / 5 * GW + x / 5].iter_mut().zip(c) {
                *s += v * k;
            }
        }
    }
    for (step, len) in [(1, GW), (GW, GH), (1, GW), (GW, GH)] {
        let from = small.clone();
        for (i, out) in small.iter_mut().enumerate() {
            let place = i / step % len;
            let mut sum = [0.0; 3];
            for (d, weight) in [(-2i32, 0.12), (-1, 0.23), (0, 0.30), (1, 0.23), (2, 0.12)] {
                let q = (place as i32 + d).clamp(0, len as i32 - 1) as usize;
                let c = from[i + q * step - place * step];
                for k in 0..3 {
                    sum[k] += c[k] * weight;
                }
            }
            *out = sum;
        }
    }
    small
}
