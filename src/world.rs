//! The worlds that grow on the record. Each is built once as a cloud of points; `live` adds what
//! moves on its own (fish, cars, rain) every frame. To add a world: write a function that returns a
//! `World` and put it in `ALL`.
//!
//! Units: the record has radius 1. x is right, y is up, z is towards you.

use crate::draw::{hash, mix, smooth, unit, V3};
use std::f32::consts::{PI, TAU};

mod scenes;
use scenes::*;

pub const ALL: [fn() -> World; 14] = [
    garden, village, city, lighthouse, moon, desert, volcano, reef, fair, temple, tulips, camp, castle, concert,
];

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Still,
    Sway,
    Water,
    Sea,
    Glow,
    /// Glows and flows downhill.
    Lava,
    /// A window that is sometimes dark.
    Flicker,
}

pub struct Point {
    pub p: V3,
    pub n: V3,
    pub c: V3,
    /// Light that lamps in the world throw on this point.
    pub lit: V3,
    /// When it appears while the world grows, 0 to 1.
    pub born: f32,
    pub seed: f32,
    pub kind: Kind,
}

#[derive(Clone, Copy)]
pub struct Dot {
    pub p: V3,
    pub c: V3,
    pub size: i32,
    pub alpha: f32,
}

pub struct World {
    pub points: Vec<Point>,
    pub ambient: V3,
    pub sun: V3,
    pub lamp: V3,
    pub storm: bool,
    pub live: fn(f32, &mut Vec<Dot>),
}

/// The world stops short of the record's edge, so the vinyl stays visible around it.
pub const RADIUS: f32 = 0.80;
/// Distance between points.
const STEP: f32 = 1.0 / 105.0;

#[derive(Default)]
struct Build {
    points: Vec<Point>,
    lamps: Vec<(V3, V3)>,
}

fn noise(x: f32, z: f32) -> f32 {
    ((x * 7.0 + 1.0).sin() * (z * 6.0 + 2.0).sin() + 0.5 * (x * 17.0).sin() * (z * 15.0 + 1.0).sin()) / 1.5
}

fn shade(c: V3, k: f32) -> V3 {
    [c[0] * k, c[1] * k, c[2] * k]
}

impl Build {
    fn add(&mut self, p: V3, n: V3, c: V3, kind: Kind) {
        let seed = hash(self.points.len() as u32);
        let born = 0.70 * p[0].hypot(p[2]) / RADIUS + 0.45 * p[1];
        // A little unevenness keeps large areas from looking flat.
        let c = if matches!(kind, Kind::Glow | Kind::Flicker | Kind::Lava) { c } else { shade(c, 0.88 + 0.24 * seed) };
        self.points.push(Point { p, n, c, lit: [0.0; 3], born: born.min(1.0), seed, kind });
    }

    fn glow(&mut self, p: V3, c: V3) {
        self.lamps.push((p, c));
    }

    fn ground(&mut self, soil: V3, f: impl Fn(f32, f32) -> (f32, V3, Kind)) {
        let n = (RADIUS / STEP) as i32;
        for i in -n..=n {
            for j in -n..=n {
                let (x, z) = (i as f32 * STEP, j as f32 * STEP);
                if x.hypot(z) > RADIUS {
                    continue;
                }
                let (y, c, kind) = f(x, z);
                let (dx, dz) = (f(x + 0.01, z).0 - y, f(x, z + 0.01).0 - y);
                self.add([x, y, z], unit([-dx / 0.01, 1.0, -dz / 0.01]), c, kind);
            }
        }
        // The cut edge, like a slice of earth.
        let around = (TAU * RADIUS / STEP) as i32;
        for i in 0..around {
            let (s, c) = (i as f32 / around as f32 * TAU).sin_cos();
            let (x, z) = (c * RADIUS, s * RADIUS);
            let (top, color, kind) = f(x, z);
            let mut y = 0.0;
            while y < top {
                let wet = kind == Kind::Sea;
                let k = if (y / top * 3.0).fract() < 0.3 { 0.75 } else { 1.0 };
                let color = if wet { shade(color, 0.5 + 0.5 * y / top) } else { shade(soil, k) };
                self.add([x, y, z], [c, 0.0, s], color, if wet { kind } else { Kind::Still });
                y += STEP * 0.8;
            }
        }
    }

    fn blob(&mut self, at: V3, r: f32, c: V3, kind: Kind) {
        let n = (4.0 * PI * r * r / (STEP * STEP) * 1.1) as i32;
        for i in 0..n {
            let y = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
            let (s, co) = (i as f32 * 2.399_963).sin_cos();
            let q = (1.0 - y * y).sqrt();
            let dir = [q * co, y, q * s];
            let bump = r * (0.78 + 0.30 * hash(i as u32 + (at[0] * 977.0) as i32 as u32));
            let p = [at[0] + dir[0] * bump, at[1] + dir[1] * bump * 0.85, at[2] + dir[2] * bump];
            self.add(p, dir, mix(shade(c, 0.72), c, y * 0.5 + 0.5), kind);
        }
    }

