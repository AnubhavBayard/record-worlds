//! The record player, its table and its lamp.
//!
//! Everything that stands still is painted once, at the start. Each pixel gets two values: what it
//! shows by itself, and how much of the lamp's light it gives back. So the lamp can change colour
//! with the world and the wood, the metal and the vinyl all follow. Only the tonearm moves.

use crate::draw::{dot, hash, mix, screen, smooth, unit, COS, CX, CY, R, SH, SIN, SUN, SW, V3};
use crate::room::Room;
use std::f32::consts::{PI, TAU};

/// The record lies at height 0. Everything below it has a negative height.
const PLATTER: f32 = 1.045;
const TOP: f32 = -0.112;
const FOOT: f32 = -0.262;
pub const TABLE: f32 = -0.300;
/// How far back the table reaches.
pub const BACK: f32 = -1.62;
/// The wooden body: middle in x, half its width and depth, and how round its corners are.
const BODY: (f32, f32, f32, f32) = (0.165, 1.335, 1.16, 0.13);
const PIVOT: V3 = [1.26, 0.105, -0.66];
const ARM: f32 = 1.24;
const STROBE: (f32, f32) = (-0.80, 0.80);

/// Where the round lamp stands, and the higher point that its light is worked out from.
pub const LAMP: V3 = [1.30, 0.06, -1.48];
const LIGHT: V3 = [1.30, 0.80, -1.48];
const VIEW: V3 = [0.0, SIN, COS];

/// A colour with its shine: how strong, how small the highlight, and whether it takes the colour.
pub struct Finish {
    c: V3,
    shine: f32,
    tight: f32,
    metal: f32,
}

const CHROME: Finish = Finish { c: [0.80, 0.80, 0.84], shine: 1.5, tight: 34.0, metal: 0.3 };
const STEEL: Finish = Finish { c: [0.42, 0.42, 0.45], shine: 0.8, tight: 22.0, metal: 0.5 };
const DARK: Finish = Finish { c: [0.085, 0.085, 0.095], shine: 0.35, tight: 26.0, metal: 0.0 };
const ORANGE: Finish = Finish { c: [0.92, 0.42, 0.12], shine: 0.6, tight: 26.0, metal: 0.0 };
const BRASS: Finish = Finish { c: [0.86, 0.62, 0.26], shine: 0.9, tight: 20.0, metal: 0.8 };

/// What a surface shows by itself, and what it gives back of the lamp. `sun` and `lamp` say how
/// much of each light reaches it.
fn lit(p: V3, n: V3, m: &Finish, sun: f32, lamp: f32) -> (V3, V3) {
    let half = |l: V3| unit([l[0] + VIEW[0], l[1] + VIEW[1], l[2] + VIEW[2]]);
    let key = dot(n, SUN).max(0.0) * sun;
    let key_shine = dot(n, half(SUN)).max(0.0).powf(m.tight) * m.shine * sun;
    let to = [LIGHT[0] - p[0], LIGHT[1] - p[1], LIGHT[2] - p[2]];
    let near = 1.9 / (0.6 + dot(to, to)) * lamp;
    let to = unit(to);
    let (soft, sharp) = (dot(n, to).max(0.0) * near, dot(n, half(to)).max(0.0).powf(m.tight) * m.shine * near);
    let tint = mix([1.0; 3], m.c, m.metal);
    (
        std::array::from_fn(|k| m.c[k] * (0.13 + 0.42 * key) + tint[k] * key_shine * 0.26),
        std::array::from_fn(|k| m.c[k] * soft * 1.15 + tint[k] * sharp * 0.9),
    )
}

