//! Ten more worlds, made with the same tools as the first four.

use super::*;

// ---- Shapes that only these worlds use. ----

impl Build {
    /// A straight round bar between any two points.
    fn limb(&mut self, a: V3, b: V3, r: f32, c: V3) {
        let along = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let len = (along[0] * along[0] + along[1] * along[1] + along[2] * along[2]).sqrt();
        let d = unit(along);
        let side = if d[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { unit([d[2], 0.0, -d[0]]) };
        let up = [d[1] * side[2] - d[2] * side[1], d[2] * side[0] - d[0] * side[2], d[0] * side[1] - d[1] * side[0]];
        let rows = (len / (STEP * 0.9)).ceil() as i32;
        let around = ((TAU * r / STEP).ceil() as i32).max(3);
        for i in 0..=rows {
            let p = mix(a, b, i as f32 / rows as f32);
            for j in 0..around {
                let (s, c2) = (j as f32 / around as f32 * TAU).sin_cos();
                let n: V3 = std::array::from_fn(|k| side[k] * c2 + up[k] * s);
                self.add([p[0] + n[0] * r, p[1] + n[1] * r, p[2] + n[2] * r], n, c, Kind::Still);
            }
        }
    }

    /// A smooth ball, or a dome when `from` is 0. The colour gets (turn, height from -1 to 1).
    fn ball(&mut self, at: V3, r: f32, squash: f32, from: f32, c: impl Fn(f32, f32) -> (V3, Kind)) {
        let n = (4.0 * PI * r * r / (STEP * STEP) * 1.25) as i32;
        for i in 0..n {
            let v = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32;
            if v < from {
                continue;
            }
            let turn = i as f32 * 2.399_963;
            let (s, co) = turn.sin_cos();
            let q = (1.0 - v * v).sqrt();
            let (color, kind) = c((turn / TAU).fract(), v);
            let p = [at[0] + q * co * r, at[1] + v * r * squash, at[2] + q * s * r];
            self.add(p, unit([q * co, v / squash, q * s]), color, kind);
        }
    }

    /// A square tower that narrows from `w0` to `w1`. The colour gets (across, up); above 1 is the top.
    fn taper(&mut self, at: V3, (w0, w1): (f32, f32), h: f32, rot: f32, c: impl Fn(f32, f32) -> (V3, Kind)) {
        let (s, co) = rot.sin_cos();
        let turn = |x: f32, z: f32| (x * co + z * s, z * co - x * s);
        let lean = (w0 - w1) / 2.0;
        let rows = (h.hypot(lean) / (STEP * 0.8)).ceil() as i32;
        for j in 0..=rows {
            let v = j as f32 / rows as f32;
            let half = (w0 + (w1 - w0) * v) / 2.0;
            let n = (2.0 * half / (STEP * 0.9)).ceil().max(1.0) as i32;
            for i in 0..=n {
                let u = i as f32 / n as f32;
                let a = (u * 2.0 - 1.0) * half;
                for (x, z, nx, nz) in [(a, half, 0.0, h), (half, a, h, 0.0), (a, -half, 0.0, -h), (-half, a, -h, 0.0)] {
                    let ((x, z), (nx, nz)) = (turn(x, z), turn(nx, nz));
                    let (color, kind) = c(u, v);
                    self.add([at[0] + x, at[1] + v * h, at[2] + z], unit([nx, lean, nz]), color, kind);
                }
            }
        }
        let n = (w1 / STEP) as i32;
        for i in 0..=n {
            for j in 0..=n {
                let (x, z) = turn(i as f32 * STEP - w1 / 2.0, j as f32 * STEP - w1 / 2.0);
                let (color, kind) = c(i as f32 / n.max(1) as f32, 1.1);
                self.add([at[0] + x, at[1] + h, at[2] + z], [0.0, 1.0, 0.0], color, kind);
            }
        }
    }

    fn house(&mut self, at: V3, (w, h, d): (f32, f32, f32), rot: f32, wall: V3, roof: V3) {
        self.block(at, (w, h, d), rot, |side, u, v| {
            let pane = side < 4 && (0.35..0.75).contains(&v) && ((u * 2.0).fract() - 0.5).abs() < 0.2;
            if pane { ([1.0, 0.76, 0.40], Kind::Glow) } else { (wall, Kind::Still) }
        });
        self.roof([at[0], at[1] + h, at[2]], (w + 0.02, h * 0.8, d + 0.03), rot, roof, wall);
    }

    /// A round tent with striped walls and a pointed, striped roof.
    fn tent(&mut self, at: V3, r: f32, a: V3, b: V3) {
        let stripe = |u: f32| if (u * 8.0).fract() < 0.5 { a } else { b };
        self.tube(at, (r, r), r * 0.7, |u, v| {
            if (u - 0.25).abs() < 0.05 && v < 0.8 { ([1.0, 0.70, 0.30], Kind::Glow) } else { (stripe(u), Kind::Still) }
        });
        self.tube([at[0], at[1] + r * 0.7, at[2]], (r * 1.2, 0.0), r * 0.95, |u, _| (stripe(u), Kind::Still));
        self.glow([at[0], at[1] + r * 0.4, at[2] + r * 1.5], [0.7, 0.42, 0.18]);
    }

    fn palm(&mut self, at: V3, h: f32, lean: f32) {
        let k = hash((at[0] * 991.0 + at[2] * 577.0) as i32 as u32) * TAU;
        let trunk = |v: f32| [at[0] + k.cos() * lean * v * v, at[1] + h * v, at[2] + k.sin() * lean * v * v];
        for i in 0..5 {
            let v = i as f32 / 5.0;
            self.limb(trunk(v), trunk(v + 0.2), h * 0.035, shade([0.50, 0.36, 0.22], if i % 2 == 0 { 1.0 } else { 0.82 }));
        }
        let top = trunk(1.0);
        let len = h * 0.55;
        for f in 0..8 {
            let (s, c) = (k + f as f32 * TAU / 8.0).sin_cos();
            let rise = 0.35 + 0.35 * hash(f + 11);
            for i in 0..(len / STEP * 1.2) as i32 {
                let v = i as f32 / (len / STEP * 1.2);
                let y = top[1] + len * (rise * v - 1.05 * v * v);
                let wide = len * 0.13 * (v * PI).sin().max(0.0).sqrt();
                for j in -2..=2 {
                    let w = j as f32 / 2.0 * wide;
                    let p = [top[0] + c * len * v - s * w, y - w.abs() * 0.4, top[2] + s * len * v + c * w];
                    let green = shade(mix([0.18, 0.42, 0.16], [0.50, 0.70, 0.26], v), if f % 2 == 0 { 1.0 } else { 0.78 });
                    self.add(p, unit([c * 0.3, 1.0, s * 0.3]), green, Kind::Sway);
                }
            }
        }
    }
}

// ---- Small things that move. ----

fn put(out: &mut Vec<Dot>, p: V3, c: V3, size: i32, alpha: f32) {
    out.push(Dot { p, c, size, alpha });
}

fn stroke(out: &mut Vec<Dot>, a: V3, b: V3, c: V3, size: i32, alpha: f32) {
    let len = (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2]);
    let n = (len / 0.0075).ceil().max(1.0) as i32;
    for i in 0..=n {
        put(out, mix(a, b, i as f32 / n as f32), c, size, alpha);
    }
}

/// A place near `o`: `f` forward, `u` up and `s` to the side, when facing along the circle at turn `a`.
fn near(o: V3, a: f32, f: f32, u: f32, s: f32) -> V3 {
    let (sin, cos) = a.sin_cos();
    [o[0] - sin * f + cos * s, o[1] + u, o[2] + cos * f + sin * s]
}

fn ring(a: f32, r: f32, y: f32) -> V3 {
    [a.cos() * r, y, a.sin() * r]
}

fn stars(t: f32, out: &mut Vec<Dot>, n: u32) {
    for i in 0..n {
        let mut p = falling(i, 0.0, 0.0, 1.0);
        p[1] = 0.45 + 0.45 * hash(i + 800);
        let blink = (t * (0.5 + hash(i + 810)) + i as f32).sin() * 0.5 + 0.5;
        put(out, p, [0.95, 0.95, 1.0], 2 + (i % 5 == 0) as i32, 0.25 + 0.6 * blink);
    }
}

fn bird(out: &mut Vec<Dot>, p: V3, a: f32, flap: f32, c: V3) {
    for side in [-1.0f32, 1.0] {
        for i in 0..5 {
            let w = i as f32 * 0.009;
            put(out, near(p, a, -w * 0.35, w * flap.sin() * 0.8, side * w), c, 4, 1.0);
        }
    }
    put(out, near(p, a, 0.010, 0.0, 0.0), c, 4, 1.0);
}

/// Someone about 0.05 tall. `arms` lifts both arms.
fn person(out: &mut Vec<Dot>, p: V3, shirt: V3, arms: bool) {
    for i in 0..4 {
        let c = if i < 2 { [0.12, 0.12, 0.18] } else { shirt };
        put(out, [p[0], p[1] + i as f32 * 0.009, p[2]], c, 5, 1.0);
    }
    put(out, [p[0], p[1] + 0.040, p[2]], [0.86, 0.62, 0.48], 5, 1.0);
    if arms {
        for side in [-0.012, 0.012] {
            stroke(out, [p[0] + side, p[1] + 0.030, p[2]], [p[0] + side * 1.4, p[1] + 0.058, p[2]], [0.86, 0.62, 0.48], 2, 1.0);
        }
    }
}

// ---- 5. A moon base, with a rocket that leaves and comes back. ----

const CRATERS: [(f32, f32, f32); 7] = [
    (-0.44, 0.36, 0.17), (0.08, 0.54, 0.12), (0.58, -0.30, 0.13), (-0.10, -0.62, 0.12),
    (-0.62, -0.16, 0.09), (0.52, 0.40, 0.09), (-0.08, 0.26, 0.07),
];
const PAD: (f32, f32) = (0.30, 0.02);

fn moon_floor(x: f32, z: f32) -> f32 {
    let mut y = 0.10 + 0.012 * noise(x, z) + 0.004 * noise(x * 4.0, z * 4.0);
    for (cx, cz, r) in CRATERS {
        let d = (x - cx).hypot(z - cz) / r;
        y += if d < 1.0 { r * (0.38 * (d * d - 1.0) + 0.16) } else { r * 0.16 * smooth(1.6, 1.0, d) };
    }
    y
}

