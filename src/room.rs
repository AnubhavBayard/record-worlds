//! The room behind the player: a window at night, shelves of records, a print and a plant.
//!
//! Painted once, at the start, in the same two layers as the player: what a pixel shows by itself
//! and what it gives back of the lamp.

use crate::draw::{hash, mix, screen, smooth, SH, SW, V3};
use crate::player::{BACK, LAMP, TABLE};
use std::f32::consts::TAU;

const WINDOW: (f32, f32, f32, f32) = (34.0, 200.0, -8.0, 118.0);
const SHELF: (f32, f32) = (238.0, 642.0);
const BOARD: f32 = 7.0;
/// Where the shelf's first board lies, below the upper row of records.
const LEVEL: f32 = 97.0;

const OAK: V3 = [0.46, 0.25, 0.13];
const PLASTER: V3 = [0.33, 0.275, 0.24];
const CREAM: V3 = [0.86, 0.76, 0.58];
const RUST: V3 = [0.78, 0.33, 0.12];
/// Record sleeves: mostly quiet, with some orange among them.
const SLEEVES: [V3; 10] = [
    [0.62, 0.54, 0.42],
    [0.66, 0.27, 0.11],
    [0.20, 0.17, 0.16],
    [0.42, 0.16, 0.12],
    [0.24, 0.36, 0.36],
    [0.74, 0.52, 0.20],
    [0.30, 0.22, 0.17],
    [0.80, 0.72, 0.58],
    [0.17, 0.23, 0.31],
    [0.50, 0.36, 0.24],
];

pub struct Room {
    pub own: Vec<V3>,
    pub lamp: Vec<V3>,
    /// Where the lamp is in the picture.
    pub at: (f32, f32),
}

impl Room {
    /// Everything on the wall. The table and what stands on it are still missing.
    pub fn new() -> Self {
        let (x, y, _) = screen(LAMP);
        let mut room = Room { own: vec![[0.0; 3]; SW * SH], lamp: vec![[0.0; 3]; SW * SH], at: (x, y) };
        let floor = screen([0.0, TABLE, BACK]).1 + 1.0;
        room.fill((0.0, SW as f32), (0.0, floor), |x, y| {
            let rough = 0.92 + 0.10 * hash(((y as u32 / 3) << 12) | (x as u32 / 3));
            Some((PLASTER.map(|c| c * rough), 1.0))
        });
        room.window();
        room.shelves(floor);
        room.print();
        // The table's back edge keeps light from the wall just above it.
        for y in 0..floor as usize {
            let k = 1.0 - 0.6 * smooth(30.0, 0.0, floor - y as f32);
            for at in y * SW..(y + 1) * SW {
                room.own[at] = room.own[at].map(|c| c * k);
                room.lamp[at] = room.lamp[at].map(|c| c * k);
            }
        }
        // Slightly out of focus, so the record stays the sharpest thing.
        soften(&mut room.own, floor as usize);
        soften(&mut room.lamp, floor as usize);
        room
    }

    /// Paints with the colour and the openness to light that `f` gives for each pixel.
    fn fill(&mut self, (x0, x1): (f32, f32), (y0, y1): (f32, f32), f: impl Fn(f32, f32) -> Option<(V3, f32)>) {
        for y in y0.max(0.0) as usize..y1.clamp(0.0, SH as f32) as usize {
            for x in x0.max(0.0) as usize..x1.clamp(0.0, SW as f32) as usize {
                let (fx, fy) = (x as f32, y as f32);
                let Some((c, open)) = f(fx, fy) else { continue };
                let away = (fx - self.at.0).hypot(fy - self.at.1);
                let near = 1.15 / (1.0 + (away / 92.0).powi(2)) + 0.52 / (1.0 + (away / 390.0).powi(2));
                // Moonlight spills from the window onto what is beside it.
                let aside = (WINDOW.0 - fx).max(fx - WINDOW.1).max(0.0).hypot((fy - WINDOW.3).max(0.0));
                let moon = 0.36 * (-aside / 70.0).exp();
                self.own[y * SW + x] = [c[0] * (0.055 + 0.50 * moon) * open, c[1] * (0.050 + 0.72 * moon) * open, c[2] * (0.055 + 1.15 * moon) * open];
                self.lamp[y * SW + x] = c.map(|c| c * near * open);
            }
        }
    }