/// Distance to the edge of the body seen from above (negative is inside), and the way outwards.
fn edge(x: f32, z: f32) -> (f32, V3) {
    let (mid, wide, deep, round) = BODY;
    let (qx, qz) = ((x - mid).abs() - (wide - round), z.abs() - (deep - round));
    let far = qx.max(0.0).hypot(qz.max(0.0)) + qx.max(qz).min(0.0) - round;
    let (ox, oz) = if qx > 0.0 && qz > 0.0 { (qx, qz) } else if qx > qz { (1.0, 0.0) } else { (0.0, 1.0) };
    (far, unit([ox * (x - mid).signum(), 0.0, oz * z.signum()]))
}

/// Whether light coming from `to` reaches `p` past the body, the platter and the arm's base.
fn reaches(p: V3, to: V3) -> bool {
    (1..=14).all(|i| {
        let q = mix(p, to, (i as f32 / 14.0).powi(2) + 0.004);
        let (r, a) = (q[0].hypot(q[2]), (q[0] - PIVOT[0]).hypot(q[2] - PIVOT[2]));
        q[1] > 0.04 || !((q[1] < 0.0 && r < PLATTER) || (q[1] < TOP - 0.002 && edge(q[0], q[2]).0 < 0.0) || a < 0.085 || (a < 0.14 && q[1] < -0.07))
    })
}

/// The share of the sun and of the lamp that arrives, with soft edges.
fn light_at(p: V3) -> (f32, f32) {
    let (mut sun, mut lamp) = (0.0, 0.0);
    for (a, b) in [(-1.0, -0.4), (0.4, -1.0), (1.0, 0.4), (-0.4, 1.0)] {
        let far = [p[0] + SUN[0] * 1.6 + a * 0.16, p[1] + SUN[1] * 1.6, p[2] + SUN[2] * 1.6 + b * 0.16];
        sun += reaches(p, far) as u8 as f32 * 0.25;
        lamp += reaches(p, [LIGHT[0] + a * 0.13, LIGHT[1] + b * 0.13, LIGHT[2]]) as u8 as f32 * 0.25;
    }
    (sun, lamp)
}

/// Walnut, with the grain running from left to right.
fn walnut(x: f32, z: f32) -> V3 {
    let bend = 0.10 * (x * 1.7 + z * 2.3).sin() + 0.04 * (x * 4.9 - z * 3.1).sin();
    let rings = ((z + bend) * 52.0 + 2.0 * (x * 0.9 + z * 5.0).sin()).sin() * 0.5 + 0.5;
    let pore = hash(((z + bend * 0.6) * 95.0).floor() as i32 as u32 ^ ((x * 5.0 + (z * 37.0).sin()).floor() as i32 as u32) << 12);
    mix([0.25, 0.115, 0.052], [0.60, 0.31, 0.145], rings * 0.55 + pore * 0.45)
}

/// What turns with the record and so is painted anew every frame.
#[derive(Clone, Copy, PartialEq)]
pub enum Part {
    Label,
    Vinyl,
    /// A row of strobe dots on the platter's edge.
    Dots(usize),
}

pub struct Turning {
    pub at: usize,
    pub part: Part,
    pub r: f32,
    pub turn: f32,
    /// Sine and cosine of the pattern here, so a frame needs no trigonometry per pixel.
    pub wave: (f32, f32),
    /// For the dots: the red shine of the strobe lamp.
    pub red: f32,
}

/// How many dots each row has.
pub const ROWS: [f32; 2] = [78.0, 90.0];

pub struct Scene {
    pub own: Vec<V3>,
    pub lamp: Vec<V3>,
    /// Sorted from the middle outwards.
    pub turning: Vec<Turning>,
    depth: Vec<f32>,
}

impl Scene {
    pub fn new() -> Self {
        let room = Room::new();
        let mut s = Scene { own: room.own, lamp: room.lamp, turning: Vec::new(), depth: vec![-9.0; SW * SH] };
        for y in 0..SH {
            for x in 0..SW {
                s.surface(x, y);
            }
        }
        // The plant stands on the table, so it comes after it.
        let mut room = Room { own: s.own, lamp: s.lamp, ..room };
        room.plant();
        (s.own, s.lamp) = (room.own, room.lamp);
        s.fittings();
        s.turning.sort_by(|a, b| a.r.total_cmp(&b.r));
        s
    }