    /// A tube from radius `r0` at the bottom to `r1` at the top. The colour gets (turn, height).
    fn tube(&mut self, at: V3, (r0, r1): (f32, f32), h: f32, c: impl Fn(f32, f32) -> (V3, Kind)) {
        let rows = (h / (STEP * 0.8)).ceil().max(1.0) as i32;
        for j in 0..=rows {
            let v = j as f32 / rows as f32;
            let r = r0 + (r1 - r0) * v;
            let around = ((TAU * r / (STEP * 0.9)) as i32).max(3);
            for i in 0..around {
                let u = i as f32 / around as f32;
                let (s, co) = (u * TAU).sin_cos();
                let (color, kind) = c(u, v);
                let n = unit([co, (r0 - r1) / h, s]);
                self.add([at[0] + co * r, at[1] + h * v, at[2] + s * r], n, color, kind);
            }
        }
    }

    /// Four walls and a flat top. The colour gets (side 0 to 4, across, up); side 4 is the top.
    fn block(&mut self, at: V3, (w, h, d): (f32, f32, f32), rot: f32, c: impl Fn(u32, f32, f32) -> (V3, Kind)) {
        let (s, co) = rot.sin_cos();
        let turn = |x: f32, z: f32| (x * co + z * s, z * co - x * s);
        let steps = |len: f32| (len / (STEP * 0.9)).ceil().max(1.0) as i32;
        for side in 0..4u32 {
            let len = if side % 2 == 0 { w } else { d };
            for i in 0..=steps(len) {
                for j in 0..=steps(h) {
                    let (u, v) = (i as f32 / steps(len) as f32, j as f32 / steps(h) as f32);
                    let a = (u - 0.5) * len;
                    let (x, z, nx, nz) = match side {
                        0 => (a, d / 2.0, 0.0, 1.0),
                        1 => (w / 2.0, a, 1.0, 0.0),
                        2 => (a, -d / 2.0, 0.0, -1.0),
                        _ => (-w / 2.0, a, -1.0, 0.0),
                    };
                    let ((x, z), (nx, nz)) = (turn(x, z), turn(nx, nz));
                    let (color, kind) = c(side, u, v);
                    self.add([at[0] + x, at[1] + v * h, at[2] + z], [nx, 0.0, nz], color, kind);
                }
            }
        }
        for i in 0..=steps(w) {
            for j in 0..=steps(d) {
                let (u, v) = (i as f32 / steps(w) as f32, j as f32 / steps(d) as f32);
                let (x, z) = turn((u - 0.5) * w, (v - 0.5) * d);
                let (color, kind) = c(4, u, v);
                self.add([at[0] + x, at[1] + h, at[2] + z], [0.0, 1.0, 0.0], color, kind);
            }
        }
    }

    /// Two slopes meeting in a ridge, with the triangles under them filled in.
    fn roof(&mut self, at: V3, (w, h, d): (f32, f32, f32), rot: f32, c: V3, under: V3) {
        let (s, co) = rot.sin_cos();
        let turn = |x: f32, y: f32, z: f32| [x * co + z * s, y, z * co - x * s];
        let slope = (h * h + d * d / 4.0).sqrt();
        let (across, up) = ((w / (STEP * 0.9)).ceil() as i32, (slope / (STEP * 0.8)).ceil() as i32);
        for side in [-1.0, 1.0] {
            for j in 0..=up {
                let v = j as f32 / up as f32;
                let z = side * d / 2.0 * (1.0 - v);
                for i in 0..=across {
                    let p = turn((i as f32 / across as f32 - 0.5) * w, v * h, z);
                    let n = unit(turn(0.0, d / 2.0, side * h));
                    self.add([at[0] + p[0], at[1] + p[1], at[2] + p[2]], n, c, Kind::Still);
                }
                let mut fill = -z.abs();
                while fill < z.abs() {
                    let p = turn(side * w * 0.44, v * h - 0.004, fill);
                    let n = turn(side, 0.0, 0.0);
                    self.add([at[0] + p[0], at[1] + p[1], at[2] + p[2]], n, under, Kind::Still);
                    fill += STEP;
                }
            }
        }
    }

    fn tree(&mut self, at: V3, h: f32, leaves: V3) {
        self.tube(at, (h * 0.075, h * 0.04), h * 0.6, |_, _| ([0.30, 0.19, 0.12], Kind::Still));
        let k = hash((at[0] * 991.0 + at[2] * 577.0) as i32 as u32) * TAU;
        for i in 0..5 {
            let (s, c) = (k + i as f32 * 1.257).sin_cos();
            let p = [at[0] + c * h * 0.24, at[1] + h * (0.62 + 0.09 * (i % 2) as f32), at[2] + s * h * 0.24];
            self.blob(p, h * 0.24, leaves, Kind::Sway);
        }
        self.blob([at[0], at[1] + h * 0.88, at[2]], h * 0.25, shade(leaves, 1.12), Kind::Sway);
    }

    fn fir(&mut self, at: V3, h: f32, c: V3, tip: V3) {
        self.tube(at, (h * 0.05, h * 0.05), h * 0.2, |_, _| ([0.22, 0.14, 0.10], Kind::Still));
        for i in 0..3 {
            let k = i as f32;
            let base = [at[0], at[1] + h * (0.14 + 0.25 * k), at[2]];
            self.tube(base, (h * (0.29 - 0.07 * k), 0.0), h * 0.40, |u, v| {
                let jag = hash((u * 60.0) as u32 + i * 100);
                (mix(c, tip, smooth(0.15, 0.7, v * 0.6 + jag * 0.5)), Kind::Still)
            });
        }
    }

