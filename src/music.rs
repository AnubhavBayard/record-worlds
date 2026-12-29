//! Finds out what is playing.
//!
//! Browsers report the title and the play state of their media on the session bus, but not the
//! site. YouTube Music puts the song in its window title ("Song | YouTube Music"), so a track
//! counts only when such a window names it. While an ad plays, the window is just "YouTube Music".

use std::collections::HashMap;
use zbus::blocking::{connection, fdo::DBusProxy, Connection, MessageIterator};
use zbus::zvariant::OwnedValue;

const PLAYER: &str = "org.mpris.MediaPlayer2";
const PATH: &str = "/org/mpris/MediaPlayer2";

#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub title: String,
    pub playing: bool,
}

#[derive(Debug, PartialEq)]
pub enum Heard<'a> {
    Song(&'a Track),
    Ad { playing: bool },
    Nothing,
}

pub fn judge<'a>(tracks: &'a [Track], windows: &[String]) -> Heard<'a> {
    let plain = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let windows: Vec<String> = windows.iter().map(|w| plain(w)).filter(|w| w.contains("YouTube Music")).collect();
    let named = |t: &&Track| {
        let title = plain(&t.title);
        !title.is_empty() && windows.iter().any(|w| w != "YouTube Music" && w.contains(&title))
    };
    if let Some(song) = tracks.iter().find(named) {
        Heard::Song(song)
    } else if !tracks.is_empty() && windows.iter().any(|w| w == "YouTube Music") {
        Heard::Ad { playing: tracks.iter().any(|t| t.playing) }
    } else {
        Heard::Nothing
    }
}

/// Calls `tell` with everything that is playing or paused, now and after every change.
pub fn watch(mut tell: impl FnMut(Vec<Track>)) -> zbus::Result<()> {
    let bus = connection::Builder::session()?.build()?;
    let names = DBusProxy::new(&bus)?;
    for rule in [
        format!("type='signal',interface='org.freedesktop.DBus.Properties',path='{PATH}'"),
        format!("type='signal',member='NameOwnerChanged',arg0namespace='{PLAYER}'"),
    ] {
        names.add_match_rule(rule.as_str().try_into()?)?;
    }
    let mut last = None;
    let signals = MessageIterator::from(&bus);
    let mut look = || -> zbus::Result<()> {
        let now: Vec<Track> = names
            .list_names()?
            .iter()
            .filter(|n| n.starts_with(PLAYER))
            .filter_map(|n| track(&bus, n.as_str()))
            .collect();
        if last.as_ref() != Some(&now) {
            last = Some(now.clone());
            tell(now);
        }
        Ok(())
    };
    look()?;
    for message in signals {
        let header = message?;
        let header = header.header();
        let member = header.member().map(|m| m.as_str());
        if matches!(member, Some("PropertiesChanged" | "NameOwnerChanged")) {
            look()?;
        }
    }
    Ok(())
}

/// A player can vanish between being listed and being asked, so a failure means "no track".
fn track(bus: &Connection, name: &str) -> Option<Track> {
    let reply = bus
        .call_method(Some(name), PATH, Some("org.freedesktop.DBus.Properties"), "GetAll", &(format!("{PLAYER}.Player"),))
        .ok()?;
    let mut all: HashMap<String, OwnedValue> = reply.body().deserialize().ok()?;
    let status = String::try_from(all.remove("PlaybackStatus")?).ok()?;
    let mut about: HashMap<String, OwnedValue> = all.remove("Metadata")?.try_into().ok()?;
    let title = String::try_from(about.remove("xesam:title")?).ok()?;
    (status != "Stopped").then(|| Track { title, playing: status == "Playing" })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(title: &str) -> Track {
        Track { title: title.into(), playing: true }
    }

    #[test]
    fn only_youtube_music_counts() {
        let song = [track("Never Gonna Give You Up")];
        let on = |w: &[&str]| w.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        // Titles as recorded from Brave; the installed app may put its name in front.
        assert_eq!(judge(&song, &on(&["Never Gonna Give You Up | YouTube Music"])), Heard::Song(&song[0]));
        assert_eq!(judge(&song, &on(&["YouTube Music - Never Gonna Give You Up | YouTube Music"])), Heard::Song(&song[0]));
        assert_eq!(judge(&song, &on(&["Never Gonna Give You Up - YouTube"])), Heard::Nothing);
        assert_eq!(judge(&song, &on(&["Files"])), Heard::Nothing);
        assert_eq!(judge(&[track("Buy soap")], &on(&["YouTube Music"])), Heard::Ad { playing: true });
        assert_eq!(judge(&[track("")], &on(&["Some Song | YouTube Music"])), Heard::Nothing);
        assert_eq!(judge(&[], &on(&["YouTube Music"])), Heard::Nothing);
        // A video in another browser does not hide the song.
        let both = [track("Cat video"), track("Never Gonna Give You Up")];
        assert_eq!(judge(&both, &on(&["Never Gonna Give You Up | YouTube Music"])), Heard::Song(&both[1]));
    }
}
