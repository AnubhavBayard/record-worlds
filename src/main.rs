//! A record player for the GNOME clock dropdown: every song from YouTube Music grows a random
//! little world on the record. The extension in `extension/` starts this program, shows its
//! picture and tells it when the dropdown opens. See README.md.
//!
//! They talk in lines. To this program: `open`, `closed`, `titles A<tab>B`. From it: `size W H`,
//! `titles` (asks for the window titles), `show`, `hide`, `frame 0|1` (which half of the picture
//! file is ready).

mod draw;
mod music;
mod player;
mod room;
mod world;

use draw::{Canvas, Moment, H, W};
use music::{Heard, Track};
use std::fs::File;
use std::hash::{BuildHasher, RandomState};
use std::io::{BufRead, Write};
use std::os::unix::fs::FileExt;
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::{Duration, Instant};
use world::World;

const FRAME: Duration = Duration::from_millis(1000 / 24);
/// The window title can lag behind the song, so ask again for a while.
const ASK_AGAIN: Duration = Duration::from_secs(1);
const ASKS: u32 = 8;

enum Event {
    Open,
    Closed,
    Titles(Vec<String>),
    Tracks(Vec<Track>),
    Quit,
}

struct Deck {
    open: bool,
    song: Option<String>,
    playing: bool,
    index: usize,
    world: World,
    /// The world for a song that began while the dropdown was open; the old one sinks first.
    next: Option<usize>,
    now: Moment,
}

fn random() -> usize {
    RandomState::new().hash_one(0) as usize
}

/// Any world but the last one.
fn pick(last: usize, random: usize) -> usize {
    let n = world::ALL.len();
    (last + 1 + random % (n - 1)) % n
}

impl Deck {
    fn new(index: usize) -> Self {
        let now = Moment { time: 0.0, angle: 0.0, grown: 0.0, arm: 0.0 };
        Deck { open: false, song: None, playing: false, index, world: world::ALL[index](), next: None, now }
    }

    fn hear(&mut self, heard: Heard) {
        match heard {
            Heard::Song(t) => {
                self.playing = t.playing;
                if self.song.as_ref() != Some(&t.title) {
                    // The first song keeps the world that was picked at the start.
                    if self.song.is_some() {
                        self.next = Some(pick(self.index, random()));
                    }
                    self.song = Some(t.title.clone());
                }
            }
            Heard::Ad { playing } => self.playing = playing,
            Heard::Nothing => {
                if self.song.take().is_some() {
                    self.next = Some(pick(self.index, random()));
                }
            }
        }
        if !self.open {
            self.swap();
        }
    }

    fn swap(&mut self) {
        if let Some(index) = self.next.take() {
            self.index = index;
            self.world = world::ALL[index]();
            self.now.grown = 0.0;
        }
    }

    fn set_open(&mut self, open: bool) {
        self.open = open;
        if open {
            self.now.grown = 0.0;
            self.now.arm = 0.0;
        } else {
            self.swap();
        }
    }

    /// Moves everything on. False when nothing would change on screen.
    fn step(&mut self, dt: f32) -> bool {
        let arm = if self.playing { 1.0 } else { 0.0 };
        let still = !self.playing && self.next.is_none() && self.now.grown >= 1.0 && self.now.arm == arm;
        if still {
            return false;
        }
        self.now.arm += (arm - self.now.arm).clamp(-dt / 1.2, dt / 1.2);
        self.now.angle += dt * self.now.arm * std::f32::consts::TAU / 16.0;
        self.now.time += dt * self.now.arm;
        if self.next.is_some() {
            self.now.grown -= dt / 0.7;
            if self.now.grown <= 0.0 {
                self.swap();
            }
        } else {
            self.now.grown = (self.now.grown + dt / 2.8).min(1.0);
        }
        true
    }
}

fn say(line: &str) {
    // The extension is gone when this fails, and then there is nobody to draw for.
    if writeln!(std::io::stdout(), "{line}").is_err() {
        std::process::exit(0);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["still", world, seconds] => still(world.parse().unwrap(), seconds.parse().unwrap()),
        [file] => run(&File::create(file).expect("cannot create the picture file")),
        _ => eprintln!("usage: record-worlds PICTURE_FILE | still WORLD SECONDS > picture.rgba"),
    }
}

/// One frame as raw RGBA, to look at a world while changing it.
fn still(index: usize, seconds: f32) {
    let mut deck = Deck::new(index);
    deck.playing = true;
    let mut canvas = Canvas::new();
    for _ in 0..(seconds * 24.0) as u32 {
        deck.step(1.0 / 24.0);
    }
    canvas.draw(&deck.world, &deck.now);
    std::io::stdout().write_all(&canvas.pixels).unwrap();
}

