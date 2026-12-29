# Record worlds

A record player that lives in GNOME's clock dropdown. Play a song on YouTube Music, click the clock,
and a little world grows on the spinning record. Every song gets another one, picked at random from 14.

![The dropdown opens, the tonearm swings over and a camp under northern lights grows on the record](docs/play.webp)

It is written in Rust and draws every picture itself, point by point, with a layer of tiny characters
on top. There is no video, no 3D engine and no web page behind it.

## What it does

<table>
<tr>
<td width="33%" valign="top"><img src="docs/new-song.webp" alt="One world sinks into the record and a coral reef grows in its place"><br><b>New song, new world</b><br>The old world sinks into the record and the next one grows. The same world never comes twice in a row.</td>
<td width="33%" valign="top"><img src="docs/alive.webp" alt="A rocket comes down and lands on a moon base"><br><b>The worlds are alive</b><br>Things move on their own: here a rocket comes back to its moon base. The lamp's colour changes with the world and lights the whole room.</td>
<td width="33%" valign="top"><img src="docs/pause.webp" alt="On pause the tonearm swings back and the record stops, on play it starts again"><br><b>Pause stops the record</b><br>The arm swings back to its rest and everything stands still. Press play and it goes on where it was.</td>
</tr>
</table>

- With no music the record is gone and the dropdown looks as it always did.
- Ordinary videos and ads do not start it. When an ad comes after a song, the record stays.
- The turntable's own buttons are only for looks. Use the music buttons below it.

## The worlds

<table>
<tr>
<td width="33%" valign="top"><img src="docs/worlds/00-koi-garden.webp" alt="Koi garden"><br><b>0. Koi garden</b><br>Fish circle in the pond, maple leaves fall</td>
<td width="33%" valign="top"><img src="docs/worlds/01-snowy-village.webp" alt="Snowy village"><br><b>1. Snowy village</b><br>A steam train runs round it in the snow</td>
<td width="33%" valign="top"><img src="docs/worlds/02-night-city.webp" alt="Night city"><br><b>2. Night city</b><br>Rain, neon signs, headlights on wet roads</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/worlds/03-lighthouse.webp" alt="Lighthouse"><br><b>3. Lighthouse</b><br>Big waves, a small boat, a turning beam, lightning</td>
<td width="33%" valign="top"><img src="docs/worlds/04-moon-base.webp" alt="Moon base"><br><b>4. Moon base</b><br>A rocket leaves and lands again, a rover drives its round</td>
<td width="33%" valign="top"><img src="docs/worlds/05-desert-oasis.webp" alt="Desert oasis"><br><b>5. Desert oasis</b><br>A camel caravan passes the pyramids</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/worlds/06-volcano-island.webp" alt="Volcano island"><br><b>6. Volcano island</b><br>Lava flows down and steams in the sea</td>
<td width="33%" valign="top"><img src="docs/worlds/07-coral-reef.webp" alt="Coral reef"><br><b>7. Coral reef</b><br>Fish, a turtle and jellyfish over sunken ruins</td>
<td width="33%" valign="top"><img src="docs/worlds/08-funfair.webp" alt="Funfair"><br><b>8. Funfair</b><br>Big wheel, carousel, roller coaster, fireworks</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/worlds/09-cherry-blossom-temple.webp" alt="Cherry-blossom temple"><br><b>9. Cherry-blossom temple</b><br>Petals drift around a pagoda and red gates</td>
<td width="33%" valign="top"><img src="docs/worlds/10-tulip-fields.webp" alt="Tulip fields"><br><b>10. Tulip fields</b><br>Windmills turn, a barge goes up the canal and back</td>
<td width="33%" valign="top"><img src="docs/worlds/11-northern-lights-camp.webp" alt="Northern lights camp"><br><b>11. Northern lights camp</b><br>A campfire, a canoe on the lake, moving lights</td>
</tr>
<tr>
<td width="33%" valign="top"><img src="docs/worlds/12-castle.webp" alt="Castle"><br><b>12. Castle</b><br>A dragon circles the keep and breathes fire</td>
<td width="33%" valign="top"><img src="docs/worlds/13-concert.webp" alt="Concert"><br><b>13. Concert</b><br>A jumping crowd, light beams, dancing bars</td>
</tr>
</table>

The concert's lights and bars move by themselves, not with the song.

## Install

You need:

- **GNOME Shell 42**, the one in Ubuntu 22.04. Check with `gnome-shell --version`. Newer versions load
  extensions in another way, so it does not work there.
- **YouTube Music in a browser.** Made and tested with Brave. Other browsers that show their music in the
  clock dropdown should work too, but have not been tried.

Then:

1. Install Rust from <https://rustup.rs>, and git and a linker with `sudo apt install git gcc`. The Rust
   in Ubuntu 22.04's own packages is too old.

2. Get it and build it. It has to be in exactly this folder, because the extension looks for it there:

   ```sh
   git clone https://github.com/AnubhavBayard/record-worlds ~/.local/share/record-worlds
   cd ~/.local/share/record-worlds
   ~/.cargo/bin/cargo build --release
   ```

3. Add it to GNOME:

   ```sh
   mkdir -p ~/.local/share/gnome-shell/extensions
   ln -s ~/.local/share/record-worlds/extension ~/.local/share/gnome-shell/extensions/record-worlds@local
   ```

4. Log out and in again, then switch it on:

   ```sh
   gnome-extensions enable record-worlds@local
   ```

5. Play a song on YouTube Music and click the clock.

From then on it starts by itself when you log in.

| To | Do |
|---|---|
| switch it off or on | `gnome-extensions disable record-worlds@local`, or `enable` |
| update it | in its folder: `git pull`, `~/.cargo/bin/cargo build --release`, then log out and in |
| remove it | see the end of this page |

## If no record appears

- **Wait a moment.** Between two songs the browser takes its music away for two or three seconds, and the
  record goes with it.
- **Keep YouTube Music's tab in front of its window.** The song is recognised by the window's title, and
  that shows only the front tab. YouTube Music installed as an app avoids this, because it has a
  window of its own. The window may be minimised.
- **Ask GNOME:** `gnome-extensions info record-worlds@local`
  - *does not exist*: log out and in again, or check the link from step 3.
  - *ERROR*: the program is missing. Check the folder and the build from step 2.
  - *ENABLED*: look for messages with `journalctl --user -b | grep record-worlds`.

## How it works

```text
browser ──(what is playing)──> Rust program ──(picture in memory)──> GNOME extension ──> clock dropdown
                                     ^                                       │
                                     └──(window titles, open or closed)──────┘
```

1. **Listening.** Browsers announce their music on the desktop's message bus (MPRIS), the same source
   that GNOME's own music buttons use. They give the title but not the website.
2. **Is it YouTube Music?** Its window is called `Song | YouTube Music`, and just `YouTube Music` during an
   ad. A song counts only when a window title holds both the song and "YouTube Music".
3. **The world** is a cloud of up to about a hundred thousand coloured points, built once per song. For
   each picture the program turns the cloud, works out light and shadow, and adds what moves by itself.
4. **The player and the room** are painted once at the start. Each pixel remembers its own colour and how
   much lamp light it gives back, so one lamp can recolour everything. Only the tonearm, the vinyl's
   shine, the label and the platter's dots change afterwards.
5. **Showing it.** Only an extension can add something to GNOME's panel. So a small one starts the
   program, shows the pictures it draws and tells it when the dropdown opens and closes.

Nothing leaves your computer: the program makes no network connections.

### Battery

It draws only while the dropdown is open and the record turns. Measured on one laptop in December 2026:
about 32% of one processor core while open, nothing measurable while closed or paused. One picture takes
4.9 ms on average at full processor speed, and it shows 24 of them a second.

### The files

| File | What is in it |
|---|---|
| `src/main.rs` | what happens when: songs, pauses, opening and closing |
| `src/music.rs` | finds out what is playing |
| `src/draw.rs` | turns points into a picture: light, shadow, glow, characters |
| `src/player.rs` | the turntable, the tonearm and the lamp |
| `src/room.rs` | the room: window, shelves, print, plant |
| `src/world.rs` | the building tools and worlds 0 to 3 |
| `src/world/scenes.rs` | worlds 4 to 13 |
| `extension/` | the GNOME part |

## Make your own world

1. Write a function in `src/world/scenes.rs` that returns a `World`. The ones there show how: `ground`,
   `blob`, `tube`, `block`, `roof` and `tree` do most of the work, and a function called `live` adds what
   moves.
2. Add it to the list `ALL` in `src/world.rs`.
3. Build it, then look at it without playing any music. This is world 0 after 6 seconds:

   ```sh
   ~/.cargo/bin/cargo build --release
   target/release/record-worlds still 0 6 > a.rgba
   ffmpeg -f rawvideo -pixel_format rgba -video_size 405x290 -i a.rgba a.png
   ```

4. Run `~/.cargo/bin/cargo test --release`. It checks that every world fits on the record and that nothing
   in it breaks while it moves.
5. Switch the extension off and on to see it in the dropdown. After a change in `extension.js`, log out
   and in instead.

## Remove

```sh
gnome-extensions disable record-worlds@local
rm ~/.local/share/gnome-shell/extensions/record-worlds@local
rm -r ~/.local/share/record-worlds
```