    fn done(mut self, ambient: V3, sun: V3, lamp: V3, live: fn(f32, &mut Vec<Dot>)) -> World {
        for q in &mut self.points {
            for (at, c) in &self.lamps {
                let to = [at[0] - q.p[0], at[1] - q.p[1], at[2] - q.p[2]];
                let far = to[0] * to[0] + to[1] * to[1] + to[2] * to[2];
                if far > 0.16 {
                    continue;
                }
                let u = unit(to);
                let facing = (u[0] * q.n[0] + u[1] * q.n[1] + u[2] * q.n[2]).max(0.0) * 0.8 + 0.2;
                let k = facing * (1.0 - far / 0.16) / (1.0 + far * 160.0);
                for i in 0..3 {
                    q.lit[i] += c[i] * k * (q.c[i] * 0.8 + 0.2);
                }
            }
        }
        World { points: self.points, ambient, sun, lamp, storm: false, live }
    }
}

/// Something that falls and starts again at the top, spread evenly over the world.
fn falling(i: u32, t: f32, speed: f32, top: f32) -> V3 {
    let (s, c) = (hash(i * 3 + 1) * TAU).sin_cos();
    let r = hash(i * 3 + 2).sqrt() * RADIUS * 0.97;
    let y = top * (1.0 - (t * speed + hash(i * 3)).fract());
    [c * r, y, s * r]
}

fn rain(t: f32, out: &mut Vec<Dot>, floor: f32, c: V3) {
    for i in 0..150 {
        let p = falling(i, t, 1.5 + hash(i + 900) * 0.5, 0.85);
        for k in 0..6 {
            let y = p[1] + k as f32 * 0.009;
            if y > floor {
                out.push(Dot { p: [p[0], y, p[2]], c, size: 2, alpha: 0.34 });
            }
        }
    }
}

// ---- 1. A garden in autumn: a koi pond, maples, a red bridge and a tea house. ----

/// Below zero is water.
fn pond(x: f32, z: f32) -> f32 {
    let a = ((x + 0.26) / 1.15).hypot(z - 0.10) - 0.25;
    let b = (x - 0.20).hypot((z - 0.24) / 0.85) - 0.24;
    let k = (0.5 + 0.5 * (b - a) / 0.10).clamp(0.0, 1.0);
    b + (a - b) * k - 0.10 * k * (1.0 - k)
}

fn garden_floor(x: f32, z: f32) -> f32 {
    let land = 0.085 + 0.018 * noise(x, z) + 0.13 * smooth(-0.15, -0.70, z);
    0.055 + (land - 0.055) * smooth(-0.005, 0.07, pond(x, z))
}