    /// The first surface that a pixel meets, from the top down: record, platter, body, table, wall.
    fn surface(&mut self, px: usize, py: usize) {
        let at = py * SW + px;
        let x = (px as f32 - CX) / R;
        let down = (py as f32 - CY) / R;
        let z_at = |height: f32| (down + height * COS) / SIN;
        let mut show = |(own, lamp): (V3, V3)| (self.own[at], self.lamp[at]) = (own, lamp);

        let z = z_at(0.0);
        let r = x.hypot(z);
        if r <= 1.0 {
            show(vinyl(x, z, r));
            let turn = z.atan2(x);
            let part = if r < 0.33 { Part::Label } else { Part::Vinyl };
            self.turning.push(Turning { at, part, r, turn, wave: (turn * 3.0).sin_cos(), red: 0.0 });
            return;
        }
        // The metal ring round the record, then the platter's side.
        let z = z_at(-0.012);
        let r = x.hypot(z);
        if r <= PLATTER {
            let p = [x, -0.012, z];
            let sheen = grooves(p, r, 9.0);
            let bright = if r > PLATTER - 0.008 { 1.5 } else { 1.0 };
            show((
                std::array::from_fn(|k| STEEL.c[k] * (0.20 + 0.55 * sheen.0) * bright),
                std::array::from_fn(|k| STEEL.c[k] * (0.30 + 2.2 * sheen.1) * bright),
            ));
            return;
        }
        if x.abs() < PLATTER {
            let front = (PLATTER * PLATTER - x * x).sqrt();
            let y = (front * SIN - down) / COS;
            if (TOP + 0.010..=-0.012).contains(&y) {
                let n = [x / PLATTER, 0.0, front / PLATTER];
                let (mut own, mut lamp) = lit([x, y, front], n, &STEEL, 1.0, 1.0);
                // Bands of light and dark, as on turned metal.
                let band = 0.62 + 0.38 * (n[0] * 5.0 + 0.9).sin();
                let v = (-0.012 - y) / (-0.022 - TOP);
                let fade = 1.0 - 0.45 * v;
                own = own.map(|c| c * band * fade);
                lamp = std::array::from_fn(|k| (lamp[k] + 0.10 * (n[0] - 0.2).max(0.0)) * fade);
                show((own, lamp));
                let row = [0.17..0.42, 0.56..0.81].iter().position(|band: &std::ops::Range<f32>| band.contains(&v));
                if let Some(row) = row {
                    let turn = front.atan2(x);
                    let red = (-((turn - STROBE.1.atan2(STROBE.0)) / 0.21).powi(2)).exp();
                    self.turning.push(Turning { at, part: Part::Dots(row), r: 2.0, turn, wave: (turn * ROWS[row]).sin_cos(), red });
                }
                return;
            }
        }

        let z = z_at(TOP);
        let (far, out) = edge(x, z);
        if far <= 0.0 {
            let p = [x, TOP, z];
            let (sun, lamp) = light_at(p);
            let bevel = smooth(-0.026, -0.006, far);
            let n = unit([out[0] * bevel, 1.0, out[2] * bevel]);
            let wood = Finish { c: walnut(x, z), shine: 0.20 + 0.35 * bevel, tight: 16.0, metal: 0.25 };
            let (mut own, mut give) = lit(p, n, &wood, sun, lamp);
            // The platter keeps light out of the corner beneath it.
            let snug = 1.0 - 0.72 * (-(x.hypot(z) - PLATTER).max(0.0) / 0.045).exp();
            // A satin polish shows a stretched image of the lamp.
            let s = (z - LAMP[2]) / COS;
            let miss = (x - LAMP[0]).hypot((TOP + s * SIN - LAMP[1]) * 0.32);
            let image = 0.30 * (-(miss / 0.20).powi(2)).exp() * lamp;
            own = own.map(|c| c * snug);
            give = std::array::from_fn(|k| (give[k] + image * (0.35 + 0.65 * wood.c[k])) * snug);
            // Right beside the lamp the wood would burn out to plain red.
            give = give.map(|g| g / (1.0 + 1.1 * g));
            show((own, give));
            return;
        }
        let (mid, wide, deep, round) = BODY;
        let over = ((x - mid).abs() - (wide - round)).max(0.0);
        if over < round {
            let front = deep - round + (round * round - over * over).sqrt();
            let y = (front * SIN - down) / COS;
            if (FOOT..=TOP).contains(&y) {
                let n = [over / round * (x - mid).signum(), 0.0, (1.0 - (over / round).powi(2)).sqrt()];
                let v = (TOP - y) / (TOP - FOOT);
                let wood = Finish { c: walnut(x, 1.3 + y * 1.2), shine: 0.18, tight: 12.0, metal: 0.25 };
                let (own, give) = lit([x, y, front], n, &wood, 1.0, 1.0);
                let lip = 0.16 * smooth(0.10, 0.0, v);
                // A dark gap at the bottom lifts the body off the table.
                let dim = if v > 0.90 { 0.12 } else { 1.25 - 0.55 * v };
                show((own.map(|c| c * dim), std::array::from_fn(|k| (give[k] + lip * wood.c[k] * smooth(-1.2, 1.4, x)) * dim)));
                return;
            }
        }

        let z = z_at(TABLE);
        if z > BACK {
            let p = [x, TABLE, z];
            let (sun, lamp) = light_at(p);
            let grain = 0.8 + 0.4 * (z * 60.0 + 3.0 * (x * 1.3).sin()).sin().abs();
            let top = Finish { c: [0.235 * grain, 0.130 * grain, 0.080 * grain], shine: 0.14, tight: 14.0, metal: 0.0 };
            let snug = 1.0 - 0.8 * (-edge(x, z).0.max(0.0) / 0.06).exp();
            let (own, give) = lit(p, [0.0, 1.0, 0.0], &top, sun, lamp);
            show((own.map(|c| c * snug), give.map(|c| c * snug)));
        }
        self.lamp_stand(px, py);
    }