fn run(file: &File) {
    let (tx, events) = channel();
    let from_music = tx.clone();
    std::thread::spawn(move || {
        let end = music::watch(|tracks| drop(from_music.send(Event::Tracks(tracks))));
        eprintln!("record-worlds: lost the session bus: {end:?}");
        drop(from_music.send(Event::Quit));
    });
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            let event = match line.split_once(' ').unwrap_or((&line, "")) {
                ("open", _) => Event::Open,
                ("closed", _) => Event::Closed,
                ("titles", all) => Event::Titles(all.split('\t').map(String::from).collect()),
                _ => continue,
            };
            drop(tx.send(event));
        }
        drop(tx.send(Event::Quit));
    });

    let mut canvas = Canvas::new();
    let mut deck = Deck::new(random() % world::ALL.len());
    let mut tracks = Vec::new();
    let mut shown = false;
    let mut half = 0;
    let mut asks = 0;
    let mut ask_at: Option<Instant> = None;
    let mut frame_at: Option<Instant> = None;
    let mut drawn = Instant::now();
    file.set_len(canvas.pixels.len() as u64 * 2).expect("no room for the picture file");
    say(&format!("size {W} {H}"));

    loop {
        let next = [ask_at, frame_at].into_iter().flatten().min();
        let event = match next {
            None => events.recv().map_err(|_| RecvTimeoutError::Disconnected),
            Some(at) => events.recv_timeout(at.saturating_duration_since(Instant::now())),
        };
        match event {
            Ok(Event::Open) => {
                deck.set_open(true);
                drawn = Instant::now();
                (asks, ask_at) = (ASKS, Some(drawn));
            }
            Ok(Event::Closed) => deck.set_open(false),
            Ok(Event::Tracks(t)) => {
                tracks = t;
                (asks, ask_at) = (ASKS, Some(Instant::now()));
            }
            Ok(Event::Titles(windows)) => {
                let heard = music::judge(&tracks, &windows);
                if matches!(heard, Heard::Song(_)) || tracks.is_empty() {
                    ask_at = None;
                }
                // Right after a song change the title is still the old one: wait before hiding.
                if heard != Heard::Nothing || ask_at.is_none() || deck.song.is_none() {
                    deck.hear(heard);
                }
            }
            Ok(Event::Quit) | Err(RecvTimeoutError::Disconnected) => return,
            Err(RecvTimeoutError::Timeout) => {}
        }

        let now = Instant::now();
        if ask_at.is_some_and(|at| at <= now) {
            asks -= 1;
            ask_at = (asks > 0).then_some(now + ASK_AGAIN);
            say("titles");
        }
        if shown != deck.song.is_some() {
            shown = !shown;
            say(if shown { "show" } else { "hide" });
        }
        if !deck.open || !shown {
            frame_at = None;
        } else if frame_at.is_none_or(|at| at <= now) {
            // A long gap means the picture stood still, not that time has to be caught up.
            let dt = (now - drawn).min(FRAME * 2).as_secs_f32();
            drawn = now;
            if deck.step(dt) {
                canvas.draw(&deck.world, &deck.now);
                let at = half * canvas.pixels.len() as u64;
                if let Err(e) = file.write_all_at(&canvas.pixels, at) {
                    eprintln!("record-worlds: cannot write the picture: {e}");
                    return;
                }
                say(&format!("frame {half}"));
                half = 1 - half;
                frame_at = Some(now + FRAME);
            } else {
                frame_at = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_song_never_repeats_the_world() {
        for last in 0..world::ALL.len() {
            let mut seen: Vec<usize> = (0..50).map(|r| pick(last, r)).collect();
            seen.sort();
            seen.dedup();
            assert_eq!(seen.len(), world::ALL.len() - 1);
            assert!(!seen.contains(&last));
        }
    }

    #[test]
    fn songs_ads_and_pauses() {
        let song = |t: &str, playing| Track { title: t.into(), playing };
        let mut d = Deck::new(0);
        d.hear(Heard::Song(&song("a", true)));
        assert_eq!((d.index, d.next), (0, None));
        d.hear(Heard::Ad { playing: true });
        assert_eq!((d.index, d.song.as_deref()), (0, Some("a")), "an ad keeps the world");

        d.set_open(true);
        for _ in 0..100 {
            assert!(d.step(0.04), "a playing record keeps moving");
        }
        d.hear(Heard::Song(&song("b", true)));
        assert!(d.next.is_some() && d.index == 0, "the old world sinks first");
        for _ in 0..100 {
            d.step(0.04);
        }
        assert!(d.index != 0 && d.now.grown == 1.0);

        let world = d.index;
        d.hear(Heard::Song(&song("b", false)));
        for _ in 0..100 {
            d.step(0.04);
        }
        assert!(!d.step(0.04), "a paused record costs nothing");
        assert_eq!(d.index, world);
        d.hear(Heard::Nothing);
        assert!(d.song.is_none());
    }
}