fn garden() -> World {
    let mut b = Build::default();
    b.ground([0.36, 0.24, 0.16], |x, z| {
        let edge = pond(x, z);
        let y = garden_floor(x, z);
        if edge < 0.0 {
            return (0.055, mix([0.10, 0.34, 0.38], [0.05, 0.17, 0.24], smooth(0.0, -0.14, edge)), Kind::Water);
        }
        let spot = hash((x * 105.0) as i32 as u32 ^ ((z * 105.0) as i32 as u32) << 9);
        if edge < 0.028 {
            return (y + 0.012 + 0.012 * noise(x * 6.0, z * 6.0).abs(), [0.50, 0.48, 0.45], Kind::Still);
        }
        let moss = mix([0.34, 0.42, 0.15], [0.52, 0.47, 0.17], noise(x * 1.7, z * 1.3) * 0.5 + 0.5);
        // Fallen leaves, thickest at the back where the maples stand.
        let fallen = spot > 0.90 - 0.12 * smooth(0.2, -0.5, z);
        (y, if fallen { mix([0.86, 0.33, 0.10], [0.92, 0.62, 0.18], (spot * 97.0).fract()) } else { moss }, Kind::Still)
    });

    let (orange, red, amber) = ([0.93, 0.42, 0.11], [0.80, 0.19, 0.11], [0.97, 0.66, 0.19]);
    for (x, z, h, c) in [
        (-0.50, -0.34, 0.40, orange),
        (-0.14, -0.62, 0.34, red),
        (0.56, -0.28, 0.42, amber),
        (0.64, 0.16, 0.27, red),
        (-0.68, 0.10, 0.25, amber),
        (0.36, 0.62, 0.20, orange),
    ] {
        b.tree([x, garden_floor(x, z), z], h, c);
    }

    // Tea house with paper walls that glow.
    let (x, z) = (0.20, -0.44);
    let y = garden_floor(x, z);
    b.block([x, y, z], (0.27, 0.02, 0.21), 0.25, |_, _, _| ([0.35, 0.22, 0.14], Kind::Still));
    b.block([x, y + 0.02, z], (0.22, 0.12, 0.16), 0.25, |side, u, v| {
        let beam = (u * 4.0).fract() < 0.14 || (v * 2.0).fract() < 0.12;
        match (side, beam) {
            (4, _) | (_, true) => ([0.25, 0.14, 0.09], Kind::Still),
            _ => ([1.0, 0.74, 0.38], Kind::Glow),
        }
    });
    b.roof([x, y + 0.135, z], (0.32, 0.10, 0.27), 0.25, [0.20, 0.21, 0.25], [0.30, 0.18, 0.12]);
    b.glow([x + 0.03, y + 0.08, z + 0.14], [0.9, 0.55, 0.22]);

    // Bridge over the narrow part of the pond.
    for i in 0..=70 {
        let s = i as f32 / 70.0;
        let (x, z) = (-0.03 + 0.04 * s, -0.10 + 0.52 * s);
        let y = 0.085 + 0.11 * (s * PI).sin();
        for j in -6..=6 {
            let k = if i % 5 == 0 { 0.7 } else { 1.0 };
            b.add([x + j as f32 * STEP * 0.8, y, z], [0.0, 1.0, 0.0], shade([0.62, 0.30, 0.17], k), Kind::Still);
        }
        for side in [-0.052f32, 0.052] {
            let post = i % 10 == 0;
            for k in 0..8 {
                if post || k >= 6 {
                    let n = [0.0, 1.0, 0.0]; // seen from both sides
                    b.add([x + side, y + k as f32 * STEP * 0.8, z], n, [0.84, 0.17, 0.10], Kind::Still);
                }
            }
        }
    }

    for (x, z) in [(-0.17, 0.44), (0.46, 0.04), (-0.44, -0.12)] {
        let y = garden_floor(x, z);
        b.tube([x, y, z], (0.014, 0.012), 0.06, |_, _| ([0.55, 0.53, 0.50], Kind::Still));
        b.block([x, y + 0.06, z], (0.034, 0.034, 0.034), 0.4, |_, _, _| ([1.0, 0.72, 0.32], Kind::Glow));
        b.tube([x, y + 0.095, z], (0.040, 0.004), 0.028, |_, _| ([0.50, 0.48, 0.46], Kind::Still));
        b.glow([x, y + 0.08, z], [0.85, 0.48, 0.16]);
    }
    b.done([0.42, 0.40, 0.44], [0.80, 0.66, 0.48], [1.0, 0.60, 0.25], |t, out| {
        for i in 0..7u32 {
            // Each fish swims its own loop in one half of the pond.
            let side = if i % 2 == 0 { (-0.26, 0.10, 0.19) } else { (0.20, 0.24, 0.16) };
            let (speed, size) = (0.28 + hash(i) * 0.2, 0.55 + 0.4 * hash(i + 20));
            let way = if i % 3 == 0 { -1.0 } else { 1.0 };
            for k in 0..12 {
                let a = (t * speed + hash(i + 50) * TAU) - k as f32 * 0.036 / size;
                let wag = (t * 6.0 - k as f32 * 0.5 + i as f32).sin() * 0.0010 * k as f32;
                let r = side.2 * size + wag;
                let p = [side.0 + (a * way).cos() * r * 1.1, 0.062, side.1 + (a * way).sin() * r * 0.85];
                let patch = hash(i * 31 + k / 3) > 0.45;
                let c = match (i % 3, patch) {
                    (_, false) => [0.97, 0.94, 0.88],
                    (0, _) => [0.96, 0.40, 0.10],
                    (1, _) => [0.88, 0.18, 0.10],
                    _ => [0.98, 0.66, 0.20],
                };
                out.push(Dot { p, c, size: [7, 9, 10, 10, 9, 8, 7, 6, 5, 4, 6, 6][k as usize], alpha: 1.0 });
            }
        }
        for i in 0..46 {
            let mut p = falling(i, t, 0.075 + hash(i + 300) * 0.04, 0.55);
            p[0] += (t * 1.3 + i as f32).sin() * 0.045;
            p[2] += (t * 1.1 + i as f32 * 2.0).cos() * 0.035;
            if p[1] > garden_floor(p[0], p[2]) {
                let c = mix([0.86, 0.24, 0.09], [0.98, 0.66, 0.20], hash(i + 70));
                out.push(Dot { p, c, size: 5, alpha: 1.0 });
            }
        }
    })
}

// ---- 2. A village in the snow, with a small train running round it. ----

const TRACK: f32 = 0.70;

fn snow_floor(x: f32, z: f32) -> f32 {
    let r = x.hypot(z);
    let hill = 0.10 * smooth(0.55, 0.0, (x + 0.15).hypot(z + 0.28));
    0.07 + hill + 0.015 * noise(x, z) * smooth(TRACK + 0.02, TRACK - 0.12, r)
}