    fn lamp_stand(&mut self, px: usize, py: usize) {
        let at = py * SW + px;
        let (cx, cy, _) = screen(LAMP);
        let foot = screen([LAMP[0], TABLE, LAMP[2]]).1;
        let (dx, dy) = (px as f32 - cx, py as f32 - cy);
        const GLOBE: f32 = 37.0;
        let away = dx.hypot(dy);
        if away < GLOBE {
            let round = 1.0 - (away / GLOBE).powi(2);
            self.own[at] = [0.10, 0.09, 0.08];
            self.lamp[at] = [0.50 + 0.72 * round.sqrt(); 3];
        } else if py as f32 <= foot + 5.0 && dy > 0.0 {
            // A turned wooden foot with a brass collar.
            let v = (py as f32 - cy - GLOBE * 0.9) / (foot - cy - GLOBE * 0.9);
            let wide = if v < 0.16 { 17.0 } else { 15.0 + 15.0 * smooth(0.25, 1.0, v) };
            if dx.abs() < wide {
                let side = dx / wide;
                let glint = (1.0 - (side - 0.1).abs()).max(0.0).powi(2);
                let c = if v < 0.16 { BRASS.c } else { [0.42, 0.20, 0.10] };
                self.own[at] = c.map(|c| c * (0.10 + 0.14 * glint));
                self.lamp[at] = c.map(|c| c * (0.85 - 0.6 * v) * (0.35 + 0.65 * glint));
            }
        }
    }

    fn dab(&mut self, p: V3, n: V3, m: &Finish, size: i32) {
        let (own, lamp) = lit(p, n, m, 1.0, 1.0);
        self.dab_plain(p, own, lamp, size);
    }