pub fn moon() -> World {
    let mut b = Build::default();
    b.ground([0.40, 0.39, 0.42], |x, z| {
        let y = moon_floor(x, z);
        (y, mix([0.34, 0.34, 0.39], [0.70, 0.69, 0.72], smooth(0.06, 0.125, y)), Kind::Still)
    });
    let white = [0.86, 0.87, 0.90];
    let dome = |b: &mut Build, x: f32, z: f32, r: f32| {
        let y = moon_floor(x, z) - 0.01;
        b.ball([x, y, z], r, 0.85, 0.0, |u, v| {
            let pane = (0.22..0.46).contains(&v) && (u * 11.0).fract() < 0.62;
            let seam = (u * 11.0).fract() > 0.93;
            if pane { ([1.0, 0.76, 0.38], Kind::Glow) } else { (shade(white, if seam { 0.6 } else { 1.0 }), Kind::Still) }
        });
        b.glow([x, y + r * 0.4, z + r * 1.3], [0.55, 0.40, 0.20]);
    };
    dome(&mut b, -0.20, -0.18, 0.135);
    dome(&mut b, -0.45, -0.02, 0.085);
    // Greenhouse.
    let y = moon_floor(0.06, -0.36) - 0.01;
    b.ball([0.06, y, -0.36], 0.105, 0.85, 0.0, |u, v| {
        let rib = (u * 8.0).fract() < 0.14 || (v * 3.0).fract() < 0.12;
        if rib { (white, Kind::Still) } else { (mix([0.16, 0.62, 0.30], [0.42, 0.92, 0.70], v), Kind::Glow) }
    });
    b.glow([0.06, y + 0.08, -0.20], [0.20, 0.60, 0.38]);
    b.limb([-0.32, 0.125, -0.10], [-0.38, 0.125, -0.06], 0.026, shade(white, 0.85));
    b.limb([-0.09, 0.125, -0.25], [-0.02, 0.125, -0.31], 0.026, shade(white, 0.85));
    // Launch pad and its tower.
    let y = moon_floor(PAD.0, PAD.1);
    b.taper([PAD.0, y - 0.01, PAD.1], (0.21, 0.18), 0.025, 0.4, |u, v| {
        let mark = v > 1.0 && (u - 0.5).abs() < 0.09;
        (if mark { [0.92, 0.62, 0.14] } else { [0.42, 0.42, 0.47] }, Kind::Still)
    });
    b.block([PAD.0 + 0.085, y, PAD.1 - 0.05], (0.028, 0.25, 0.028), 0.4, |_, u, v| {
        let bar = ((v * 9.0 + u).fract() < 0.32) || !(0.2..0.8).contains(&u);
        (if bar { [0.84, 0.24, 0.16] } else { [0.16, 0.12, 0.14] }, Kind::Still)
    });
    for i in 0..4 {
        let (x, z) = (-0.24 + 0.10 * i as f32, 0.50 - 0.02 * i as f32);
        let y = moon_floor(x, z);
        b.limb([x, y, z], [x, y + 0.04, z], 0.006, white);
        b.block([x, y + 0.04, z], (0.075, 0.008, 0.05), 0.3, |side, u, v| {
            let grid = side == 4 && ((u * 4.0).fract() < 0.14 || (v * 3.0).fract() < 0.14);
            (if grid { [0.50, 0.58, 0.72] } else { [0.12, 0.20, 0.52] }, Kind::Still)
        });
    }
    // The Earth, low in the sky.
    b.ball([-0.36, 0.76, -0.22], 0.085, 1.0, -1.0, |u, v| {
        let land = noise(u * 5.0, v * 2.3 + u) > 0.18;
        let c = if v.abs() > 0.86 { [0.95, 0.97, 1.0] } else if land { [0.30, 0.62, 0.28] } else { [0.16, 0.42, 0.86] };
        (shade(c, 1.15), Kind::Still)
    });
    b.done([0.24, 0.24, 0.30], [0.94, 0.90, 0.84], [0.80, 0.86, 1.0], |t, out| {
        stars(t, out, 70);
        let s = t % 20.0;
        let base = moon_floor(PAD.0, PAD.1) + 0.018;
        let (up, burning) = match s {
            _ if s < 6.0 => (0.0, s > 5.2),
            _ if s < 11.0 => (0.055 * (s - 6.0).powi(2), true),
            _ if s < 13.0 => (9.0, false),
            _ if s < 18.0 => (0.055 * (18.0 - s).powi(2), true),
            _ => (0.0, false),
        };
        if up < 1.0 {
            let foot = base + up + 0.022;
            for j in 0..25 {
                let v = j as f32 / 24.0;
                let r = 0.032 * if v > 0.6 { (1.0 - ((v - 0.6) / 0.4).powi(2)).max(0.0).sqrt() } else { 0.86 + 0.14 * (v * 5.0).sin() };
                for i in 0..16 {
                    let a = i as f32 / 16.0 * TAU;
                    let red = v > 0.80 || (0.30..0.38).contains(&v);
                    let port = (0.52..0.62).contains(&v) && i % 4 == 0;
                    let c = if port { [0.35, 0.75, 1.0] } else if red { [0.88, 0.22, 0.15] } else { [0.93, 0.93, 0.95] };
                    let p = [PAD.0 + a.cos() * r, foot + v * 0.20, PAD.1 + a.sin() * r];
                    put(out, p, shade(c, 0.72 + 0.28 * (a - 2.2).cos()), 4, 1.0);
                }
            }
            for i in 0..3 {
                let (s, c) = (i as f32 * TAU / 3.0 + 0.5).sin_cos();
                for k in 0..4 {
                    let low = [PAD.0 + c * 0.054, foot - 0.022 + k as f32 * 0.008, PAD.1 + s * 0.054];
                    stroke(out, low, [PAD.0 + c * 0.026, foot + 0.02 + k as f32 * 0.011, PAD.1 + s * 0.026], [0.80, 0.20, 0.14], 4, 1.0);
                }
            }
            if burning {
                for i in 0..34u32 {
                    let k = (t * 3.0 + hash(i)).fract();
                    let spread = 0.018 * k;
                    let p = [PAD.0 + (hash(i + 40) - 0.5) * spread * 2.0, foot - k * 0.13, PAD.1 + (hash(i + 80) - 0.5) * spread * 2.0];
                    if p[1] > base {
                        put(out, p, mix([1.2, 1.1, 0.8], [1.0, 0.36, 0.08], k), 9 - (k * 5.0) as i32, 0.85 * (1.0 - k * 0.7));
                    }
                }
            }
            let dust = if burning { (1.0 - up / 0.35).max(0.0) } else { 0.0 };
            for i in 0..40u32 {
                let k = (t * 0.8 + hash(i + 120)).fract();
                let p = ring(hash(i + 160) * TAU, 0.05 + k * 0.17, base + k * 0.045);
                put(out, [p[0] + PAD.0, p[1], p[2] + PAD.1], [0.80, 0.78, 0.78], 8 + (k * 9.0) as i32, 0.34 * dust * (1.0 - k));
            }
        }
        // Rover on its round.
        let a = t * 0.13;
        let o = ring(a, 0.69, 0.0);
        let o = [o[0], moon_floor(o[0], o[2]), o[2]];
        for f in -4..=4 {
            for side in -2..=2 {
                let (f, s) = (f as f32 * 0.0075, side as f32 * 0.0085);
                put(out, near(o, a, f, 0.020, s), [0.90, 0.88, 0.84], 4, 1.0);
                if (-0.01..0.02).contains(&f) {
                    put(out, near(o, a, f, 0.030, s), [0.88, 0.56, 0.16], 4, 1.0);
                }
            }
            for side in [-0.022, 0.022] {
                if f % 3 != 0 {
                    put(out, near(o, a, f as f32 * 0.0075, 0.009, side), [0.10, 0.10, 0.12], 5, 1.0);
                }
            }
        }
        stroke(out, near(o, a, -0.02, 0.03, 0.0), near(o, a, -0.02, 0.07, 0.0), [0.8, 0.8, 0.85], 2, 1.0);
        for k in 1..6 {
            put(out, near(o, a, 0.03 + 0.014 * k as f32, 0.014, 0.0), [1.0, 0.92, 0.70], 5 + k, 0.34 - 0.055 * k as f32);
        }
    })
}

// ---- 6. A desert with pyramids, an oasis and a camel caravan. ----

const POOL: (f32, f32) = (0.26, 0.20);

fn desert_floor(x: f32, z: f32) -> f32 {
    let ridge = 1.0 - (x * 4.6 + z * 2.2 + 1.3 * (z * 4.0).sin()).sin().abs();
    let open = smooth(0.18, 0.38, (x - POOL.0).hypot(z - POOL.1)) * smooth(0.24, 0.42, (x + 0.24).hypot(z + 0.24));
    0.085 + 0.065 * ridge * ridge * open
}

pub fn desert() -> World {
    let mut b = Build::default();
    b.ground([0.66, 0.44, 0.25], |x, z| {
        let d = (x - POOL.0).hypot((z - POOL.1) * 1.2) + 0.012 * noise(x * 3.0, z * 3.0) - 0.030;
        if d < 0.145 {
            return (0.070, mix([0.10, 0.40, 0.50], [0.20, 0.62, 0.62], smooth(0.05, 0.145, d)), Kind::Water);
        }
        let y = desert_floor(x, z);
        let grass = smooth(0.24, 0.16, d) * if hash((x * 311.0) as i32 as u32 ^ ((z * 313.0) as i32 as u32) << 8) < 0.8 { 1.0 } else { 0.2 };
        let ripple = 0.94 + 0.06 * ((x + z * 0.4) * 90.0 + 4.0 * noise(x, z)).sin();
        let sand = mix([0.80, 0.55, 0.30], [0.96, 0.76, 0.46], smooth(0.08, 0.14, y));
        (y, mix(shade(sand, ripple), [0.38, 0.52, 0.20], grass), Kind::Still)
    });
    for (i, (x, z, w, h)) in [(-0.25, -0.24, 0.46, 0.34), (0.24, -0.46, 0.29, 0.21), (-0.60, 0.10, 0.20, 0.14)].into_iter().enumerate() {
        b.taper([x, desert_floor(x, z) - 0.02, z], (w, 0.004), h, 0.35, |u, v| {
            let row = (v * h / 0.020).floor();
            let joint = (v * h / 0.020).fract() < 0.22 || ((u * w * (1.0 - v) / 0.034 + row * 0.5).fract() < 0.12);
            if v > 0.90 && i == 0 {
                ([1.0, 0.78, 0.28], Kind::Glow)
            } else {
                (shade([0.88, 0.68, 0.42], if joint { 0.72 } else { 0.92 + 0.12 * hash(row as u32 * 7 + i as u32) }), Kind::Still)
            }
        });
    }
    b.glow([-0.25, 0.46, -0.20], [0.35, 0.24, 0.06]);
    for (x, z, h) in [(0.05, 0.12, 0.22), (0.10, 0.36, 0.18), (0.36, 0.40, 0.23), (0.48, 0.20, 0.19), (0.42, 0.03, 0.22)] {
        b.palm([x, desert_floor(x, z) - 0.01, z], h, h * 0.35);
    }
    b.tent([-0.06, desert_floor(-0.06, 0.42), 0.42], 0.062, [0.78, 0.20, 0.16], [0.95, 0.86, 0.68]);
    b.tent([-0.24, desert_floor(-0.24, 0.34), 0.34], 0.050, [0.18, 0.36, 0.56], [0.95, 0.86, 0.68]);
    b.done([0.36, 0.34, 0.46], [0.86, 0.70, 0.46], [1.0, 0.66, 0.24], |t, out| {
        for c in 0..5 {
            let a = t * 0.05 - c as f32 * 0.24;
            let o = ring(a, 0.68, 0.0);
            let bob = (t * 3.0 + c as f32).sin() * 0.002;
            let o = [o[0], desert_floor(o[0], o[2]) + bob, o[2]];
            let coat = shade([0.40, 0.24, 0.13], 0.85 + 0.08 * c as f32);
            // Drawn a third larger than life, or nobody would see them.
            let near = |o: V3, a: f32, f: f32, u: f32, s: f32| near(o, a, f * 1.35, u * 1.35, s * 1.35);
            let cloth = [[0.80, 0.18, 0.14], [0.16, 0.42, 0.62], [0.90, 0.62, 0.16], [0.52, 0.20, 0.50], [0.18, 0.50, 0.36]][c];
            for f in -4..=4i32 {
                for u in 0..3 {
                    for s in [-0.008, 0.0, 0.008] {
                        put(out, near(o, a, f as f32 * 0.008, 0.042 + u as f32 * 0.008, s), coat, 4, 1.0);
                    }
                }
                if f.abs() < 3 {
                    let hump = 0.066 + 0.007 * (3 - f.abs()) as f32;
                    put(out, near(o, a, f as f32 * 0.007, hump, 0.0), cloth, 6, 1.0);
                    put(out, near(o, a, f as f32 * 0.007, 0.056, 0.012), cloth, 5, 1.0);
                    put(out, near(o, a, f as f32 * 0.007, 0.056, -0.012), cloth, 5, 1.0);
                }
            }
            stroke(out, near(o, a, 0.034, 0.052, 0.0), near(o, a, 0.056, 0.088, 0.0), coat, 5, 1.0);
            stroke(out, near(o, a, 0.054, 0.090, 0.0), near(o, a, 0.074, 0.086, 0.0), coat, 5, 1.0);
            for (k, (f, s)) in [(-0.028, 0.008), (-0.028, -0.008), (0.028, 0.008), (0.028, -0.008)].into_iter().enumerate() {
                let step = (t * 3.0 + k as f32 * 1.7 + c as f32).sin() * 0.010;
                stroke(out, near(o, a, f, 0.042, s), near(o, a, f + step, 0.002, s), shade(coat, 0.8), 3, 1.0);
            }
        }
        // Sand on the wind.
        for i in 0..90u32 {
            let k = (t * (0.10 + 0.08 * hash(i)) + hash(i + 30)).fract();
            let (x, z) = (k * 1.5 - 0.75, hash(i + 60) * 1.4 - 0.7 + 0.03 * (t + i as f32).sin());
            if x.hypot(z) < 0.78 {
                let y = desert_floor(x, z) + 0.012 + 0.05 * hash(i + 90);
                put(out, [x, y, z], [0.98, 0.82, 0.54], 4, 0.45 * (k * PI).sin());
            }
        }
        for i in 0..3 {
            let a = t * 0.22 + i as f32 * 0.35;
            let p = ring(a, 0.34 + 0.05 * i as f32, 0.62 + 0.03 * i as f32);
            bird(out, p, a, (t * 2.0 + i as f32).sin() * 0.7, [0.22, 0.16, 0.14]);
        }
    })
}