fn village() -> World {
    let mut b = Build::default();
    let snow = [0.84, 0.89, 0.98];
    b.ground([0.42, 0.38, 0.40], |x, z| {
        let (r, turn) = (x.hypot(z), z.atan2(x));
        let y = snow_floor(x, z);
        let off = (r - TRACK).abs();
        if off < 0.034 {
            let rail = (off - 0.020).abs() < 0.005;
            let tie = (turn * 46.0).sin() > 0.1;
            let c = if rail { [0.42, 0.40, 0.42] } else if tie { [0.33, 0.24, 0.20] } else { [0.72, 0.76, 0.84] };
            return (y, c, Kind::Still);
        }
        let ice = ((x - 0.34) / 1.2).hypot(z - 0.32) - 0.16;
        if ice < 0.0 {
            let crack = noise(x * 5.0, z * 5.0).abs() < 0.03;
            return (0.066, if crack { [0.80, 0.90, 0.97] } else { [0.46, 0.64, 0.78] }, Kind::Still);
        }
        let path = (z - 0.10 - 0.16 * (x * 5.0).sin()).abs() < 0.022 && r < 0.6;
        (y, if path { [0.66, 0.64, 0.68] } else { snow }, Kind::Still)
    });

    let walls = [[0.62, 0.36, 0.24], [0.72, 0.60, 0.44], [0.48, 0.30, 0.24], [0.66, 0.46, 0.32]];
    for (i, (x, z, rot)) in [
        (-0.46, 0.06, 0.5), (-0.28, 0.30, -0.3), (-0.02, 0.36, 0.2), (0.12, 0.00, -0.5), (0.42, -0.04, 0.8),
        (-0.52, -0.22, 1.2), (0.28, -0.34, 0.3), (-0.02, 0.56, -0.1), (-0.24, 0.02, 0.1),
    ]
    .into_iter()
    .enumerate()
    {
        let y = snow_floor(x, z) - 0.01;
        let (w, h, d) = (0.13 + 0.03 * hash(i as u32), 0.075, 0.095);
        let wall = walls[i % 4];
        b.block([x, y, z], (w, h, d), rot, |side, u, v| {
            let pane = (0.35..0.8).contains(&v) && ((u * 3.0).fract() - 0.5).abs() < 0.24;
            if side < 4 && pane { ([1.0, 0.72, 0.32], Kind::Flicker) } else { (wall, Kind::Still) }
        });
        b.roof([x, y + h, z], (w + 0.03, 0.065, d + 0.035), rot, [0.90, 0.94, 1.0], wall);
        b.block([x + 0.02, y + h + 0.02, z - 0.012], (0.02, 0.065, 0.02), rot, |_, _, _| ([0.40, 0.27, 0.23], Kind::Still));
        let (s, c) = rot.sin_cos();
        b.glow([x + s * 0.085, y + 0.05, z + c * 0.085], [0.62, 0.36, 0.12]);
    }

    // Church on the hill.
    let (x, z) = (-0.15, -0.28);
    let y = snow_floor(x, z) - 0.01;
    let stone = |side: u32, u: f32, v: f32| {
        let pane = side < 4 && (u - 0.5).abs() < 0.13 && (0.40..0.75).contains(&v);
        if pane { ([1.0, 0.76, 0.40], Kind::Glow) } else { ([0.70, 0.67, 0.68], Kind::Still) }
    };
    b.block([x + 0.09, y, z], (0.17, 0.10, 0.11), 0.0, stone);
    b.roof([x + 0.09, y + 0.10, z], (0.18, 0.08, 0.14), 0.0, [0.90, 0.94, 1.0], [0.70, 0.67, 0.68]);
    b.block([x - 0.02, y, z], (0.085, 0.22, 0.085), 0.0, stone);
    b.tube([x - 0.02, y + 0.22, z], (0.062, 0.0), 0.17, |_, v| (mix([0.88, 0.92, 1.0], [0.30, 0.36, 0.48], smooth(0.2, 0.6, v)), Kind::Still));
    b.glow([x + 0.02, y + 0.09, z + 0.11], [0.6, 0.38, 0.14]);

    for i in 0..60u32 {
        let (s, c) = (hash(i + 400) * TAU).sin_cos();
        let r = 0.25 + 0.38 * hash(i + 500);
        let (x, z) = (c * r, s * r);
        let clear = b.points.iter().all(|q| q.p[1] < 0.2 || (q.p[0] - x).hypot(q.p[2] - z) > 0.06);
        let on_ice = ((x - 0.34) / 1.2).hypot(z - 0.32) < 0.20;
        let home = b.lamps.iter().any(|(p, _)| (p[0] - x).hypot(p[2] - z) < 0.12);
        if clear && !on_ice && !home {
            let h = 0.10 + 0.09 * hash(i + 600);
            b.fir([x, snow_floor(x, z) - 0.005, z], h, [0.13, 0.27, 0.22], [0.88, 0.93, 1.0]);
        }
    }
    b.done([0.29, 0.35, 0.49], [0.50, 0.53, 0.63], [0.52, 0.70, 1.0], |t, out| {
        for i in 0..190 {
            let mut p = falling(i, t, 0.09 + hash(i + 300) * 0.07, 0.80);
            p[0] += (t * 0.8 + i as f32).sin() * 0.03;
            if p[1] > snow_floor(p[0], p[2]) {
                out.push(Dot { p, c: [0.95, 0.97, 1.0], size: 3, alpha: 0.9 });
            }
        }
        let front = t * 0.30;
        let y = 0.075;
        for car in 0..4 {
            let c = [[0.16, 0.17, 0.20], [0.74, 0.17, 0.12], [0.18, 0.42, 0.34], [0.74, 0.17, 0.12]][car];
            for i in 0..13 {
                let a = front - car as f32 * 0.165 - i as f32 * 0.0105;
                for level in 0..9 {
                    for side in [-0.022, -0.011, 0.0, 0.011, 0.022] {
                        let cab = car > 0 || i > 8;
                        if level > 5 && !cab {
                            continue;
                        }
                        let window = level == 5 && cab && i % 4 != 0;
                        let color = if window { [1.0, 0.80, 0.42] } else if level > 7 { [0.86, 0.90, 0.97] } else { c };
                        let r = TRACK + side;
                        out.push(Dot { p: [a.cos() * r, y + level as f32 * 0.0085, a.sin() * r], c: color, size: 4, alpha: 1.0 });
                    }
                }
            }
        }
        let head = front + 0.012;
        out.push(Dot { p: [head.cos() * TRACK, y + 0.035, head.sin() * TRACK], c: [1.3, 1.1, 0.7], size: 7, alpha: 1.0 });
        // Steam trails behind the engine; thin smoke stands over three chimneys.
        for i in 0..26 {
            let age = (t * 0.7 + i as f32 / 26.0).fract();
            let a = front - 0.02 - age * 0.42;
            let p = [a.cos() * TRACK, y + 0.07 + age * 0.16, a.sin() * TRACK];
            out.push(Dot { p, c: [0.88, 0.90, 0.95], size: 7 + (age * 13.0) as i32, alpha: 0.42 * (1.0 - age) });
        }
        for (x, z) in [(-0.44, 0.05), (0.14, -0.01), (0.30, -0.35)] {
            for i in 0..10 {
                let age = (t * 0.22 + i as f32 / 10.0).fract();
                let p = [x + 0.03 * (age * 5.0 + t * 0.5).sin() * age, 0.22 + age * 0.22, z];
                out.push(Dot { p, c: [0.75, 0.79, 0.87], size: 5 + (age * 9.0) as i32, alpha: 0.30 * (1.0 - age) });
            }
        }
    })
}