    fn dab_plain(&mut self, p: V3, own: V3, lamp: V3, size: i32) {
        let (x, y, d) = screen(p);
        for yy in (y as i32 - size / 2).max(0)..(y as i32 - size / 2 + size).min(SH as i32) {
            for xx in (x as i32 - size / 2).max(0)..(x as i32 - size / 2 + size).min(SW as i32) {
                let at = yy as usize * SW + xx as usize;
                if d >= self.depth[at] {
                    (self.depth[at], self.own[at], self.lamp[at]) = (d, own, lamp);
                }
            }
        }
    }

    /// An upright round part from height `y0` to `y1`, with a flat top.
    fn post(&mut self, (x, z): (f32, f32), (r0, r1): (f32, f32), (y0, y1): (f32, f32), side: &Finish, top: &Finish) {
        let rows = ((y1 - y0) / 0.006).ceil() as i32;
        for j in 0..=rows {
            let v = j as f32 / rows as f32;
            let r = r0 + (r1 - r0) * v;
            for i in 0..(TAU * r / 0.007) as i32 {
                let (s, c) = (i as f32 * 0.007 / r).sin_cos();
                self.dab([x + c * r, y0 + (y1 - y0) * v, z + s * r], unit([c, (r0 - r1) / (y1 - y0), s]), side, 3);
            }
        }
        for k in 0..(r1 / 0.006) as i32 {
            let r = k as f32 * 0.006;
            // The rim of the top is rounded off a little.
            let lean = smooth(0.72, 1.0, r / r1) * 0.8;
            for i in 0..=(TAU * r / 0.006) as i32 {
                let (s, c) = (i as f32 * 0.006 / r.max(0.006)).sin_cos();
                self.dab([x + c * r, y1, z + s * r], unit([c * lean, 1.0, s * lean]), top, 3);
            }
        }
    }

    /// A flat rectangle on the body's top, or raised by `up` with sides.
    fn tile(&mut self, (x, z): (f32, f32), (wide, deep): (f32, f32), up: f32, m: &Finish) {
        let steps = |len: f32| (len / 0.006).ceil() as i32;
        for i in 0..=steps(wide) {
            let px = x + (i as f32 / steps(wide) as f32 - 0.5) * wide;
            for j in 0..=steps(deep) {
                self.dab([px, TOP + up, z + (j as f32 / steps(deep) as f32 - 0.5) * deep], [0.0, 1.0, 0.0], m, 3);
            }
            for j in 0..steps(up) {
                self.dab([px, TOP + j as f32 * 0.006, z + deep / 2.0], [0.0, 0.0, 1.0], m, 3);
            }
        }
    }

    fn light(&mut self, p: V3, r: f32, c: V3) {
        for i in -4..=4 {
            for j in -4..=4 {
                let (a, b) = (i as f32 / 4.0, j as f32 / 4.0);
                if a.hypot(b) <= 1.05 {
                    self.dab_plain([p[0] + a * r, p[1], p[2] + b * r], c, [0.0; 3], 3);
                }
            }
        }
    }