// ---- 7. An island volcano that never quite calms down. ----

const VENT: (f32, f32) = (0.0, -0.08);

fn volcano_floor(x: f32, z: f32) -> f32 {
    let d = (x - VENT.0).hypot(z - VENT.1) + 0.026 * noise(x * 1.8, z * 1.8);
    let cone = |d: f32| 0.60 * (1.0 - d / 0.62).max(0.0).powf(1.9);
    0.045 + if d < 0.085 { cone(0.085) - (0.085 - d) * 1.1 } else { cone(d) }
}

pub fn volcano() -> World {
    let mut b = Build::default();
    const SEA: f32 = 0.085;
    b.ground([0.10, 0.30, 0.38], |x, z| {
        let y = volcano_floor(x, z);
        let (dx, dz) = (x - VENT.0, z - VENT.1);
        let d = dx.hypot(dz);
        if y < SEA {
            let shallow = smooth(0.045, SEA, y);
            return (SEA, mix([0.05, 0.26, 0.40], [0.16, 0.66, 0.66], shallow * shallow), Kind::Water);
        }
        if d < 0.066 {
            return (y, [1.15, 0.50, 0.12], Kind::Lava);
        }
        for (start, end) in [(0.9f32, 0.56), (2.7, 0.44), (4.6, 0.50)] {
            let bend = start + 0.30 * (d * 15.0).sin() + 0.15 * (d * 34.0).sin();
            let away = (dz.atan2(dx) - bend + 3.0 * PI).rem_euclid(TAU) - PI;
            if d < end && (away * d).abs() < 0.012 + 0.018 * d {
                return (y, mix([1.15, 0.52, 0.12], [0.85, 0.16, 0.05], d / end), Kind::Lava);
            }
        }
        let spot = hash((x * 211.0) as i32 as u32 ^ ((z * 223.0) as i32 as u32) << 8);
        let rock = mix([0.17, 0.14, 0.15], [0.34, 0.27, 0.26], spot);
        let jungle = mix([0.13, 0.32, 0.12], [0.30, 0.50, 0.18], spot);
        let land = mix(jungle, rock, smooth(0.17, 0.26, y + 0.03 * noise(x * 3.0, z * 3.0)));
        (y, mix([0.90, 0.78, 0.55], land, smooth(0.098, 0.115, y)), Kind::Still)
    });
    b.glow([VENT.0, 0.60, VENT.1], [1.4, 0.45, 0.10]);
    for (a, d) in [(0.9f32, 0.22), (1.1, 0.40), (2.9, 0.22), (2.6, 0.36), (4.8, 0.22), (4.5, 0.40)] {
        let (x, z) = (VENT.0 + a.cos() * d, VENT.1 + a.sin() * d);
        b.glow([x, volcano_floor(x, z) + 0.05, z], [0.9, 0.25, 0.05]);
    }
    for i in 0..16u32 {
        let a = i as f32 / 16.0 * TAU + 0.2 * hash(i);
        for step in 0..60 {
            let d = 0.60 - step as f32 * 0.008;
            let (x, z) = (VENT.0 + a.cos() * d, VENT.1 + a.sin() * d);
            let clear = [0.9f32, 2.7, 4.6].iter().all(|l| (a - l).abs() > 0.28);
            if volcano_floor(x, z) > 0.112 {
                if clear {
                    b.palm([x, volcano_floor(x, z) - 0.008, z], 0.11 + 0.05 * hash(i + 20), 0.03);
                }
                break;
            }
        }
    }
    b.done([0.36, 0.32, 0.38], [0.64, 0.50, 0.42], [1.0, 0.34, 0.12], |t, out| {
        let top = volcano_floor(VENT.0, VENT.1);
        for i in 0..34 {
            let k = (t * 0.13 + i as f32 / 34.0).fract();
            let sway = 0.05 * (t * 0.4 + k * 5.0).sin() * k;
            let p = [VENT.0 + sway + 0.16 * k * k + (hash(i) - 0.5) * 0.05, top + 0.06 + k * 0.46, VENT.1 + (hash(i + 40) - 0.5) * (0.05 + 0.10 * k)];
            let c = mix([0.95, 0.38, 0.14], [0.36, 0.33, 0.36], smooth(0.0, 0.28, k));
            put(out, p, c, 14 + (k * 24.0) as i32, 0.34 * (1.0 - k) * smooth(0.0, 0.06, k));
        }
        for i in 0..75u32 {
            let turn = (t * 0.75 + hash(i + 100)) + 0.0;
            let (k, id) = (turn.fract() * 1.15, i + turn as u32 * 91);
            let (s, c) = (hash(id + 7) * TAU).sin_cos();
            let (out_, up) = (0.05 + 0.17 * hash(id + 9), 0.55 + 0.45 * hash(id + 11));
            let p = [VENT.0 + c * out_ * k, top + 0.03 + up * k - 0.98 * k * k, VENT.1 + s * out_ * k];
            if p[1] > volcano_floor(p[0], p[2]) {
                put(out, p, mix([1.25, 0.95, 0.40], [0.95, 0.20, 0.05], k), if i % 4 == 0 { 6 } else { 4 }, 1.0);
            }
        }
        // Steam where the lava meets the sea.
        for i in 0..24u32 {
            let a = 0.9 + 0.30 * (0.55f32 * 15.0).sin();
            let k = (t * 0.35 + i as f32 / 24.0).fract();
            let d = 0.54 + 0.06 * hash(i);
            let p = [VENT.0 + (a + 0.12 * (hash(i + 5) - 0.5)).cos() * d, 0.09 + k * 0.15, VENT.1 + (a + 0.12 * (hash(i + 5) - 0.5)).sin() * d];
            put(out, p, [0.90, 0.88, 0.90], 7 + (k * 13.0) as i32, 0.30 * (1.0 - k));
        }
        for i in 0..5 {
            let a = -t * 0.16 + i as f32 * 0.22;
            let p = ring(a, 0.58 + 0.03 * (i % 2) as f32, 0.40 + 0.02 * (t + i as f32).sin());
            bird(out, p, a + PI, t * 5.0 + i as f32 * 0.8, [0.94, 0.92, 0.90]);
        }
    })
}

// ---- 8. A coral reef over sunken ruins. ----

fn reef_floor(x: f32, z: f32) -> f32 {
    0.075 + 0.028 * noise(x * 0.9, z * 0.9) + 0.13 * smooth(0.34, 0.05, (x + 0.34).hypot(z + 0.30)) + 0.07 * smooth(0.26, 0.05, (x - 0.46).hypot(z + 0.10))
}