    fn window(&mut self) {
        let (left, right, top, low) = WINDOW;
        // Curtains, then the frame, then the night outside.
        self.fill((left - 34.0, right + 32.0), (0.0, low + 40.0), |x, y| {
            if x > left && x < right {
                return None;
            }
            let fold = ((x + 5.0 * (y * 0.018).sin()) * 0.62).sin();
            Some(([0.40, 0.20, 0.13], 0.62 + 0.38 * fold))
        });
        self.fill((left - 7.0, right + 7.0), (0.0, low + 7.0), |_, _| Some((OAK, 0.8)));
        self.fill((left - 13.0, right + 13.0), (low + 7.0, low + 15.0), |_, y| {
            Some((OAK, if y < low + 10.0 { 1.9 } else { 0.8 }))
        });
        for y in 0..low as usize {
            for x in left as usize..right as usize {
                let (fx, fy) = (x as f32, y as f32);
                let at = y * SW + x;
                let v = (fy - top) / (low - top);
                let mut c = mix([0.026, 0.042, 0.115], [0.130, 0.140, 0.250], v.powf(1.2));
                c = mix(c, [0.30, 0.16, 0.10], smooth(0.62, 1.0, v) * 0.55);
                if hash((y as u32) << 11 | x as u32) > 0.9965 && v < 0.6 {
                    c = [0.55, 0.58, 0.66];
                }
                let moon = (fx - 82.0).hypot(fy - 36.0);
                let halo = 0.20 * (-moon / 20.0).exp();
                c = [c[0] + halo * 0.80, c[1] + halo * 0.88, c[2] + halo];
                if moon < 13.0 {
                    let sea = 0.10 * smooth(0.2, 0.9, (fx * 0.42).sin() * (fy * 0.36 + 1.0).sin());
                    c = [0.93 - sea, 0.90 - sea, 0.80 - sea];
                }
                // Two rows of houses, the nearer one darker.
                for (row, (wide, high, tone)) in [(17.0, 40.0, [0.070, 0.066, 0.115]), (25.0, 25.0, [0.024, 0.023, 0.042])].into_iter().enumerate() {
                    let house = ((fx + row as f32 * 9.0) / wide) as u32 + row as u32 * 50;
                    let roof = low - high * (0.45 + 0.75 * hash(house + 7));
                    if fy > roof {
                        c = tone;
                        let (cell_x, cell_y) = (x as u32 / 8, (fy - roof) as u32 / 9);
                        let pane = x % 8 > 3 && (fy - roof) as u32 % 9 > 4;
                        if pane && hash(cell_x * 91 + cell_y * 17 + house) > 0.66 {
                            c = [0.80, 0.50, 0.20];
                        }
                    }
                }
                self.own[at] = c;
                // The glass mirrors the lamp a little.
                let mirror = (-((fx - 164.0) / 12.0).powi(2) - ((fy - 46.0) / 14.0).powi(2)).exp();
                self.lamp[at] = [0.16 * mirror + 0.006; 3];
            }
        }
        let middle = (left + right) / 2.0;
        self.fill((middle - 3.0, middle + 3.0), (0.0, low), |x, _| Some((OAK, if x < middle { 1.0 } else { 0.6 })));
        self.fill((left, right), (58.0, 63.0), |_, y| Some((OAK, if y < 60.0 { 1.0 } else { 0.6 })));
    }

    fn shelves(&mut self, floor: f32) {
        let (left, right) = SHELF;
        self.fill((left, right), (0.0, floor), |_, _| Some(([0.20, 0.12, 0.08], 0.30)));
        let step = (right - left - BOARD) / 4.0;
        for place in 0..4u32 {
            let x = left + BOARD + place as f32 * step;
            let bay = (x, x + step - BOARD);
            match place {
                0 => {
                    self.records((x, x + 50.0), LEVEL, 90.0, 11);
                    self.pot_and_books((x + 50.0, bay.1), LEVEL);
                }
                1 | 2 => self.records(bay, LEVEL, 90.0, 40 * place),
                _ => {
                    self.records(bay, LEVEL, 90.0, 170);
                    self.cover((x + 20.0, LEVEL - 66.0), 66.0);
                }
            }
            self.records(bay, floor + 34.0, 76.0, 300 + 40 * place);
        }
        // Boards and uprights, lighter on the side that looks at the lamp.
        for i in 0..5 {
            let x = left + i as f32 * step;
            self.fill((x, x + BOARD), (0.0, floor), |px, _| Some((OAK, if px > x + BOARD - 3.0 { 1.15 } else { 0.7 })));
        }
        self.fill((left, right), (LEVEL, LEVEL + BOARD), |_, y| Some((OAK, if y < LEVEL + 2.0 { 1.3 } else { 0.8 })));
        self.fill((left, right), (LEVEL + BOARD, LEVEL + BOARD + 10.0), |x, y| {
            let upright = (x - left).rem_euclid(step) < BOARD;
            (!upright && y < LEVEL + BOARD + 5.0).then_some(([0.10, 0.06, 0.04], 0.4))
        });
    }