    fn fittings(&mut self) {
        // Start button, with the two speed buttons beside it.
        self.post((-0.98, 0.985), (0.094, 0.090), (TOP, TOP + 0.012), &DARK, &DARK);
        self.post((-0.98, 0.985), (0.074, 0.072), (TOP + 0.012, TOP + 0.032), &STEEL, &CHROME);
        for (x, on) in [(-0.815, true), (-0.735, false)] {
            self.tile((x, 1.075), (0.058, 0.052), 0.016, &STEEL);
            let c = if on { [1.05, 0.42, 0.12] } else { [0.16, 0.10, 0.08] };
            self.light([x, TOP + 0.020, 1.075], 0.010, c);
        }
        // The strobe lamp looks at the dots on the platter.
        self.post(STROBE, (0.058, 0.054), (TOP, TOP + 0.105), &DARK, &STEEL);
        for i in -9..=9 {
            for j in 0..8 {
                let a = (-STROBE.1).atan2(-STROBE.0) + i as f32 * 0.07;
                let p = [STROBE.0 + a.cos() * 0.058, TOP + 0.035 + j as f32 * 0.006, STROBE.1 + a.sin() * 0.058];
                self.dab_plain([p[0], p[1], p[2] + 0.002], [1.10, 0.30, 0.08], [0.0; 3], 3);
            }
        }
        // Pitch slider.
        self.tile((1.395, 0.70), (0.088, 0.50), 0.004, &DARK);
        self.tile((1.395, 0.70), (0.012, 0.42), 0.006, &Finish { c: [0.01; 3], shine: 0.0, tight: 1.0, metal: 0.0 });
        for i in -4..=4 {
            let wide = if i == 0 { 0.026 } else { 0.014 };
            self.tile((1.366, 0.70 + i as f32 * 0.048), (wide, 0.004), 0.006, &CHROME);
        }
        self.tile((1.398, 0.665), (0.066, 0.040), 0.030, &CHROME);
        self.light([1.372, TOP + 0.010, 0.92], 0.007, [0.30, 1.0, 0.45]);
        // A brass adapter for singles, resting in the back corner.
        self.post((-0.98, -0.95), (0.088, 0.086), (TOP, TOP + 0.006), &DARK, &DARK);
        self.post((-0.98, -0.95), (0.070, 0.030), (TOP + 0.006, TOP + 0.034), &BRASS, &BRASS);
        // The arm's base, its bearing and the rest that holds the arm.
        let (x, z) = (PIVOT[0], PIVOT[2]);
        self.post((x, z), (0.150, 0.146), (TOP, TOP + 0.022), &STEEL, &STEEL);
        self.post((x, z), (0.112, 0.108), (TOP + 0.022, TOP + 0.060), &DARK, &DARK);
        self.post((x, z), (0.066, 0.060), (TOP + 0.060, PIVOT[1] - 0.030), &CHROME, &STEEL);
        for i in 0..40 {
            // Marks round the height ring.
            let (s, c) = (i as f32 / 40.0 * TAU).sin_cos();
            self.dab([x + c * 0.129, TOP + 0.024, z + s * 0.129], [0.0, 1.0, 0.0], if i % 5 == 0 { &ORANGE } else { &DARK }, 3);
        }
        self.post((x + 0.012, 0.06), (0.050, 0.046), (TOP, TOP + 0.010), &STEEL, &STEEL);
        self.post((x + 0.012, 0.06), (0.017, 0.015), (TOP + 0.010, 0.030), &STEEL, &DARK);
        for i in -8..=8 {
            // The cradle on top, open towards you.
            let a = i as f32 / 8.0;
            self.dab([x + 0.012 + a * 0.036, 0.030 + a * a * 0.022, 0.06], [a * 0.5, 0.8, 0.4], &DARK, 5);
        }
        // Name plate on the front.
        for i in 0..=36 {
            for j in 0..=4 {
                let p = [-1.02 + i as f32 * 0.006, -0.196 + j as f32 * 0.006, BODY.2 + 0.003];
                let (own, lamp) = lit(p, [0.0, 0.1 + j as f32 * 0.08, 1.0], &BRASS, 1.6, 1.0);
                self.dab_plain(p, own, lamp, 3);
            }
        }
    }
}

/// How strongly fine rings round the middle send the sun and the lamp towards you.
fn grooves(p: V3, r: f32, tight: f32) -> (f32, f32) {
    let along = [-p[2] / r, 0.0, p[0] / r];
    let shine = |to: V3| {
        let h = unit([to[0] + VIEW[0], to[1] + VIEW[1], to[2] + VIEW[2]]);
        (1.0 - dot(along, h).powi(2)).max(0.0).powf(tight)
    };
    let to = [LIGHT[0] - p[0], LIGHT[1] - p[1], LIGHT[2] - p[2]];
    (shine(SUN), shine(unit(to)) * 1.9 / (0.6 + dot(to, to)))
}

