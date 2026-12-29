# Record worlds

A record player in GNOME's clock dropdown. Every song from YouTube Music grows a random little
world on the record. Pausing stops the record. With no music the space disappears.

The worlds, by number: 0 autumn koi garden, 1 snowy village, 2 rainy night city, 3 lighthouse in a
storm, 4 moon base, 5 desert oasis, 6 volcano island, 7 coral reef, 8 funfair, 9 cherry-blossom
temple, 10 tulip fields, 11 camp under northern lights, 12 castle with a dragon, 13 concert. The
concert's lights and bars move by themselves, not with the song.

## Install

Needs GNOME Shell 42, the one in Ubuntu 22.04 (`gnome-shell --version` tells). Newer versions load
extensions in another way, so it does not work there.

1. Install Rust from <https://rustup.rs> and a linker (`sudo apt install gcc git`). The Rust in
   Ubuntu 22.04's own packages is too old.
2. Get it and build it. It has to be in this folder:

       git clone https://github.com/AnubhavBayard/record-worlds ~/.local/share/record-worlds
       cd ~/.local/share/record-worlds
       ~/.cargo/bin/cargo build --release

3. Add it to GNOME:

       mkdir -p ~/.local/share/gnome-shell/extensions
       ln -s ~/.local/share/record-worlds/extension ~/.local/share/gnome-shell/extensions/record-worlds@local

4. Log out and in, then switch it on. From then on it starts at login:

       gnome-extensions enable record-worlds@local

5. Play a song on YouTube Music in the browser and click the clock.

## How it works

- The Rust program listens to the session bus for what is playing, picks a world and draws it
  (24 frames per second, on the processor) into a file in memory.
- Only an extension can add to GNOME's panel, so a small one in `extension/` shows that picture.
  It starts the program at login and stops it at the lockscreen.
- Browsers do not say which site is playing. A song counts only when a window title names it and
  "YouTube Music", so ordinary videos and ads are ignored. In a normal browser window the
  YouTube Music tab has to be the one in front when the song starts.
- It draws only while the dropdown is open and the record turns. Measured on 2026-12-28: about 32%
  of one processor core while open, nothing measurable while closed or paused. The processor slows
  down when it has little to do, so that share hardly shows improvements: compare the time per
  frame at full speed instead (4.9 ms on average, 4.0 to 6.5 depending on the world).

## Use

- Off / on: `gnome-extensions disable record-worlds@local` / `enable`
- Build: `~/.cargo/bin/cargo build --release`, then off and on. The extension runs the program from
  `target/release`, so build again after `cargo clean`.
- Test: `~/.cargo/bin/cargo test --release`
- After a change in `extension.js`: Alt+F2, `r`, Enter
- The turntable, its table and the lamp are in `src/player.rs`, the room behind them in `src/room.rs`. They are
  painted once at the start; only the
  tonearm, the label and the platter's dots change afterwards.
- New world: write a function in `src/world/scenes.rs` and add it to `ALL` in `src/world.rs`. To look at world 0 after
  6 seconds: `target/release/record-worlds still 0 6 > a.rgba`, then
  `ffmpeg -f rawvideo -pixel_format rgba -video_size 405x290 -i a.rgba a.png`

## Remove

    gnome-extensions disable record-worlds@local
    rm ~/.local/share/gnome-shell/extensions/record-worlds@local
    rm -r ~/.local/share/record-worlds