pub fn reef() -> World {
    let mut b = Build::default();
    b.ground([0.42, 0.40, 0.40], |x, z| {
        let y = reef_floor(x, z);
        let sand = mix([0.30, 0.46, 0.50], [0.62, 0.66, 0.54], noise(x * 2.0, z * 2.0) * 0.5 + 0.5);
        (y, mix(sand, [0.30, 0.34, 0.42], smooth(0.12, 0.17, y)), Kind::Water)
    });
    let paint = [[0.98, 0.36, 0.46], [0.99, 0.60, 0.20], [0.72, 0.34, 0.86], [0.98, 0.80, 0.32], [0.24, 0.76, 0.70], [0.94, 0.30, 0.70]];
    for i in 0..46u32 {
        let (s, c) = (hash(i + 900) * TAU).sin_cos();
        let r = 0.10 + 0.62 * hash(i + 940).sqrt();
        let (x, z) = (c * r, s * r);
        if (x - 0.02).hypot(z - 0.10) < 0.14 {
            continue;
        }
        let y = reef_floor(x, z) - 0.006;
        let color = paint[(hash(i + 980) * 6.0) as usize];
        let size = 0.7 + 0.6 * hash(i + 990);
        match i % 4 {
            // Brain coral.
            0 => b.ball([x, y, z], 0.050 * size, 0.8, -0.1, |u, v| {
                (shade(color, if ((u * 9.0).sin() * 5.0 + v * 9.0).sin() > 0.0 { 1.0 } else { 0.62 }), Kind::Still)
            }),
            // Branches.
            1 => {
                for k in 0..7u32 {
                    let (s, c) = (k as f32 * 0.9 + i as f32).sin_cos();
                    let lean = 0.018 + 0.030 * hash(i * 9 + k);
                    let mid = [x + c * lean, y + 0.045 * size, z + s * lean];
                    b.limb([x, y, z], mid, 0.007, color);
                    let end = [mid[0] + c * lean * 0.6, mid[1] + 0.05 * size, mid[2] + s * lean * 0.6];
                    b.limb(mid, end, 0.006, mix(color, [1.0, 0.95, 0.88], 0.35));
                }
            }
            // Tubes that glow inside.
            2 => {
                for k in 0..5u32 {
                    let (s, c) = (k as f32 * 1.3 + i as f32).sin_cos();
                    let h = (0.05 + 0.07 * hash(i * 7 + k)) * size;
                    b.tube([x + c * 0.024, y, z + s * 0.024], (0.011, 0.015), h, |_, v| {
                        if v > 0.88 { (mix(color, [1.0, 1.0, 0.8], 0.5), Kind::Glow) } else { (color, Kind::Still) }
                    });
                }
            }
            // A fan, with gaps.
            _ => {
                let (s, c) = (i as f32 * 1.1).sin_cos();
                let r = 0.075 * size;
                let n = (r / STEP * 1.3) as i32;
                for u in -n..=n {
                    for v in 0..=n * 2 {
                        let (fu, fv) = (u as f32 / n as f32, v as f32 / n as f32);
                        let vein = (fu.atan2(fv + 0.2) * 14.0).sin().abs() < 0.45 || ((fu.hypot(fv + 0.2)) * 9.0).fract() < 0.28;
                        if fu.hypot(fv - 1.0) < 1.0 && vein {
                            b.add([x + c * fu * r, y + fv * r, z + s * fu * r], [-s, 0.4, c], color, Kind::Sway);
                        }
                    }
                }
            }
        }
    }
    let stone = |u: f32, _| (if (u * 9.0).fract() < 0.3 { [0.60, 0.60, 0.52] } else { [0.96, 0.94, 0.82] }, Kind::Still);
    for (x, z, h) in [(-0.10, 0.00, 0.26), (0.14, 0.00, 0.19), (-0.10, 0.22, 0.11), (0.14, 0.22, 0.24)] {
        let y = reef_floor(x, z) - 0.01;
        b.taper([x, y, z], (0.075, 0.070), 0.022, 0.0, |_, _| ([0.62, 0.66, 0.64], Kind::Still));
        b.tube([x, y + 0.02, z], (0.028, 0.023), h, stone);
        if h > 0.15 {
            b.taper([x, y + 0.02 + h, z], (0.050, 0.070), 0.020, 0.0, |_, _| ([0.70, 0.74, 0.70], Kind::Still));
        }
    }
    b.limb([-0.02, 0.105, 0.33], [0.24, 0.100, 0.42], 0.025, [0.66, 0.70, 0.67]);
    b.done([0.38, 0.46, 0.56], [0.56, 0.62, 0.60], [0.18, 0.84, 0.92], |t, out| {
        for i in 0..20u32 {
            let (s, c) = (hash(i + 20) * TAU).sin_cos();
            let r = 0.45 + 0.30 * hash(i + 45);
            let foot = [c * r, reef_floor(c * r, s * r), s * r];
            let h = 0.22 + 0.24 * hash(i + 70);
            for k in 0..46 {
                let v = k as f32 / 45.0;
                let bend = (t * 1.1 + v * 4.0 + i as f32).sin() * 0.035 * v;
                let leaf = if k % 4 < 2 { 0.008 } else { -0.008 };
                let p = [foot[0] + bend + leaf, foot[1] + h * v, foot[2] + bend * 0.5];
                put(out, p, mix([0.10, 0.34, 0.18], [0.46, 0.66, 0.22], v), 5, 1.0);
            }
        }
        let fish = |out: &mut Vec<Dot>, p: V3, a: f32, long: f32, c: V3, belly: V3, beat: f32| {
            for k in 0..9 {
                let f = (4.0 - k as f32) / 8.0 * long;
                let wag = (t * beat - k as f32 * 0.5 + p[1] * 90.0).sin() * 0.0012 * k as f32;
                let size = [4, 6, 8, 8, 7, 6, 4, 6, 8][k as usize] as f32 * long / 0.05;
                put(out, near(p, a, f, 0.0, wag), if k % 4 == 2 { belly } else { c }, (size as i32).max(3), 1.0);
            }
        };
        for i in 0..44u32 {
            let a = t * 0.42 + hash(i) * 1.5;
            let r = 0.36 + 0.15 * hash(i + 50) + 0.02 * (t + i as f32).sin();
            let y = 0.40 + 0.14 * hash(i + 100) + 0.02 * (t * 1.3 + i as f32).sin();
            fish(out, ring(a, r, y), a, 0.032, [0.98, 0.82, 0.24], [0.30, 0.55, 0.95], 9.0);
        }
        for i in 0..5u32 {
            let a = -t * (0.20 + 0.05 * i as f32) + i as f32 * 1.4;
            let p = ring(a, 0.24 + 0.10 * i as f32, 0.24 + 0.05 * (i % 3) as f32);
            fish(out, p, a + PI, 0.062, paint_fish(i), [1.0, 0.97, 0.92], 6.0);
        }
        // Turtle.
        let a = t * 0.15 + 2.0;
        let o = ring(a, 0.56, 0.62 + 0.03 * (t * 0.7).sin());
        for f in -5..=5i32 {
            for s in -4..=4i32 {
                let far = (f as f32 / 5.4).hypot(s as f32 / 4.3);
                if far < 1.0 {
                    let c = if (f + s * 2).rem_euclid(4) == 0 { [0.22, 0.30, 0.14] } else { [0.44, 0.52, 0.22] };
                    put(out, near(o, a, f as f32 * 0.009, 0.020 * (1.0 - far * far), s as f32 * 0.009), c, 5, 1.0);
                }
            }
        }
        stroke(out, near(o, a, 0.05, 0.004, 0.0), near(o, a, 0.074, 0.010, 0.0), [0.54, 0.62, 0.34], 6, 1.0);
        for side in [-1.0, 1.0] {
            let beat = (t * 1.8).sin() * 0.030;
            stroke(out, near(o, a, 0.030, 0.0, side * 0.030), near(o, a, 0.004, beat, side * 0.085), [0.50, 0.58, 0.30], 5, 1.0);
            stroke(out, near(o, a, -0.036, 0.0, side * 0.024), near(o, a, -0.062, -beat * 0.5, side * 0.044), [0.50, 0.58, 0.30], 4, 1.0);
        }
        for i in 0..4u32 {
            let y = 0.46 + 0.10 * (t * 0.25 + i as f32 * 1.7).sin();
            let o = ring(i as f32 * 1.6 + t * 0.03, 0.30 + 0.10 * (i % 2) as f32, y);
            let open = 0.034 + 0.008 * (t * 2.2 + i as f32).sin();
            let c = [[1.0, 0.58, 0.86], [0.70, 0.62, 1.0]][i as usize % 2];
            for k in 0..70 {
                let v = k as f32 / 70.0;
                let (s, co) = (k as f32 * 2.4).sin_cos();
                let q = (1.0 - (1.0 - v) * (1.0 - v)).sqrt() * open;
                put(out, [o[0] + co * q, o[1] + (1.0 - v) * 0.034, o[2] + s * q], c, 4, 0.55);
            }
            for k in 0..6 {
                let (s, co) = (k as f32 * 1.05).sin_cos();
                for j in 0..11 {
                    let v = j as f32 / 10.0;
                    let drift = (t * 1.6 + v * 5.0 + k as f32).sin() * 0.010 * v;
                    put(out, [o[0] + co * open * 0.6 + drift, o[1] - v * 0.095, o[2] + s * open * 0.6], c, 3, 0.55 * (1.0 - v * 0.6));
                }
            }
        }
        for i in 0..60u32 {
            let mut p = falling(i / 6, 0.0, 0.0, 0.0);
            let k = (t * 0.16 + hash(i / 6 + 40) + (i % 6) as f32 * 0.035).fract();
            p[0] += 0.012 * (t * 3.0 + i as f32).sin();
            p[1] = 0.08 + k * 0.74;
            put(out, p, [0.80, 0.97, 1.0], 3 + (i % 3) as i32, 0.60 * (1.0 - k * k));
        }
        // Sunbeams from the surface.
        for i in 0..6 {
            let x = -0.55 + 0.22 * i as f32 + 0.04 * (t * 0.3 + i as f32).sin();
            let glow = 0.045 + 0.030 * (t * 0.6 + i as f32 * 1.9).sin();
            for k in 0..40 {
                let v = k as f32 / 39.0;
                put(out, [x + v * 0.16, 0.84 - v * 0.72, -0.15 + 0.1 * (i % 3) as f32], [0.70, 1.0, 1.0], 13, glow * (1.0 - v));
            }
        }
    })
}

fn paint_fish(i: u32) -> V3 {
    [[1.0, 0.46, 0.12], [0.20, 0.52, 0.98], [0.94, 0.26, 0.40], [0.40, 0.88, 0.60], [1.0, 0.46, 0.12]][i as usize % 5]
}

// ---- 9. A funfair at night: big wheel, carousel, roller coaster, fireworks. ----

const WHEEL: V3 = [-0.24, 0.365, -0.24];
const HORSES: (f32, f32) = (0.27, 0.20);

fn coaster(a: f32) -> V3 {
    let y = 0.19 + 0.085 * (a * 3.0 + 1.0).sin() + 0.045 * (a * 5.0).sin();
    ring(a, 0.685 + 0.035 * (a * 4.0).sin(), y)
}

pub fn fair() -> World {
    let mut b = Build::default();
    b.ground([0.26, 0.20, 0.22], |x, z| {
        let r = x.hypot(z);
        let path = (r - 0.44).abs() < 0.045 || (x.abs() < 0.035 && z > 0.0) || (z.abs() < 0.035 && x < 0.0);
        let tile = ((x * 26.0).floor() + (z * 26.0).floor()).rem_euclid(2.0) * 0.14 + 0.86;
        (0.065, if path { shade([0.66, 0.52, 0.42], tile) } else { shade([0.20, 0.36, 0.24], tile) }, Kind::Still)
    });
    for z in [-0.045, 0.045] {
        for x in [-0.13, 0.13] {
            b.limb([WHEEL[0] + x, 0.06, WHEEL[2] + z], [WHEEL[0], WHEEL[1], WHEEL[2] + z], 0.009, [0.82, 0.84, 0.90]);
        }
    }
    b.block([WHEEL[0], 0.065, WHEEL[2]], (0.22, 0.02, 0.15), 0.0, |_, _, _| ([0.42, 0.34, 0.44], Kind::Still));
    b.glow([WHEEL[0], 0.20, WHEEL[2] + 0.12], [0.9, 0.5, 0.7]);

    let (x, z) = HORSES;
    b.tube([x, 0.065, z], (0.135, 0.135), 0.022, |u, _| (if (u * 24.0).fract() < 0.5 { [0.95, 0.74, 0.30] } else { [0.74, 0.18, 0.22] }, Kind::Still));
    b.tube([x, 0.087, z], (0.135, 0.0), 0.002, |_, _| ([0.74, 0.58, 0.44], Kind::Still));
    b.tube([x, 0.087, z], (0.024, 0.024), 0.13, |u, _| (if (u * 6.0).fract() < 0.5 { [0.98, 0.84, 0.46] } else { [0.95, 0.92, 0.86] }, Kind::Still));
    b.tube([x, 0.205, z], (0.155, 0.150), 0.022, |u, _| (if (u * 26.0).fract() < 0.5 { [1.1, 0.88, 0.48] } else { [0.80, 0.22, 0.26] }, Kind::Glow));
    b.tube([x, 0.227, z], (0.155, 0.0), 0.085, |u, _| (if (u * 12.0).fract() < 0.5 { [0.90, 0.22, 0.26] } else { [0.98, 0.94, 0.86] }, Kind::Still));
    b.ball([x, 0.320, z], 0.013, 1.0, -1.0, |_, _| ([1.1, 0.86, 0.36], Kind::Glow));
    b.glow([x, 0.16, z + 0.17], [1.1, 0.72, 0.34]);
    b.glow([x - 0.17, 0.16, z], [0.9, 0.58, 0.28]);

    b.tent([-0.16, 0.065, 0.26], 0.075, [0.16, 0.44, 0.76], [0.96, 0.94, 0.88]);
    b.tent([-0.42, 0.065, 0.20], 0.058, [0.92, 0.62, 0.14], [0.96, 0.94, 0.88]);
    b.tent([0.22, 0.065, -0.24], 0.085, [0.84, 0.18, 0.24], [0.98, 0.94, 0.86]);
    b.tent([0.02, 0.065, 0.48], 0.050, [0.28, 0.62, 0.38], [0.96, 0.94, 0.88]);

    let steps = 560;
    for i in 0..steps {
        let a = i as f32 / steps as f32 * TAU;
        let p = coaster(a);
        for side in [-0.016, 0.016] {
            b.add(near(p, a, 0.0, 0.0, side), [0.0, 1.0, 0.0], [0.96, 0.30, 0.28], Kind::Still);
            b.add(near(p, a, 0.0, -0.007, side), [0.0, 1.0, 0.0], [0.80, 0.20, 0.22], Kind::Still);
        }
        if i % 5 == 0 {
            b.add(p, [0.0, 1.0, 0.0], [0.80, 0.80, 0.86], Kind::Still);
        }
        if i % 16 == 0 {
            b.limb([p[0], 0.06, p[2]], [p[0], p[1] - 0.01, p[2]], 0.004, [0.76, 0.78, 0.88]);
        }
    }
    // Strings of lights between poles.
    let poles: Vec<V3> = (0..9).map(|i| ring(i as f32 / 9.0 * TAU + 0.2, 0.52, 0.20)).collect();
    let bulbs = [[1.0, 0.78, 0.36], [1.0, 0.36, 0.44], [0.38, 0.84, 1.0], [0.56, 1.0, 0.52]];
    for (i, p) in poles.iter().enumerate() {
        b.limb([p[0], 0.06, p[2]], *p, 0.005, [0.34, 0.30, 0.34]);
        let q = poles[(i + 1) % poles.len()];
        for k in 1..13 {
            let v = k as f32 / 13.0;
            let mut m = mix(*p, q, v);
            m[1] -= 0.05 * (v * PI).sin();
            for (dx, dy) in [(0.0, 0.0), (0.006, 0.0), (0.0, 0.006)] {
                b.add([m[0] + dx, m[1] + dy, m[2]], [0.0, 1.0, 0.0], bulbs[(i + k) % 4], Kind::Glow);
            }
        }
        b.glow([p[0] * 0.95, 0.15, p[2] * 0.95], [0.40, 0.28, 0.18]);
    }
    b.done([0.40, 0.37, 0.50], [0.32, 0.30, 0.42], [1.0, 0.74, 0.32], |t, out| {
        let r = 0.255;
        let on_wheel = |a: f32, r: f32, z: f32| [WHEEL[0] + a.cos() * r, WHEEL[1] + a.sin() * r, WHEEL[2] + z];
        let turn = t * 0.28;
        for z in [-0.026, 0.026] {
            for i in 0..190 {
                let a = i as f32 / 190.0 * TAU + turn;
                let chase = (i as f32 / 190.0 * 24.0 - t * 1.5).rem_euclid(3.0) as usize;
                let c = [[1.15, 0.46, 0.66], [1.15, 0.92, 0.52], [0.46, 0.86, 1.15]][chase.min(2)];
                put(out, on_wheel(a, r, z), c, 4, 1.0);
            }
            for i in 0..12 {
                let a = i as f32 / 12.0 * TAU + turn;
                stroke(out, on_wheel(a, 0.02, z), on_wheel(a, r, z), [0.70, 0.66, 0.82], 2, 1.0);
            }
        }
        for i in 0..12 {
            let p = on_wheel(i as f32 / 12.0 * TAU + turn, r, 0.0);
            let c = [[0.94, 0.30, 0.34], [0.98, 0.76, 0.28], [0.34, 0.72, 0.94], [0.52, 0.86, 0.46]][i % 4];
            for dx in -2..=2 {
                for dz in -2..=2 {
                    let (x, z) = (p[0] + dx as f32 * 0.008, p[2] + dz as f32 * 0.008);
                    for y in 0..3 {
                        put(out, [x, p[1] - 0.034 - y as f32 * 0.007, z], shade(c, 0.9 - 0.12 * y as f32), 4, 1.0);
                    }
                    put(out, [x, p[1] - 0.010, z], shade(c, 1.1), 4, 1.0);
                }
            }
        }
        for i in 0..8 {
            let a = i as f32 / 8.0 * TAU + t * 0.7;
            let y = 0.125 + 0.016 * (t * 2.6 + i as f32 * 1.6).sin();
            let o = [HORSES.0 + a.cos() * 0.098, y, HORSES.1 + a.sin() * 0.098];
            stroke(out, [o[0], 0.09, o[2]], [o[0], 0.205, o[2]], [0.98, 0.84, 0.46], 2, 1.0);
            let c = [[0.96, 0.94, 0.90], [0.62, 0.40, 0.26], [0.96, 0.70, 0.76], [0.60, 0.74, 0.92]][i % 4];
            stroke(out, near(o, a, -0.018, 0.0, 0.0), near(o, a, 0.018, 0.0, 0.0), c, 6, 1.0);
            stroke(out, near(o, a, 0.018, 0.0, 0.0), near(o, a, 0.028, 0.020, 0.0), c, 5, 1.0);
            for f in [-0.016, 0.016] {
                stroke(out, near(o, a, f, 0.0, 0.0), near(o, a, f * 1.5, -0.020, 0.0), c, 3, 1.0);
            }
        }
        for car in 0..5 {
            let a = t * 0.62 - car as f32 * 0.066;
            let (p, ahead) = (coaster(a), coaster(a + 0.02));
            let climb = (ahead[1] - p[1]) / 0.0137;
            for f in -2..=2 {
                for s in -1..=1 {
                    let f = f as f32 * 0.008;
                    let c = if car == 0 { [1.0, 0.82, 0.26] } else { [0.26, 0.56, 0.96] };
                    for u in 0..3 {
                        put(out, near(p, a, f, 0.008 + u as f32 * 0.007 + f * climb, s as f32 * 0.009), c, 4, 1.0);
                    }
                }
            }
            put(out, near(p, a, 0.0, 0.034, 0.0), [0.92, 0.68, 0.52], 5, 1.0);
        }
        for i in 0..46u32 {
            let way = if i % 2 == 0 { 1.0 } else { -1.0 };
            let a = hash(i + 10) * TAU + way * t * (0.02 + 0.03 * hash(i + 60));
            let step = (t * 7.0 + i as f32).sin().abs() * 0.003;
            person(out, ring(a, 0.41 + 0.07 * hash(i + 110), 0.067 + step), paint_fish(i), false);
        }
        for k in 0..3u32 {
            let clock = t / 3.3 + k as f32 / 3.0;
            let (id, age) = (clock as u32 * 13 + k, clock.fract());
            let at = [(hash(id) - 0.5) * 0.8, 0.66 + 0.10 * hash(id + 1), (hash(id + 2) - 0.5) * 0.6];
            let c = [[1.1, 0.42, 0.50], [0.46, 0.90, 1.15], [1.15, 0.88, 0.40], [0.80, 0.52, 1.15], [0.52, 1.1, 0.58]][(hash(id + 3) * 5.0) as usize];
            if age < 0.25 {
                for j in 0..7 {
                    let y = 0.07 + (at[1] - 0.07) * (age / 0.25) - j as f32 * 0.012;
                    put(out, [at[0], y.max(0.07), at[2]], [1.0, 0.86, 0.60], 3, 0.9 - 0.12 * j as f32);
                }
                continue;
            }
            let s = (age - 0.25) / 0.75;
            let far = 0.21 * (1.0 - (1.0 - s).powi(3));
            for i in 0..90 {
                let v = 1.0 - 2.0 * (i as f32 + 0.5) / 90.0;
                let q = (1.0 - v * v).sqrt();
                let (sn, co) = (i as f32 * 2.4).sin_cos();
                for (trail, dim) in [(1.0, 1.0), (0.90, 0.5), (0.80, 0.25)] {
                    let d = far * trail;
                    let p = [at[0] + q * co * d, at[1] + v * d - 0.09 * s * s, at[2] + q * sn * d];
                    put(out, p, c, 4, (1.0 - s).powf(0.7) * dim);
                }
            }
        }
    })
}