fn vinyl(x: f32, z: f32, r: f32) -> (V3, V3) {
    let (sun, lamp) = grooves([x, 0.0, z], r.max(0.02), 70.0);
    let (broad_sun, broad_lamp) = grooves([x, 0.0, z], r.max(0.02), 9.0);
    let fine = (r * 210.0).sin() * 0.5 + 0.5;
    // Quiet bands between the songs, the smooth part near the label, and the raised lip.
    let song = [0.46f32, 0.57, 0.70, 0.835, 0.925].iter().any(|s| (r - s).abs() < 0.0045);
    let k = if song { 0.35 } else if r < 0.39 { 0.75 } else { 0.55 + 0.45 * fine };
    let lip = smooth(0.982, 0.992, r) * 0.10;
    let own = 0.016 + 0.010 * fine + (0.13 * sun + 0.030 * broad_sun) * k + lip * 0.5;
    let give = (1.25 * lamp + 0.16 * broad_lamp) * k + lip;
    ([own * 1.02, own, own * 1.04], [give; 3])
}

/// One painted dot of the tonearm, or of its shadow when `dark` is above 0.
pub struct Dab {
    pub p: V3,
    pub own: V3,
    pub lamp: V3,
    pub size: i32,
    pub dark: f32,
}

/// The arm at rest (0) or with its needle on the record (1): it swings over, then comes down.
pub fn tonearm(play: f32, out: &mut Vec<Dab>) {
    let swing = 0.402 * smooth(0.0, 0.72, play);
    let down = smooth(0.70, 1.0, play);
    let (sin, cos) = swing.sin_cos();
    let head = 0.088 - 0.046 * down;
    // `a` runs from the pivot to the needle, `s` sideways, `u` upwards.
    let place = |a: f32, s: f32, u: f32| -> V3 {
        let y = PIVOT[1] + (head - PIVOT[1]) * a.max(0.0) / ARM;
        [PIVOT[0] - sin * a + cos * s, y + u, PIVOT[2] + cos * a + sin * s]
    };
    let way = |a: f32, s: f32, u: f32| -> V3 { unit([-sin * a + cos * s, u, cos * a + sin * s]) };
    // The classic S: out to the right, then in towards the middle of the record.
    let curve = |a: f32| {
        let v = a / ARM;
        0.075 * smooth(0.22, 0.52, v) - 0.115 * smooth(0.56, 0.92, v)
    };
    let mut dab = |p: V3, n: V3, m: &Finish, size: i32| {
        if dot(n, VIEW) > -0.25 {
            let (own, lamp) = lit(p, n, m, 1.0, 1.0);
            out.push(Dab { p, own, lamp, size, dark: 0.0 });
        }
    };
    for i in 0..=170 {
        let a = 0.03 + i as f32 / 170.0 * (ARM - 0.15);
        let s = curve(a);
        let bend = (curve(a + 0.01) - s) / 0.01;
        for j in 0..9 {
            let (up, side) = (j as f32 / 8.0 * PI * 1.2 - 0.1 * PI).sin_cos();
            let n = way(-side * bend, side, up);
            dab(place(a, s + side * 0.013, up * 0.013), n, &CHROME, 3);
        }
    }
    // Counterweight, with a pale ring, and the stub behind it.
    for i in 0..26 {
        let a = -0.045 - i as f32 * 0.0065;
        let (r, m) = match i {
            0..3 => (0.030, &STEEL),
            6 | 7 => (0.057, &CHROME),
            3..22 => (0.056, &DARK),
            _ => (0.020, &STEEL),
        };
        for j in 0..34 {
            let (up, side) = (j as f32 / 34.0 * TAU).sin_cos();
            dab(place(a, side * r, up * r), way(0.0, side, up), m, 4);
        }
    }
    // Bearing block over the pivot.
    for i in -5..=5 {
        for j in -7..=7 {
            let (a, s) = (i as f32 * 0.007, j as f32 * 0.007);
            dab(place(a, s, 0.030), [0.0, 1.0, 0.0], &STEEL, 4);
            if i == 5 {
                for u in 0..8 {
                    dab(place(a, s, 0.030 - u as f32 * 0.007), way(1.0, 0.0, 0.0), &DARK, 4);
                }
            }
        }
    }
    // Headshell, turned a little inwards, with the cartridge and needle under it.
    let (hs, hc) = (-0.36f32).sin_cos();
    let from = ARM - 0.125;
    let shell = |a: f32, s: f32, u: f32| place(from + a * hc - s * hs, curve(from) + a * hs + s * hc, u);
    for i in 0..=22 {
        let a = i as f32 * 0.0068;
        let half = 0.020 + 0.022 * smooth(0.0, 0.05, a);
        for j in -6..=6i32 {
            let s = j as f32 / 6.0 * half;
            dab(shell(a, s, 0.012), [0.0, 1.0, 0.0], &ORANGE, 4);
            if a > 0.05 && j.abs() < 5 {
                dab(shell(a, s, -0.010), way(0.7, 0.3, 0.2), &DARK, 4);
            }
            if i == 22 {
                dab(shell(a, s, 0.006), way(1.0, 0.0, 0.1), &ORANGE, 4);
                dab(shell(a, s, -0.004), way(1.0, 0.0, 0.1), &DARK, 4);
            }
        }
    }
    for i in 0..10 {
        let k = i as f32 / 9.0;
        dab(shell(0.105, 0.042 + 0.045 * k, 0.012 + 0.018 * k * k), [0.0, 1.0, 0.0], &CHROME, 3);
        dab(shell(0.120, 0.0, -0.012 - (head - 0.014) * k), way(0.4, 0.3, 0.2), &CHROME, 2);
    }
    // Its shadow, thrown on whatever lies below.
    for i in 0..=96 {
        let a = -0.20 + i as f32 / 96.0 * (ARM + 0.21);
        let wide = if a < -0.04 { 15 } else if a > ARM - 0.12 { 13 } else { 6 };
        let p = if a > ARM - 0.12 { shell(a - ARM + 0.12, 0.0, 0.0) } else { place(a, curve(a.max(0.0)), 0.0) };
        let mut land = p;
        for floor in [0.0, -0.012, TOP] {
            let far = (p[1] - floor) / SUN[1];
            land = [p[0] - SUN[0] * far, floor + 0.001, p[2] - SUN[2] * far];
            let r = land[0].hypot(land[2]);
            if r < 1.0 || (floor < 0.0 && r < PLATTER) {
                break;
            }
        }
        out.push(Dab { p: land, own: [0.0; 3], lamp: [0.0; 3], size: wide, dark: 0.16 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::RADIUS;

    #[test]
    fn the_arm_parks_off_the_record_and_plays_beside_the_world() {
        // Everything of the arm that is low enough to touch what lies on the platter.
        let low = |play: f32| {
            let mut dabs = Vec::new();
            tonearm(play, &mut dabs);
            assert!(dabs.iter().all(|d| d.p.iter().chain(&d.own).chain(&d.lamp).all(|v| v.is_finite())));
            dabs.iter().filter(|d| d.dark == 0.0 && d.p[1] < 0.03).map(|d| d.p[0].hypot(d.p[2])).collect::<Vec<_>>()
        };
        assert!(low(0.0).iter().all(|r| *r > PLATTER), "parked arm hangs over the platter");
        let needle = low(1.0);
        assert!(!needle.is_empty() && needle.iter().all(|r| (RADIUS + 0.01..0.98).contains(r)), "needle at {needle:?}");
    }

    #[test]
    fn the_player_is_painted_everywhere() {
        let s = Scene::new();
        assert!(s.own.iter().chain(&s.lamp).flatten().all(|v| v.is_finite() && *v >= 0.0));
        assert!(s.turning.iter().all(|t| t.at < SW * SH));
    }
}