// ---- 3. A city on a rainy night. ----

/// Streets run along these lines, in both directions.
const STREETS: [f32; 3] = [-0.42, 0.0, 0.42];

fn city() -> World {
    let mut b = Build::default();
    let street = |v: f32| STREETS.iter().map(|s| (v - s).abs()).fold(9.0, f32::min);
    b.ground([0.17, 0.17, 0.21], |x, z| {
        let (a, c) = (street(x), street(z));
        let near = a.min(c);
        let line = near < 0.006 && a.max(c) > 0.060 && ((x + z) * 16.0).fract().abs() < 0.5;
        let color = if line { [0.85, 0.74, 0.42] } else if near < 0.050 { [0.17, 0.20, 0.30] } else { [0.36, 0.35, 0.42] };
        (if near < 0.050 { 0.05 } else { 0.062 }, color, if near < 0.050 && !line { Kind::Water } else { Kind::Still })
    });
    let neon = [[1.0, 0.22, 0.58], [0.15, 0.85, 1.0], [1.0, 0.55, 0.12], [0.55, 0.35, 1.0], [0.25, 1.0, 0.62]];
    for i in 0..8u32 {
        for j in 0..8u32 {
            // Two by two buildings in each block between the streets.
            let place = |k: u32| (k / 2) as f32 * 0.42 - 0.63 + if k % 2 == 0 { -0.080 } else { 0.080 };
            let (x, z) = (place(i), place(j));
            let (id, r) = (i * 10 + j, x.hypot(z));
            if r > 0.70 || hash(id + 77) < 0.10 {
                continue;
            }
            let tall = 0.09 + 0.42 * hash(id + 5) * smooth(0.80, 0.15, r) + 0.07 * hash(id + 9);
            let (w, d) = (0.110 + 0.030 * hash(id + 1), 0.110 + 0.030 * hash(id + 2));
            let wall = mix([0.27, 0.29, 0.42], [0.46, 0.34, 0.38], hash(id + 3));
            let (cols, rows) = (4.0, (tall / 0.042).round());
            b.block([x, 0.055, z], (w, tall, d), 0.0, |side, u, v| {
                if side == 4 {
                    return ([0.30, 0.30, 0.38], Kind::Still);
                }
                let (cu, cv) = ((u * cols).fract(), (v * rows).fract());
                let cell = id * 997 + side * 131 + (u * cols) as u32 * 17 + (v * rows) as u32 * 41;
                let pane = (0.22..0.80).contains(&cu) && (0.30..0.80).contains(&cv);
                if pane && hash(cell) < 0.46 {
                    let c = if hash(cell + 7) < 0.72 { [1.0, 0.74, 0.36] } else { [0.62, 0.84, 1.0] };
                    (shade(c, 0.65 + 0.4 * hash(cell + 3)), Kind::Flicker)
                } else {
                    (if pane { [0.09, 0.10, 0.15] } else { wall }, Kind::Still)
                }
            });
            if hash(id + 31) < 0.50 {
                // A sign standing out from a corner of the building.
                let c = neon[(hash(id + 32) * 5.0) as usize];
                let (sx, sz) = (if hash(id + 33) < 0.5 { -1.0 } else { 1.0 }, if hash(id + 34) < 0.5 { -1.0 } else { 1.0 });
                let len = (tall * 0.6).min(0.17);
                let at = [x + sx * (w / 2.0 + 0.010), 0.055 + tall * 0.35, z + sz * (d / 2.0 - 0.014)];
                b.block(at, (0.018, len, 0.036), 0.0, |_, _, v| {
                    (if (v * len / 0.034).fract() < 0.22 { shade(c, 0.35) } else { c }, Kind::Glow)
                });
                b.glow([at[0] + sx * 0.03, 0.10, at[2]], shade(c, 1.3));
            }
            if tall > 0.33 {
                b.tube([x, 0.055 + tall, z], (0.005, 0.003), 0.07, |_, v| {
                    if v > 0.85 { ([1.0, 0.15, 0.10], Kind::Flicker) } else { ([0.36, 0.36, 0.42], Kind::Still) }
                });
            }
        }
    }
    for x in STREETS {
        for z in [-0.42, -0.14, 0.14, 0.42] {
            if x.hypot(z) < 0.72 {
                b.glow([x, 0.11, z], [0.62, 0.42, 0.20]);
            }
        }
    }
    b.done([0.46, 0.48, 0.64], [0.42, 0.42, 0.58], [0.92, 0.36, 0.62], |t, out| {
        for i in 0..26u32 {
            let line = STREETS[i as usize % 3];
            let downhill = i / 6 % 2 == 0;
            let half = (0.76f32 * 0.76 - line * line).sqrt();
            let way = if i / 3 % 2 == 0 { 1.0 } else { -1.0 };
            let along = ((t * (0.05 + 0.04 * hash(i + 60)) + hash(i + 61)).fract() * 2.0 - 1.0) * half * way;
            let lane = line + way * 0.024;
            let paint = mix([0.75, 0.72, 0.70], [0.80, 0.24, 0.16], hash(i + 62).round());
            for k in 0..7 {
                let a = along - way * k as f32 * 0.007;
                let place = |y: f32| if downhill { [lane, y, a] } else { [a, y, -lane] };
                for y in [0.058, 0.066, 0.074] {
                    let c = match (k, y > 0.07) {
                        (0, false) => [1.3, 1.2, 0.95],
                        (6, false) => [1.2, 0.16, 0.10],
                        (_, true) => shade(paint, 0.45),
                        _ => shade(paint, 0.7),
                    };
                    if y < 0.07 || (2..6).contains(&k) {
                        out.push(Dot { p: place(y), c, size: 5, alpha: 1.0 });
                    }
                }
            }
            // Headlights on the wet road.
            for k in 1..7 {
                let a = along + way * k as f32 * 0.011;
                let p = if downhill { [lane, 0.054, a] } else { [a, 0.054, -lane] };
                out.push(Dot { p, c: [1.0, 0.88, 0.62], size: 6, alpha: 0.26 - k as f32 * 0.035 });
            }
        }
        rain(t, out, 0.06, [0.66, 0.76, 0.95]);
    })
}