// ---- 10. A pagoda among cherry trees in blossom. ----

fn temple_floor(x: f32, z: f32) -> f32 {
    0.075 + 0.17 * smooth(0.52, 0.22, x.hypot(z + 0.20)) + 0.012 * noise(x, z)
}

pub fn temple() -> World {
    let mut b = Build::default();
    b.ground([0.38, 0.27, 0.22], |x, z| {
        let y = temple_floor(x, z);
        if x.abs() < 0.052 && z > -0.06 {
            let step = (z * 26.0).fract() < 0.22;
            return ((y / 0.012).round() * 0.012 + 0.004, shade([0.66, 0.63, 0.62], if step { 0.68 } else { 1.0 }), Kind::Still);
        }
        let spot = hash((x * 211.0) as i32 as u32 ^ ((z * 223.0) as i32 as u32) << 8);
        let grass = mix([0.30, 0.44, 0.20], [0.46, 0.56, 0.24], noise(x * 2.0, z * 2.0) * 0.5 + 0.5);
        // Petals lie in drifts, not everywhere.
        let drift = noise(x * 1.4 + 0.3, z * 1.4) * 0.5 + 0.5;
        (y, if spot > 1.0 - 0.45 * drift * drift { [0.97, 0.72, 0.80] } else { grass }, Kind::Still)
    });
    let (red, tile) = ([0.80, 0.20, 0.13], [0.22, 0.30, 0.34]);
    let z = -0.24;
    let mut y = temple_floor(0.0, z) - 0.01;
    b.taper([0.0, y, z], (0.32, 0.29), 0.035, 0.0, |_, _| ([0.62, 0.60, 0.60], Kind::Still));
    y += 0.035;
    for i in 0..5 {
        let w = 0.185 - 0.020 * i as f32;
        b.block([0.0, y, z], (w, 0.066, w), 0.0, |side, u, v| {
            let post = (u * 4.0).fract() < 0.20 || u > 0.97 || !(0.16..0.86).contains(&v);
            if side == 4 || post { (red, Kind::Still) } else { ([1.0, 0.78, 0.44], Kind::Glow) }
        });
        // Each roof turns up a little at its edge.
        b.taper([0.0, y + 0.066, z], (w + 0.085, w + 0.074), 0.006, 0.0, |_, _| ([0.88, 0.66, 0.30], Kind::Still));
        b.taper([0.0, y + 0.072, z], (w + 0.074, w - 0.025), 0.026, 0.0, |u, _| {
            (shade(tile, if (u * 16.0).fract() < 0.3 { 0.7 } else { 1.1 }), Kind::Still)
        });
        b.glow([0.0, y + 0.02, z + w * 0.5 + 0.06], [0.5, 0.30, 0.13]);
        y += 0.096;
    }
    b.limb([0.0, y, z], [0.0, y + 0.10, z], 0.006, [0.95, 0.74, 0.28]);
    for k in 0..4 {
        b.tube([0.0, y + 0.025 + 0.018 * k as f32, z], (0.017 - 0.003 * k as f32, 0.013 - 0.003 * k as f32), 0.006, |_, _| ([0.98, 0.78, 0.32], Kind::Still));
    }
    for z in [0.70, 0.56, 0.42, 0.28] {
        let y = temple_floor(0.0, z);
        let gate = [0.92, 0.27, 0.13];
        for x in [-0.075, 0.075] {
            b.limb([x, y - 0.01, z], [x * 0.92, y + 0.155, z], 0.010, gate);
        }
        b.limb([-0.088, y + 0.122, z], [0.088, y + 0.122, z], 0.007, gate);
        b.block([0.0, y + 0.155, z], (0.215, 0.016, 0.026), 0.0, |_, _, _| (gate, Kind::Still));
        b.block([0.0, y + 0.171, z], (0.235, 0.010, 0.032), 0.0, |_, _, _| ([0.16, 0.13, 0.15], Kind::Still));
    }
    for (i, (x, z, h)) in [
        (-0.32, 0.10, 0.30), (0.34, 0.06, 0.33), (-0.50, -0.26, 0.34), (0.50, -0.28, 0.31), (-0.22, 0.44, 0.25),
        (0.26, 0.42, 0.28), (-0.56, 0.24, 0.24), (0.60, 0.20, 0.23), (-0.24, -0.62, 0.27), (0.26, -0.62, 0.29),
    ]
    .into_iter()
    .enumerate()
    {
        let c = [[0.99, 0.68, 0.80], [1.0, 0.82, 0.88], [0.96, 0.56, 0.72]][i % 3];
        b.tree([x, temple_floor(x, z) - 0.005, z], h, c);
    }
    for (x, z) in [(-0.10, 0.04), (0.10, 0.04), (-0.12, 0.62), (0.12, 0.62)] {
        let y = temple_floor(x, z);
        b.tube([x, y, z], (0.012, 0.010), 0.05, |_, _| ([0.60, 0.58, 0.57], Kind::Still));
        b.block([x, y + 0.05, z], (0.028, 0.028, 0.028), 0.0, |_, _, _| ([1.0, 0.74, 0.36], Kind::Glow));
        b.tube([x, y + 0.078, z], (0.034, 0.003), 0.024, |_, _| ([0.52, 0.50, 0.50], Kind::Still));
        b.glow([x, y + 0.06, z], [0.6, 0.36, 0.14]);
    }
    b.done([0.45, 0.40, 0.48], [0.76, 0.62, 0.56], [1.0, 0.56, 0.68], |t, out| {
        for i in 0..110 {
            let mut p = falling(i, t, 0.055 + hash(i + 300) * 0.035, 0.62);
            p[0] += (t * 0.9 + i as f32).sin() * 0.055;
            p[2] += (t * 0.7 + i as f32 * 2.0).cos() * 0.045;
            if p[1] > temple_floor(p[0], p[2]) {
                put(out, p, mix([1.0, 0.66, 0.80], [1.0, 0.90, 0.94], hash(i + 70)), 4, 1.0);
            }
        }
        for i in 0..4 {
            let a = t * 0.20 - i as f32 * 0.17;
            let p = ring(a, 0.46 + 0.04 * (i % 2) as f32, 0.60 + 0.02 * (t * 0.8 + i as f32).sin());
            bird(out, p, a, t * 3.6 + i as f32, [0.98, 0.98, 1.0]);
        }
        for i in 0..5u32 {
            let k = (t * 0.018 + i as f32 * 0.21).fract();
            let z = 0.74 - k * 0.80;
            let x = if i % 2 == 0 { -0.022 } else { 0.022 };
            let hop = (t * 5.0 + i as f32).sin().abs() * 0.003;
            person(out, [x, temple_floor(x, z) + 0.010 + hop, z], paint_fish(i + 1), false);
        }
    })
}

// ---- 11. Tulip fields and windmills on a bright day. ----

/// Distance from the middle of the canal, across it.
fn across(x: f32, z: f32) -> f32 {
    z - 0.12 - 0.10 * (x * 3.0).sin()
}