    /// A row of records seen from their backs, standing on `low`.
    fn records(&mut self, (from, to): (f32, f32), low: f32, high: f32, seed: u32) {
        let mut x = from + 1.0;
        let mut i = seed;
        while x < to - 4.0 {
            let wide = (6.0 + (hash(i) * 4.0).floor() * 2.0).min(to - x);
            let c = SLEEVES[(hash(i + 500) * SLEEVES.len() as f32) as usize];
            let top = low - high * (0.82 + 0.10 * hash(i + 900));
            let (label, long) = (top + 10.0 + 8.0 * hash(i + 60), 16.0 + 22.0 * hash(i + 70));
            self.fill((x, x + wide), (top, low), |px, py| {
                let u = (px - x + 0.5) / wide;
                let round = 1.0 - 0.75 * (2.0 * u - 1.0).abs().powi(3);
                let print = (0.3..0.7).contains(&u) && (label..label + long).contains(&py);
                let c = if print { mix(c, if c[0] > 0.45 { [0.12, 0.08, 0.06] } else { CREAM }, 0.55) } else { c };
                // Darker towards the bottom, where the row itself is in the way of the light.
                Some((c, round * (1.0 - 0.35 * (py - top) / high)))
            });
            x += wide;
            i += 1;
        }
    }

    /// A small pot with hanging leaves on two lying books.
    fn pot_and_books(&mut self, (from, to): (f32, f32), low: f32) {
        for (k, c) in [[0.30, 0.38, 0.36], [0.72, 0.60, 0.42]].into_iter().enumerate() {
            let y = low - 8.0 * (k + 1) as f32;
            self.fill((from + 2.0 + 3.0 * k as f32, to - 2.0), (y, y + 7.0), |_, py| Some((c, if py < y + 2.0 { 1.1 } else { 0.7 })));
        }
        let (x, y) = ((from + to) / 2.0 + 1.0, low - 16.0);
        self.fill((x - 11.0, x + 11.0), (y - 17.0, y), |px, py| {
            let wide = 11.0 - (py - y + 17.0) * 0.18;
            ((px - x).abs() < wide).then_some((CREAM, 0.55 + 0.45 * (px - x) / wide))
        });
        for i in 0..26u32 {
            let a = hash(i + 20) * TAU;
            let r = 4.0 + 12.0 * hash(i + 77);
            let (lx, ly) = (x + a.cos() * r * 0.95, y - 24.0 + a.sin() * r * 0.75);
            self.leaf((lx, ly), a, (7.0, 3.6), [0.20, 0.36, 0.15], 0.55 + 0.6 * hash(i));
        }
    }

    /// A sleeve that faces the room: a sun going down behind the sea.
    fn cover(&mut self, (x, y): (f32, f32), size: f32) {
        self.fill((x - 3.0, x + size), (y + 3.0, y + size), |_, _| Some(([0.05, 0.03, 0.02], 0.5)));
        self.fill((x, x + size), (y, y + size), |px, py| Some((sunset((px - x) / size, (py - y) / size), 0.62)));
    }

    /// A framed print right of the lamp.
    fn print(&mut self) {
        let (x0, x1, y0, y1) = (758.0, 806.0, 18.0, 88.0);
        self.fill((x0 + 4.0, x1 + 5.0), (y0 + 5.0, y1 + 6.0), |_, _| Some((PLASTER, 0.45)));
        self.fill((x0, x1), (y0, y1), |x, y| {
            let edge = (x - x0).min(x1 - 1.0 - x).min(y - y0).min(y1 - 1.0 - y);
            Some(if edge < 3.0 {
                ([0.10, 0.06, 0.05], 1.0)
            } else if edge < 8.0 {
                (CREAM, 0.75)
            } else {
                // Two hills under a big sun.
                let (u, v) = ((x - x0 - 8.0) / (x1 - x0 - 16.0), (y - y0 - 8.0) / (y1 - y0 - 16.0));
                let hill = 0.70 + 0.10 * (u * 5.0 + 0.6).sin();
                let near = 0.84 + 0.07 * (u * 4.0 + 3.0).sin();
                let c = if v > near { [0.13, 0.12, 0.13] } else if v > hill { [0.34, 0.20, 0.15] } else if (u - 0.55).hypot((v - 0.42) * 1.7) < 0.30 { RUST } else { [0.80, 0.66, 0.46] };
                (c, 0.75)
            })
        });
    }