// ---- 4. A lighthouse in a storm. ----

/// Height of the sea around its resting level, and its slope in x and z.
pub fn wave(x: f32, z: f32, t: f32) -> (f32, f32, f32) {
    let mut sum = (0.0, 0.0, 0.0);
    for (kx, kz, speed, high) in [(7.0, 3.0, 1.7, 0.020), (-4.0, 9.0, 2.1, 0.014), (13.0, -11.0, 2.9, 0.008)] {
        let (s, c) = (x * kx + z * kz + t * speed).sin_cos();
        sum.0 += high * s;
        sum.1 += high * kx * c;
        sum.2 += high * kz * c;
    }
    sum
}

const ROCK: (f32, f32) = (0.10, -0.10);

fn rock(x: f32, z: f32) -> f32 {
    let far = (x - ROCK.0).hypot((z - ROCK.1) * 1.15) + 0.035 * noise(x * 2.4, z * 2.6);
    let step = 0.27 * smooth(0.36, 0.13, far);
    step + 0.022 * noise(x * 4.0, z * 4.0) * smooth(0.36, 0.25, far)
}

fn lighthouse() -> World {
    let mut b = Build::default();
    b.ground([0.0; 3], |x, z| {
        let deep = mix([0.07, 0.24, 0.32], [0.10, 0.34, 0.40], noise(x, z) * 0.5 + 0.5);
        (0.12, deep, Kind::Sea)
    });
    let n = (0.40 / STEP) as i32;
    for i in -n..=n {
        for j in -n..=n {
            let (x, z) = (ROCK.0 + i as f32 * STEP, ROCK.1 + j as f32 * STEP);
            let y = rock(x, z);
            if y < 0.06 {
                continue;
            }
            let (dx, dz) = (rock(x + 0.01, z) - y, rock(x, z + 0.01) - y);
            let normal = unit([-dx / 0.01, 1.0, -dz / 0.01]);
            let grass = smooth(0.80, 0.95, normal[1]) * smooth(0.18, 0.24, y);
            let stone = mix([0.24, 0.23, 0.25], [0.44, 0.41, 0.40], smooth(0.10, 0.26, y));
            b.add([x, y, z], normal, mix(stone, [0.33, 0.42, 0.20], grass), Kind::Still);
            // Steep sides need more points than the grid gives.
            for k in 1..((1.0 / normal[1]) as i32).min(5) {
                let low = [x, y - k as f32 * STEP * 0.8, z];
                b.add(low, normal, stone, Kind::Still);
            }
        }
    }
    let (x, z) = ROCK;
    let y = rock(x, z) - 0.01;
    b.tube([x, y, z], (0.062, 0.042), 0.34, |u, v| {
        let window = (u - 0.25).abs() < 0.035 && ((v * 4.0).fract() - 0.5).abs() < 0.13;
        let red = (v * 5.0) as i32 % 2 == 1;
        match (window, red) {
            (true, _) => ([1.0, 0.76, 0.36], Kind::Glow),
            (_, true) => ([0.80, 0.18, 0.13], Kind::Still),
            _ => ([0.90, 0.88, 0.84], Kind::Still),
        }
    });
    b.tube([x, y + 0.34, z], (0.062, 0.062), 0.016, |_, _| ([0.22, 0.22, 0.25], Kind::Still));
    b.tube([x, y + 0.356, z], (0.034, 0.034), 0.05, |u, _| {
        if (u * 6.0).fract() < 0.14 { ([0.20, 0.20, 0.22], Kind::Still) } else { ([1.25, 1.05, 0.62], Kind::Glow) }
    });
    b.tube([x, y + 0.406, z], (0.048, 0.0), 0.05, |_, _| ([0.70, 0.16, 0.12], Kind::Still));
    b.glow([x, y + 0.45, z], [0.5, 0.4, 0.2]);

    let (hx, hz) = (x - 0.13, z + 0.06);
    let hy = rock(hx, hz) - 0.03;
    b.block([hx, hy, hz], (0.12, 0.09, 0.08), 0.35, |side, u, v| {
        let pane = side < 4 && (0.45..0.80).contains(&v) && ((u * 2.0).fract() - 0.5).abs() < 0.2;
        if pane { ([1.0, 0.70, 0.30], Kind::Glow) } else { ([0.86, 0.84, 0.80], Kind::Still) }
    });
    b.roof([hx, hy + 0.09, hz], (0.14, 0.05, 0.10), 0.35, [0.42, 0.20, 0.16], [0.86, 0.84, 0.80]);
    b.glow([hx + 0.03, hy + 0.06, hz + 0.08], [0.7, 0.42, 0.15]);

    let mut w = b.done([0.36, 0.42, 0.52], [0.40, 0.46, 0.54], [0.55, 0.78, 0.95], |t, out| {
        let lamp = [ROCK.0, rock(ROCK.0, ROCK.1) + 0.372, ROCK.1];
        for way in [0.0, PI] {
            let (s, c) = (t * 0.9 + way).sin_cos();
            for i in 1..70 {
                let far = i as f32 * 0.0125;
                let p = [lamp[0] + c * far, lamp[1] - far * 0.10, lamp[2] + s * far];
                let size = 5 + (far * 44.0) as i32;
                out.push(Dot { p, c: [1.0, 0.92, 0.66], size, alpha: 0.13 * (1.0 - far / 0.9) });
            }
        }
        // A small boat that rides the waves.
        let (s, c) = (t * 0.06 + 2.2).sin_cos();
        let (x, z) = (c * 0.56, s * 0.56);
        let (up, tilt, _) = wave(x, z, t);
        for i in -8..=8i32 {
            let a = i as f32 * 0.0085;
            let (px, pz) = (x - s * a, z + c * a);
            let y = 0.12 + up + a * tilt * 0.7;
            let wide = if i.abs() > 6 { 0 } else { 2 };
            for j in -wide..=wide {
                let side = j as f32 * 0.008;
                for k in 0..4 {
                    let color = if k == 3 { [0.92, 0.88, 0.80] } else { [0.74, 0.24, 0.14] };
                    out.push(Dot { p: [px + c * side, y + k as f32 * 0.008, pz + s * side], c: color, size: 4, alpha: 1.0 });
                }
            }
            if (-2..=3).contains(&i) {
                for k in 0..5 {
                    let color = if k == 2 { [1.1, 0.85, 0.45] } else { [0.88, 0.86, 0.82] };
                    out.push(Dot { p: [px, y + 0.03 + k as f32 * 0.008, pz], c: color, size: 6, alpha: 1.0 });
                }
            }
        }
        rain(t, out, 0.13, [0.62, 0.72, 0.82]);
    });
    w.storm = true;
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_world_fits_on_the_record() {
        for (i, build) in ALL.iter().enumerate() {
            let w = build();
            assert!((20_000..120_000).contains(&w.points.len()), "world {i}: {} points", w.points.len());
            for q in &w.points {
                assert!(q.p.iter().chain(&q.n).chain(&q.c).chain(&q.lit).all(|v| v.is_finite()), "world {i}");
                assert!(q.p[0].hypot(q.p[2]) < 0.97, "world {i} hangs over the edge at {:?}", q.p);
            }
            for step in 0..600 {
                let mut dots = Vec::new();
                (w.live)(step as f32 * 0.137, &mut dots);
                assert!(dots.len() < 12_000, "world {i}: {} moving dots", dots.len());
                for d in &dots {
                    let ok = d.p.iter().chain(&d.c).all(|v| v.is_finite()) && (0.0..=1.0).contains(&d.alpha);
                    assert!(ok && (1..=48).contains(&d.size), "world {i} at step {step}: {:?} size {} alpha {}", d.p, d.size, d.alpha);
                }
            }
        }
    }
}