const MILLS: [(f32, f32, f32, f32); 3] = [(-0.38, -0.34, 0.33, 0.5), (0.34, -0.42, 0.27, -0.3), (0.42, 0.46, 0.23, 0.2)];

pub fn tulips() -> World {
    let mut b = Build::default();
    b.ground([0.42, 0.29, 0.18], |x, z| {
        let v = across(x, z);
        if v.abs() < 0.055 {
            return (0.060, [0.16, 0.42, 0.62], Kind::Water);
        }
        let bank = smooth(0.055, 0.080, v.abs());
        let y = 0.060 + 0.025 * bank + 0.005 * noise(x, z);
        let by_mill = MILLS.iter().map(|m| (x - m.0).hypot(z - m.1)).fold(9.0, f32::min);
        let spot = hash((x * 105.0).round() as i32 as u32 ^ ((z * 105.0).round() as i32 as u32) << 9);
        let grass = mix([0.30, 0.52, 0.18], [0.44, 0.64, 0.24], spot);
        let by_house = (x + 0.02).hypot(z + 0.34) < 0.15;
        if v.abs() < 0.10 || by_mill < 0.125 || by_house || (x < -0.18 && z > 0.20) {
            return (y, grass, Kind::Still);
        }
        let row = (v / 0.078).floor();
        if (v / 0.078).rem_euclid(1.0) < 0.26 {
            return (y, shade(grass, 0.72), Kind::Still);
        }
        let c = [[0.92, 0.14, 0.16], [0.99, 0.80, 0.16], [0.96, 0.46, 0.68], [0.60, 0.26, 0.70], [0.98, 0.96, 0.92], [0.98, 0.48, 0.12]]
            [(row as i32).rem_euclid(6) as usize];
        (y + 0.010 + 0.012 * spot, if spot < 0.16 { shade(grass, 0.9) } else { c }, Kind::Still)
    });
    for (i, (x, z, h, face)) in MILLS.into_iter().enumerate() {
        let wall = [[0.94, 0.90, 0.82], [0.60, 0.36, 0.26], [0.92, 0.88, 0.80]][i];
        b.tube([x, 0.075, z], (h * 0.27, h * 0.15), h * 0.80, |u, v| {
            let pane = ((u - 0.25 + face / TAU).rem_euclid(0.5) - 0.0).abs() < 0.03 && ((v * 3.0).fract() - 0.5).abs() < 0.16;
            let trim = v > 0.96 || (0.30..0.335).contains(&v);
            (if pane || trim { [0.22, 0.34, 0.26] } else { wall }, Kind::Still)
        });
        b.ball([x, 0.075 + h * 0.80, z], h * 0.165, 0.9, 0.0, |_, _| ([0.36, 0.22, 0.17], Kind::Still));
    }
    b.house([-0.02, 0.083, -0.34], (0.17, 0.075, 0.11), 0.2, [0.92, 0.88, 0.80], [0.78, 0.28, 0.18]);
    b.house([-0.10, 0.083, -0.22], (0.08, 0.05, 0.07), 0.2, [0.70, 0.34, 0.24], [0.40, 0.26, 0.22]);
    for (x, z, h) in [(0.12, -0.24, 0.16), (-0.20, -0.62, 0.18), (0.08, -0.66, 0.16), (-0.66, 0.06, 0.15), (0.70, -0.16, 0.14)] {
        b.tree([x, 0.082, z], h, [0.36, 0.58, 0.20]);
    }
    for (i, (x, z)) in [(-0.34, 0.36), (-0.46, 0.28), (-0.28, 0.54), (-0.52, 0.42)].into_iter().enumerate() {
        let rot = i as f32 * 1.3;
        let hide = |u: f32, v: f32| if noise(u * 1.9 + i as f32, v * 1.9) > 0.05 { [0.12, 0.11, 0.12] } else { [0.95, 0.93, 0.90] };
        b.block([x, 0.105, z], (0.055, 0.030, 0.026), rot, |_, u, v| (hide(u, v), Kind::Still));
        let (s, c) = rot.sin_cos();
        b.block([x + c * 0.036, 0.120, z - s * 0.036], (0.020, 0.020, 0.018), rot, |_, _, _| ([0.95, 0.90, 0.86], Kind::Still));
        for (f, w) in [(-0.02, -0.008), (-0.02, 0.008), (0.02, -0.008), (0.02, 0.008)] {
            let (lx, lz) = (x + c * f + s * w, z - s * f + c * w);
            b.limb([lx, 0.082, lz], [lx, 0.106, lz], 0.004, [0.30, 0.26, 0.24]);
        }
    }
    b.done([0.52, 0.54, 0.58], [0.76, 0.70, 0.54], [1.0, 0.86, 0.52], |t, out| {
        for (i, (x, z, h, face)) in MILLS.into_iter().enumerate() {
            let (s, c) = face.sin_cos();
            let hub = [x + s * h * 0.21, 0.075 + h * 0.86, z + c * h * 0.21];
            let turn = t * (0.75 + 0.12 * i as f32) + i as f32;
            // `u` runs sideways and `v` up, in the plane that the sails turn in.
            let at = |u: f32, v: f32| [hub[0] + c * u, hub[1] + v, hub[2] - s * u];
            stroke(out, [x, hub[1], z], hub, [0.30, 0.20, 0.15], 6, 1.0);
            for k in 0..4 {
                let (sa, ca) = (turn + k as f32 * PI / 2.0).sin_cos();
                let len = h * 0.62;
                stroke(out, hub, at(ca * len, sa * len), [0.34, 0.22, 0.16], 4, 1.0);
                let n = (len / 0.009) as i32;
                for a in (n / 5)..=n {
                    for w in 1..=4 {
                        let (a2, w2) = (a as f32 * 0.009, w as f32 * h * 0.030);
                        let bar = a % 4 == 0 || w == 4;
                        let c = if bar { [0.62, 0.44, 0.30] } else { [0.99, 0.96, 0.88] };
                        put(out, at(ca * a2 - sa * w2, sa * a2 + ca * w2), c, 4, 1.0);
                    }
                }
            }
        }
        // A barge goes up the canal and back.
        let k = (t * 0.045).rem_euclid(2.0);
        let (x, way) = if k < 1.0 { (k * 1.2 - 0.6, 1.0) } else { (1.8 - k * 1.2, -1.0) };
        for f in -7..=7i32 {
            let px = x + f as f32 * 0.009;
            let mid = 0.12 + 0.10 * (px * 3.0).sin();
            for s in -2..=2i32 {
                if f.abs() > 5 && s.abs() > 1 {
                    continue;
                }
                let edge = s.abs() == 2 || f.abs() >= 6;
                put(out, [px, if edge { 0.080 } else { 0.074 }, mid + s as f32 * 0.009], if edge { [0.20, 0.36, 0.56] } else { [0.72, 0.52, 0.34] }, 5, 1.0);
                if (-4..=-1).contains(&(f * way as i32)) && s.abs() < 2 {
                    for u in 0..3 {
                        put(out, [px, 0.082 + u as f32 * 0.008, mid + s as f32 * 0.009], if u == 2 { [0.78, 0.24, 0.18] } else { [0.96, 0.94, 0.88] }, 4, 1.0);
                    }
                }
            }
        }
        for i in 0..26u32 {
            let home = falling(i, 0.0, 0.0, 0.0);
            let p = [
                home[0] * 0.9 + 0.05 * (t * 0.7 + i as f32).sin(),
                0.135 + 0.025 * (t * 1.6 + i as f32 * 2.0).sin(),
                home[2] * 0.9 + 0.05 * (t * 0.6 + i as f32 * 1.7).cos(),
            ];
            let open = 0.003 + 0.006 * (t * 9.0 + i as f32).sin().abs();
            let c = [[1.0, 0.92, 0.40], [1.0, 1.0, 1.0], [0.60, 0.80, 1.0]][i as usize % 3];
            put(out, [p[0] - open, p[1], p[2]], c, 3, 1.0);
            put(out, [p[0] + open, p[1], p[2]], c, 3, 1.0);
        }
        for i in 0..4u32 {
            let k = (t * 0.018 + i as f32 * 0.27).fract();
            let at = [k * 1.7 - 0.85, 0.62 + 0.07 * hash(i + 3), -0.35 + 0.24 * i as f32];
            let fade = (k * PI).sin().max(0.0).sqrt() * 0.30;
            for j in 0..34u32 {
                let (s, c) = (hash(i * 50 + j) * TAU).sin_cos();
                let r = hash(i * 70 + j).sqrt();
                let p = [at[0] + c * r * 0.13, at[1] + 0.035 * hash(i * 90 + j) * (1.0 - r), at[2] + s * r * 0.055];
                put(out, p, [0.98, 0.98, 1.0], 16 - (r * 6.0) as i32, fade);
            }
        }
    })
}

// ---- 12. A camp by a mountain lake, under northern lights. ----

const FIRE: (f32, f32) = (-0.24, 0.20);

fn lake(x: f32, z: f32) -> f32 {
    ((x - 0.24) / 1.25).hypot(z - 0.28) - 0.27 + 0.02 * noise(x * 1.5, z * 1.5)
}

fn camp_floor(x: f32, z: f32) -> f32 {
    let peak = (0.62 + 0.38 * (x * 7.0 + 0.6).sin()).max(0.2) * (0.80 + 0.20 * (x * 19.0 + z * 9.0).sin());
    let land = 0.085 + 0.012 * noise(x, z) + 0.36 * peak * smooth(-0.24, -0.58, z);
    0.062 + (land - 0.062) * smooth(0.0, 0.06, lake(x, z))
}