    fn leaf(&mut self, (x, y): (f32, f32), turn: f32, (long, wide): (f32, f32), c: V3, open: f32) {
        let (sin, cos) = turn.sin_cos();
        self.fill((x - long, x + long + 1.0), (y - long, y + long + 1.0), |px, py| {
            let (dx, dy) = (px - x, py - y);
            let (a, b) = ((dx * cos + dy * sin) / long, (dy * cos - dx * sin) / wide);
            // Pointed at both ends, with a pale rib.
            let inside = b.abs() < 1.0 - a * a;
            inside.then(|| (if b.abs() < 0.16 { mix(c, CREAM, 0.25) } else { c }, open * if b < 0.0 { 1.0 } else { 0.72 }))
        });
    }

    /// The plant that stands on the table, in front of the wall.
    pub fn plant(&mut self) {
        let (x, _, _) = screen([-0.62, 0.0, 0.0]);
        let foot = screen([0.0, TABLE, BACK + 0.10]).1;
        let rim = foot - 26.0;
        for i in 0..15u32 {
            let side = (i as f32 / 14.0 - 0.5) * 2.0;
            let a = side * 1.25 + (hash(i + 5) - 0.5) * 0.2;
            let far = 52.0 + 22.0 * hash(i + 31) - 14.0 * side.abs();
            let tip = (x + a.sin() * far, rim - a.cos() * far);
            for s in 0..40 {
                let k = s as f32 / 40.0;
                let (sx, sy) = (x + (tip.0 - x) * k * k.sqrt(), rim + (tip.1 - rim) * k);
                self.fill((sx, sx + 2.0), (sy, sy + 2.0), |_, _| Some(([0.20, 0.28, 0.12], 0.6)));
            }
            let c = mix([0.18, 0.42, 0.20], [0.36, 0.54, 0.20], hash(i + 90));
            self.leaf(tip, a - 1.35 + 0.3 * side, (19.0, 7.5), c, 0.75 + 0.45 * hash(i + 3) + 0.25 * side);
        }
        self.fill((x - 20.0, x + 20.0), (rim, foot + 3.0), |px, py| {
            let v = (py - rim) / (foot - rim);
            let wide = if v < 0.22 { 19.0 } else { 17.0 - 4.0 * v };
            let u = (px - x) / wide;
            let round = py < foot + 3.0 * (1.0 - u * u).max(0.0).sqrt();
            (u.abs() < 1.0 && round).then_some(([0.70, 0.36, 0.20], (0.55 + 0.45 * u) * if v > 0.22 && v < 0.32 { 0.5 } else { 1.0 }))
        });
    }
}

fn sunset(u: f32, v: f32) -> V3 {
    let sun = (u - 0.5).hypot(v - 0.46) < 0.27;
    if v > 0.60 {
        let band = ((v - 0.60) * 38.0).sin() > 0.0;
        if band && (u - 0.5).abs() < 0.27 - (v - 0.60) * 0.4 { RUST } else { [0.12, 0.17, 0.21] }
    } else if sun {
        [0.92, 0.46, 0.14]
    } else {
        mix([0.36, 0.15, 0.13], [0.86, 0.62, 0.36], v / 0.60)
    }
}

/// A small blur, first along the rows and then along the columns.
fn soften(img: &mut [V3], rows: usize) {
    const REACH: i32 = 2;
    for (step, len) in [(1, SW), (SW, rows)] {
        let from = img[..rows * SW].to_vec();
        for (i, out) in img[..rows * SW].iter_mut().enumerate() {
            let place = i / step % len;
            let mut sum = [0.0; 3];
            for d in -REACH..=REACH {
                let q = (place as i32 + d).clamp(0, len as i32 - 1) as usize;
                let c = from[i + q * step - place * step];
                sum = std::array::from_fn(|k| sum[k] + c[k] / (2 * REACH + 1) as f32);
            }
            *out = sum;
        }
    }
}