pub fn camp() -> World {
    let mut b = Build::default();
    b.ground([0.24, 0.20, 0.20], |x, z| {
        let edge = lake(x, z);
        if edge < 0.0 {
            return (0.062, mix([0.10, 0.36, 0.34], [0.05, 0.18, 0.28], smooth(0.0, -0.2, edge)), Kind::Water);
        }
        let y = camp_floor(x, z);
        let spot = hash((x * 211.0) as i32 as u32 ^ ((z * 223.0) as i32 as u32) << 8);
        let grass = mix([0.14, 0.26, 0.17], [0.24, 0.36, 0.20], spot);
        let rock = mix([0.30, 0.32, 0.40], [0.42, 0.44, 0.52], spot);
        let snow = smooth(0.25, 0.31, y + 0.03 * noise(x * 3.0, z * 3.0));
        (y, mix(mix(grass, rock, smooth(0.13, 0.19, y)), [0.90, 0.95, 1.0], snow), Kind::Still)
    });
    let (fx, fz) = FIRE;
    let y = camp_floor(fx, fz);
    for i in 0..5 {
        let (s, c) = (i as f32 * 1.257).sin_cos();
        b.limb([fx + c * 0.030, y, fz + s * 0.030], [fx, y + 0.030, fz], 0.006, [0.34, 0.20, 0.12]);
    }
    for i in 0..9 {
        let (s, c) = (i as f32 * 0.698).sin_cos();
        b.ball([fx + c * 0.046, y + 0.004, fz + s * 0.046], 0.010, 0.8, -0.2, |_, _| ([0.42, 0.42, 0.45], Kind::Still));
    }
    b.glow([fx, y + 0.07, fz], [2.2, 1.0, 0.32]);
    for (x, z, rot, c) in [(-0.46, 0.10, 0.9, [0.96, 0.52, 0.16]), (-0.36, 0.40, -0.5, [0.24, 0.60, 0.72])] {
        let y = camp_floor(x, z) - 0.004;
        b.roof([x, y, z], (0.15, 0.105, 0.135), rot, c, [1.05, 0.80, 0.42]);
        b.glow([x + rot.sin() * 0.05, y + 0.14, z + rot.cos() * 0.09], shade(c, 1.2));
    }
    for i in 0..130u32 {
        let (s, c) = (hash(i + 400) * TAU).sin_cos();
        let r = 0.74 * hash(i + 500).sqrt();
        let (x, z) = (c * r, s * r);
        let open = (x - fx).hypot(z - fz) < 0.30 || lake(x, z) < 0.05 || camp_floor(x, z) > 0.21;
        if !open {
            b.fir([x, camp_floor(x, z) - 0.005, z], 0.13 + 0.11 * hash(i + 600), [0.08, 0.20, 0.17], [0.16, 0.34, 0.26]);
        }
    }
    b.done([0.36, 0.42, 0.54], [0.34, 0.48, 0.52], [0.28, 1.0, 0.62], |t, out| {
        stars(t, out, 60);
        for k in 0..3 {
            let kf = k as f32;
            for i in 0..84 {
                let s = i as f32 / 83.0;
                let x = (s - 0.5) * 1.5;
                let z = -0.42 + 0.26 * kf + 0.10 * (s * 7.0 + t * 0.28 + kf * 2.0).sin();
                if x.hypot(z) > 0.86 {
                    continue;
                }
                let low = 0.50 + 0.05 * kf + 0.035 * (s * 6.0 - t * 0.35 + kf).sin();
                let bright = 0.55 + 0.45 * (s * 23.0 + t * 0.9 + kf * 3.0).sin() * (s * 9.0 - t * 0.5).cos();
                let ends = (s * PI).sin().max(0.0).sqrt();
                for j in 0..11 {
                    let v = j as f32 / 10.0;
                    let c = mix([0.25, 1.05, 0.55], [0.62, 0.32, 1.0], smooth(0.25, 1.0, v));
                    let alpha = 0.22 * bright * ends * (1.0 - v).powf(1.2) * smooth(-0.1, 0.12, v);
                    put(out, [x, low + v * 0.24, z], c, 7, alpha);
                }
            }
        }
        // Its light on the water.
        for i in 0..70u32 {
            let (x, z) = (0.24 + (hash(i) - 0.5) * 0.62, 0.28 + (hash(i + 90) - 0.5) * 0.48);
            if lake(x, z) < -0.02 {
                let k = (t * 0.9 + i as f32 * 1.7).sin().max(0.0);
                for d in -2..=2 {
                    put(out, [x + d as f32 * 0.008, 0.064, z], [0.34, 0.95, 0.62], 4, 0.34 * k);
                }
            }
        }
        let base = camp_floor(FIRE.0, FIRE.1) + 0.012;
        for i in 0..46u32 {
            let k = (t * 1.5 + hash(i)).fract();
            let wide = 0.024 * (1.0 - k);
            let p = [FIRE.0 + (hash(i + 40) - 0.5) * 2.0 * wide + 0.004 * (t * 9.0 + i as f32).sin(), base + k * 0.075, FIRE.1 + (hash(i + 80) - 0.5) * 2.0 * wide];
            put(out, p, mix([1.25, 0.98, 0.46], [1.0, 0.26, 0.05], k), 8 - (k * 5.0) as i32, 0.9 * (1.0 - k * 0.6));
        }
        for i in 0..14u32 {
            let k = (t * 0.45 + hash(i + 200)).fract();
            let p = [FIRE.0 + 0.03 * (t * 1.3 + i as f32 * 2.0).sin() * k, base + 0.05 + k * 0.24, FIRE.1 + 0.03 * (t + i as f32).cos() * k];
            put(out, p, [1.1, 0.60, 0.18], 3, 1.0 - k);
        }
        for (i, a) in [0.3f32, 1.5, 5.2].into_iter().enumerate() {
            let (x, z) = (FIRE.0 + a.cos() * 0.095, FIRE.1 + a.sin() * 0.095);
            let y = camp_floor(x, z) - 0.012 + 0.0015 * (t * 1.4 + i as f32).sin();
            person(out, [x, y, z], [[0.86, 0.26, 0.20], [0.94, 0.76, 0.28], [0.30, 0.52, 0.86]][i], false);
        }
        // Canoe.
        let a = t * 0.10;
        let o = [0.26 + 0.17 * a.cos(), 0.070 + 0.002 * (t * 1.7).sin(), 0.28 + 0.12 * a.sin()];
        for f in -8..=8i32 {
            let v = f as f32 / 8.0;
            for s in [-1.0, 1.0] {
                let p = near(o, a, v * 0.062, 0.006 + 0.012 * v.abs().powi(3), s * 0.013 * (1.0 - v * v));
                put(out, p, [0.82, 0.26, 0.16], 4, 1.0);
            }
            put(out, near(o, a, v * 0.052, 0.0, 0.0), [0.48, 0.24, 0.15], 5, 1.0);
        }
        person(out, near(o, a, -0.018, -0.006, 0.0), [0.94, 0.72, 0.26], false);
    })
}

// ---- 13. A castle with a moat, and its dragon. ----

fn castle_floor(x: f32, z: f32) -> f32 {
    let r = x.hypot(z);
    let hills = 0.090 + 0.030 * (noise(x * 0.8, z * 0.8) + 0.4) * smooth(0.52, 0.66, r);
    let dip = smooth(0.40, 0.43, r) * smooth(0.52, 0.49, r);
    hills + 0.02 * smooth(0.42, 0.38, r) - 0.035 * dip
}

pub fn castle() -> World {
    let mut b = Build::default();
    b.ground([0.40, 0.28, 0.20], |x, z| {
        let (r, y) = (x.hypot(z), castle_floor(x, z));
        if (0.415..0.505).contains(&r) {
            return (0.062, [0.13, 0.36, 0.46], Kind::Water);
        }
        let spot = hash((x * 211.0) as i32 as u32 ^ ((z * 223.0) as i32 as u32) << 8);
        let road = (x - 0.05 * ((z - 0.5) * 9.0).sin() * smooth(0.5, 0.7, z)).abs() < 0.034 && z > 0.2;
        let yard = x.abs() < 0.24 && z.abs() < 0.24;
        let grass = mix([0.30, 0.46, 0.17], [0.46, 0.58, 0.22], spot);
        (y, if road || yard { mix([0.62, 0.52, 0.38], [0.72, 0.62, 0.47], spot) } else { grass }, Kind::Still)
    });
    let stone = |u: f32, v: f32, w: f32, h: f32| {
        let row = (v * h / 0.022).floor();
        let joint = (v * h / 0.022).fract() < 0.2 || (u * w / 0.040 + row * 0.5).fract() < 0.12;
        shade([0.70, 0.66, 0.62], if joint { 0.72 } else { 1.0 })
    };
    let half = 0.235;
    for i in 0..4 {
        let (s, c) = (i as f32 * PI / 2.0).sin_cos();
        let at = [s * half, 0.10, c * half];
        let rot = i as f32 * PI / 2.0;
        b.block(at, (half * 2.0, 0.115, 0.030), rot, |_, u, v| (stone(u, v, half * 2.0, 0.115), Kind::Still));
        for k in 0..9 {
            let a = (k as f32 / 8.0 - 0.5) * (half * 2.0 - 0.09);
            b.block([at[0] + c * a, 0.215, at[2] - s * a], (0.024, 0.020, 0.030), rot, |_, _, _| ([0.74, 0.70, 0.66], Kind::Still));
        }
    }
    let tower = |b: &mut Build, x: f32, z: f32, r: f32, y: f32, h: f32, roof: V3| {
        b.tube([x, y, z], (r, r * 0.94), h, |u, v| {
            let slit = (u * 4.0 + 0.5).fract() < 0.10 && (v * h / 0.09).fract() > 0.55 && v > 0.3;
            if slit { ([1.0, 0.72, 0.34], Kind::Glow) } else { (stone(u, v, TAU * r, h), Kind::Still) }
        });
        b.tube([x, y + h, z], (r * 1.20, r * 1.20), 0.022, |u, _| {
            (shade([0.74, 0.70, 0.66], if (u * 9.0).fract() < 0.4 { 0.62 } else { 1.0 }), Kind::Still)
        });
        b.tube([x, y + h + 0.022, z], (r * 1.28, 0.0), r * 2.7, |_, v| (shade(roof, 0.85 + 0.3 * ((v * 14.0).fract())), Kind::Still));
    };
    let (blue, red) = ([0.20, 0.32, 0.58], [0.72, 0.20, 0.17]);
    for (x, z) in [(-half, -half), (half, -half), (-half, half), (half, half)] {
        tower(&mut b, x, z, 0.052, 0.095, 0.185, blue);
    }
    b.block([0.0, 0.10, -0.06], (0.20, 0.23, 0.17), 0.0, |side, u, v| {
        let pane = side < 4 && ((u * 3.0).fract() - 0.5).abs() < 0.13 && ((v * 3.0).fract() - 0.55).abs() < 0.24;
        if pane { ([1.0, 0.74, 0.36], Kind::Flicker) } else { (stone(u, v, 0.20, 0.23), Kind::Still) }
    });
    b.roof([0.0, 0.33, -0.06], (0.21, 0.075, 0.19), 0.0, blue, [0.70, 0.66, 0.62]);
    tower(&mut b, 0.10, -0.13, 0.040, 0.10, 0.36, red);
    tower(&mut b, -0.10, 0.02, 0.032, 0.10, 0.28, red);
    b.block([0.0, 0.10, half + 0.012], (0.12, 0.155, 0.065), 0.0, |side, u, v| {
        let arch = side == 0 && (u - 0.5).abs() < 0.24 && v < 0.60 - (u - 0.5).powi(2) * 3.0;
        let grate = arch && ((u * 14.0).fract() < 0.35 || (v * 12.0).fract() < 0.3);
        (if grate { [0.40, 0.28, 0.16] } else if arch { [0.10, 0.07, 0.06] } else { stone(u, v, 0.12, 0.155) }, Kind::Still)
    });
    for x in [-0.045, 0.045] {
        b.ball([x, 0.20, half + 0.052], 0.011, 1.2, -1.0, |_, _| ([1.2, 0.72, 0.26], Kind::Glow));
        b.glow([x, 0.20, half + 0.08], [0.8, 0.42, 0.14]);
    }
    b.block([0.0, 0.082, 0.46], (0.072, 0.012, 0.15), 0.0, |_, _, v| {
        (shade([0.50, 0.33, 0.20], if (v * 12.0).fract() < 0.25 { 0.6 } else { 1.0 }), Kind::Still)
    });
    b.glow([0.0, 0.16, 0.08], [0.8, 0.46, 0.18]);
    for (i, (x, z)) in [(0.30, 0.56), (0.44, 0.44), (-0.26, 0.60), (-0.44, 0.46), (0.58, 0.24)].into_iter().enumerate() {
        let wall = [[0.90, 0.82, 0.66], [0.80, 0.66, 0.50]][i % 2];
        b.house([x, castle_floor(x, z) - 0.006, z], (0.085, 0.045, 0.062), i as f32 * 0.9, wall, [0.66, 0.44, 0.22]);
        b.glow([x, castle_floor(x, z) + 0.03, z + 0.06], [0.4, 0.24, 0.10]);
    }
    for i in 0..26u32 {
        let a = 2.0 + hash(i + 30) * 4.9;
        let r = 0.57 + 0.15 * hash(i + 60);
        let (x, z) = (a.cos() * r, a.sin() * r);
        if z > 0.15 {
            continue;
        }
        b.tree([x, castle_floor(x, z) - 0.004, z], 0.11 + 0.07 * hash(i + 90), mix([0.22, 0.42, 0.16], [0.44, 0.54, 0.18], hash(i + 120)));
    }
    b.done([0.42, 0.38, 0.46], [0.84, 0.60, 0.42], [1.0, 0.50, 0.20], |t, out| {
        for (x, y, z, c) in [
            (-0.235, 0.44, -0.235, [0.90, 0.24, 0.18]), (0.235, 0.44, -0.235, [0.90, 0.24, 0.18]),
            (-0.235, 0.44, 0.235, [0.90, 0.24, 0.18]), (0.235, 0.44, 0.235, [0.90, 0.24, 0.18]),
            (0.10, 0.59, -0.13, [0.98, 0.78, 0.24]), (-0.10, 0.488, 0.02, [0.98, 0.78, 0.24]),
        ] {
            stroke(out, [x, y - 0.01, z], [x, y + 0.062, z], [0.40, 0.32, 0.28], 2, 1.0);
            for i in 0..8 {
                let v = i as f32 / 7.0;
                let blow = (t * 4.5 - v * 4.0 + x * 9.0).sin() * 0.007 * v;
                for j in 0..=((1.0 - v) * 4.0) as i32 {
                    put(out, [x + 0.006 + v * 0.052, y + 0.056 - j as f32 * 0.007 - v * 0.008 + blow, z + blow], c, 4, 1.0);
                }
            }
        }
        // The dragon circles the keep. Every nine seconds it breathes fire.
        let a = t * 0.36;
        let spine = |k: f32| {
            let b = a - k * 0.030;
            (ring(b, 0.47 + 0.02 * (b * 3.0).sin(), 0.655 + 0.035 * (b * 2.0).sin() + 0.010 * (t * 3.0 - k * 0.45).sin()), b)
        };
        let (hide, light) = ([0.16, 0.50, 0.30], [0.72, 0.84, 0.36]);
        for k in 0..36 {
            let (p, b) = spine(k as f32 * 0.7);
            let v = k as f32 / 35.0;
            let size = 4.0 + 13.0 * (smooth(0.0, 0.22, v) * smooth(1.0, 0.25, v)).sqrt();
            put(out, p, hide, size as i32, 1.0);
            put(out, near(p, b, 0.0, -size * 0.0011, 0.0), light, (size * 0.6) as i32, 1.0);
            if k % 3 == 0 && k > 2 {
                put(out, near(p, b, 0.0, size * 0.0022, 0.0), [0.92, 0.62, 0.20], 4, 1.0);
            }
        }
        let (neck, b) = spine(0.0);
        let head = near(neck, b, 0.022, 0.012, 0.0);
        stroke(out, near(neck, b, 0.0, 0.006, 0.0), head, hide, 9, 1.0);
        stroke(out, head, near(head, b, 0.026, -0.005, 0.0), hide, 7, 1.0);
        for s in [-0.010, 0.010] {
            put(out, near(head, b, 0.008, 0.012, s), [1.2, 0.90, 0.25], 3, 1.0);
            stroke(out, near(head, b, -0.004, 0.010, s), near(head, b, -0.026, 0.028, s * 1.6), [0.92, 0.84, 0.66], 3, 1.0);
        }
        let (back, b) = spine(7.0);
        let beat = (t * 4.2).sin() * 0.75 + 0.18;
        for side in [-1.0, 1.0] {
            for i in 0..11 {
                let rib = i as f32 / 10.0;
                for j in 1..=17 {
                    let v = j as f32 / 17.0;
                    // The rear edge is scalloped between the fingers.
                    let reach = 0.215 * (1.0 - 0.42 * rib) * (0.90 + 0.10 * (rib * PI * 6.0).cos());
                    let lift = (beat * v).sin() * reach * v + 0.012;
                    let p = near(back, b, 0.030 - rib * 0.105 * (0.35 + v * 0.65), lift, side * reach * v * (beat * 0.5).cos());
                    let bone = i % 3 == 0;
                    put(out, p, if bone { shade(hide, 0.8) } else { mix([0.74, 0.40, 0.16], [0.90, 0.60, 0.22], v) }, 5, 1.0);
                }
            }
        }
        let breath = t % 9.0;
        if breath < 2.6 {
            for i in 0..70u32 {
                let k = (t * 1.9 + hash(i)).fract();
                let on = smooth(0.0, 0.3, breath) * smooth(2.6, 2.1, breath);
                let wide = 0.055 * k;
                let p = near(head, b, 0.03 + k * 0.24, -k * 0.10 + (hash(i + 7) - 0.5) * wide, (hash(i + 17) - 0.5) * wide);
                put(out, p, mix([1.3, 1.05, 0.50], [1.0, 0.24, 0.05], k), 5 + (k * 11.0) as i32, 0.62 * (1.0 - k) * on);
            }
        }
    })
}

// ---- 14. An open-air concert. The lights and bars move by themselves, not with the song. ----

pub fn concert() -> World {
    let mut b = Build::default();
    b.ground([0.16, 0.14, 0.20], |x, z| {
        let aisle = x.abs() < 0.030 && z > -0.14;
        let tile = ((x * 18.0).floor() + (z * 18.0).floor()).rem_euclid(2.0) * 0.16 + 0.84;
        (0.055, shade(if aisle { [0.34, 0.30, 0.42] } else { [0.20, 0.19, 0.27] }, tile), Kind::Still)
    });
    b.block([0.0, 0.05, -0.42], (0.82, 0.075, 0.30), 0.0, |side, u, v| {
        let edge = side == 0 && (0.70..0.86).contains(&v);
        if edge { ([0.95, 0.30, 0.90], Kind::Glow) } else if side == 4 {
            (shade([0.36, 0.29, 0.30], if (u * 22.0).fract() < 0.15 { 0.7 } else { 1.0 }), Kind::Still)
        } else { ([0.13, 0.12, 0.17], Kind::Still) }
    });
    b.block([0.0, 0.14, -0.555], (0.70, 0.34, 0.022), 0.0, |_, _, _| ([0.07, 0.06, 0.11], Kind::Still));
    let steel = [0.58, 0.58, 0.66];
    for x in [-0.40, 0.40] {
        for z in [-0.29, -0.55] {
            for (dx, dz) in [(-0.012, 0.0), (0.012, 0.0), (0.0, 0.016)] {
                b.limb([x + dx, 0.06, z + dz], [x + dx, 0.54, z + dz], 0.0035, steel);
            }
            for k in 0..15 {
                let y = 0.07 + k as f32 * 0.032;
                b.limb([x - 0.012, y, z], [x + 0.012, y + 0.03, z], 0.003, steel);
            }
        }
        b.limb([x, 0.54, -0.55], [x, 0.54, -0.29], 0.007, steel);
        // Speakers with their cones towards the crowd.
        for level in 0..3 {
            let y = 0.125 + level as f32 * 0.085;
            b.block([x * 1.02, y, -0.335], (0.085, 0.080, 0.070), 0.0, |side, u, v| {
                let r = ((u - 0.5) * 1.05).hypot(v - 0.5);
                let c = if side == 0 && r < 0.12 { [0.66, 0.64, 0.72] } else if side == 0 && r < 0.38 { [0.22, 0.21, 0.27] } else { [0.10, 0.10, 0.13] };
                (c, Kind::Still)
            });
        }
    }
    for z in [-0.29, -0.55] {
        for y in [0.53, 0.55] {
            b.limb([-0.40, y, z], [0.40, y, z], 0.004, steel);
        }
        for k in 0..25 {
            let x = -0.40 + k as f32 / 25.0 * 0.80;
            b.limb([x, 0.53, z], [x + 0.032, 0.55, z], 0.003, steel);
        }
    }
    for k in 0..7 {
        let x = -0.33 + 0.11 * k as f32;
        b.ball([x, 0.518, -0.285], 0.014, 1.0, -1.0, |_, v| if v < 0.0 { ([1.1, 1.0, 0.9], Kind::Glow) } else { (steel, Kind::Still) });
    }
    for (x, c) in [(-0.26, [1.1, 0.25, 0.80]), (0.0, [0.50, 0.45, 1.2]), (0.26, [0.2, 0.80, 1.1])] {
        b.glow([x, 0.20, -0.25], c);
        b.glow([x, 0.28, -0.42], shade(c, 0.8));
    }
    // Drums.
    let drum = |b: &mut Build, x: f32, y: f32, z: f32, r: f32, h: f32| {
        b.tube([x, y, z], (r, r), h, |_, v| (if v > 0.85 { [0.92, 0.92, 0.94] } else { [0.84, 0.16, 0.24] }, Kind::Still));
        b.tube([x, y + h, z], (r, 0.0), 0.001, |_, _| ([0.94, 0.93, 0.90], Kind::Still));
    };
    b.block([0.0, 0.125, -0.47], (0.18, 0.022, 0.12), 0.0, |_, _, _| ([0.20, 0.18, 0.25], Kind::Still));
    drum(&mut b, 0.0, 0.147, -0.445, 0.024, 0.036);
    drum(&mut b, -0.044, 0.160, -0.45, 0.017, 0.020);
    drum(&mut b, 0.044, 0.160, -0.45, 0.017, 0.020);
    for x in [-0.068, 0.068] {
        b.limb([x, 0.147, -0.455], [x, 0.200, -0.455], 0.003, steel);
        b.tube([x, 0.200, -0.455], (0.021, 0.0), 0.004, |_, _| ([0.98, 0.80, 0.34], Kind::Still));
    }
    b.limb([-0.62, 0.105, -0.115], [0.62, 0.105, -0.115], 0.005, steel);
    b.limb([-0.62, 0.080, -0.115], [0.62, 0.080, -0.115], 0.004, steel);
    b.done([0.32, 0.28, 0.46], [0.22, 0.20, 0.34], [0.66, 0.32, 1.0], |t, out| {
        let hue = |k: f32| -> V3 { std::array::from_fn(|i| 0.62 + 0.52 * (k * TAU + i as f32 * 2.1).cos()) };
        for i in 0..26 {
            let f = i as f32;
            let beat = (1.0 - (t * 2.0).fract()).powi(2) * (0.35 + 0.65 * hash(i as u32));
            let level = 0.18 + 0.34 * ((t * 3.1 + f * 0.9).sin() * (t * 1.7 + f * 0.37).cos()).abs() + 0.48 * beat;
            let x = -0.3125 + f * 0.025;
            for j in 0..(level * 21.0) as i32 {
                let c = hue(0.80 - j as f32 / 34.0 + t * 0.03);
                for dx in [-0.005, 0.005] {
                    for z in [-0.539, -0.571] {
                        put(out, [x + dx, 0.158 + j as f32 * 0.0150, z], c, 5, 1.0);
                    }
                }
            }
        }
        for i in 0..260u32 {
            let (x, z) = (hash(i + 5) * 1.5 - 0.75, hash(i + 305) * 0.90 - 0.09);
            if x.hypot(z) > 0.76 || x.abs() < 0.035 {
                continue;
            }
            let jump = (t * TAU + hash(i + 605) * 1.6).sin().max(0.0) * 0.020;
            let p = [x, 0.057 + jump, z];
            person(out, p, shade(paint_fish(i), 0.62), i % 3 == 0);
            if i % 9 == 0 {
                put(out, [x + 0.016, p[1] + 0.062, z], [1.1, 1.1, 1.2], 4, 0.5 + 0.5 * (t * 1.3 + i as f32).sin());
            }
        }
        for (i, (x, z)) in [(0.0, -0.335), (-0.17, -0.36), (0.17, -0.36), (0.0, -0.495)].into_iter().enumerate() {
            let hop = (t * TAU + i as f32).sin().abs() * 0.007;
            let y = if i == 3 { 0.150 } else { 0.128 + hop };
            person(out, [x, y, z], [[0.98, 0.84, 0.30], [0.90, 0.24, 0.34], [0.30, 0.70, 0.96], [0.92, 0.92, 0.95]][i], i == 0 && (t * 0.4).sin() > 0.3);
            if i == 1 || i == 2 {
                stroke(out, [x - 0.024, y + 0.012, z + 0.010], [x + 0.034, y + 0.030, z + 0.010], [0.96, 0.60, 0.18], 4, 1.0);
            }
        }
        stroke(out, [0.0, 0.126, -0.312], [0.0, 0.166, -0.316], steel_shine(), 2, 1.0);
        for k in 0..7 {
            let f = k as f32;
            let from = [-0.33 + 0.11 * f, 0.51, -0.285];
            let swing = (t * 0.9 + f * 0.8).sin() * 0.42;
            let to = [from[0] + swing, 0.06, 0.18 + 0.24 * (t * 0.7 + f * 1.3).cos()];
            let c = hue(f / 7.0 + t * 0.06);
            for i in 0..56 {
                let v = i as f32 / 55.0;
                put(out, mix(from, to, v), c, 4 + (v * 17.0) as i32, 0.16 * (1.0 - v * 0.75));
            }
        }
        for i in 0..70 {
            let mut p = falling(i, t, 0.10 + 0.06 * hash(i + 300), 0.66);
            p[0] += (t * 2.0 + i as f32).sin() * 0.02;
            if p[1] > 0.06 && p[2] > -0.2 {
                put(out, p, hue(hash(i + 40)), 3, 0.4 + 0.6 * (t * 6.0 + i as f32).sin().abs());
            }
        }
    })
}

fn steel_shine() -> V3 {
    [0.86, 0.86, 0.92]
}
