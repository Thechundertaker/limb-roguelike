//! Settings kept between runs and launches: map zoom, panel sizes, the
//! window size, how loud it is, what the tutorial and the contextual hints remember, and the
//! player's choices from the "Customise UI" screen. Stored as plain `key=value` lines in
//! `$XDG_CONFIG_HOME/game/settings.txt` (else `$HOME/.config/game/`, or
//! `%APPDATA%\game\` on Windows), falling back to `settings.txt` in the
//! current directory. Unknown keys and bad lines are ignored, so an old or
//! hand-edited file never stops the game from starting.

use std::path::PathBuf;

use crate::audio::Volumes;
use crate::hints::Seen;
use crate::ui::prefs::Prefs;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// Map zoom: 1.0 is the base 16x22 px tile. Clamped on use.
    pub zoom: f32,
    /// Width of the sidebar in pixels.
    pub sidebar_w: f32,
    /// Height of the message log under the map, in pixels.
    pub log_h: f32,
    /// Window size at the last save, used for the next launch.
    pub window_w: f32,
    pub window_h: f32,
    /// The tutorial that starts the first run was played or skipped
    /// (`crate::first_run`).
    pub tutorial_offered: bool,
    /// The tutorial was played to its end.
    pub tutorial_completed: bool,
    /// Contextual hints are on.
    pub hints: bool,
    /// The contextual hints already shown.
    pub hints_seen: Seen,
    /// What is shown, where, and how big.
    pub ui: Prefs,
    pub volumes: Volumes,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            zoom: 1.0,
            sidebar_w: crate::ui::SIDEBAR_W,
            log_h: crate::ui::LOG_H,
            window_w: crate::ui::WINDOW_W,
            window_h: crate::ui::WINDOW_H,
            tutorial_offered: false,
            tutorial_completed: false,
            hints: true,
            hints_seen: Seen::default(),
            ui: Prefs::default(),
            volumes: Volumes::default(),
        }
    }
}

impl Settings {
    /// Read settings from text, starting from the defaults.
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else { continue };
            match key.trim() {
                "tutorial_offered" => s.tutorial_offered = value.trim() == "1",
                "tutorial_completed" => s.tutorial_completed = value.trim() == "1",
                "hints" => s.hints = value.trim() != "0",
                "hints_seen" => s.hints_seen = Seen::parse(value),
                // 0 is a volume like any other.
                "volume" => parse_volume(value, &mut s.volumes.all),
                "volume_effects" => parse_volume(value, &mut s.volumes.effects),
                "volume_background" => parse_volume(value, &mut s.volumes.background),
                key => s.ui.parse_line(key, value),
            }
            let Ok(v) = value.trim().parse::<f32>() else { continue };
            if !v.is_finite() || v <= 0.0 {
                continue;
            }
            match key.trim() {
                "zoom" => s.zoom = v,
                "sidebar_w" => s.sidebar_w = v,
                "log_h" => s.log_h = v,
                "window_w" => s.window_w = v,
                "window_h" => s.window_h = v,
                _ => {}
            }
        }
        s
    }

    pub fn serialize(&self) -> String {
        format!(
            "# Settings (delete this file to reset)\nzoom={:.3}\nsidebar_w={:.0}\nlog_h={:.0}\nwindow_w={:.0}\nwindow_h={:.0}\ntutorial_offered={}\ntutorial_completed={}\nhints={}\nhints_seen={}\nvolume={}\nvolume_effects={}\nvolume_background={}\n{}",
            self.zoom,
            self.sidebar_w,
            self.log_h,
            self.window_w,
            self.window_h,
            u8::from(self.tutorial_offered),
            u8::from(self.tutorial_completed),
            u8::from(self.hints),
            self.hints_seen.serialize(),
            self.volumes.all,
            self.volumes.effects,
            self.volumes.background,
            self.ui.serialize()
        )
    }

    /// Load from the settings file, or the defaults if there is none.
    pub fn load() -> Settings {
        let text = candidate_paths().into_iter().find_map(|p| std::fs::read_to_string(p).ok());
        text.map(|t| Settings::parse(&t)).unwrap_or_default()
    }

    /// Write the settings file; tries the per-user path, then the current
    /// directory. Failure is silent: losing a zoom level is not worth a crash.
    pub fn save(&self) {
        let text = self.serialize();
        for path in candidate_paths() {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if std::fs::write(&path, &text).is_ok() {
                return;
            }
        }
    }
}

/// A volume from 0 to 100; anything else leaves `to` as it is.
fn parse_volume(value: &str, to: &mut u32) {
    if let Some(v) = value.trim().parse().ok().filter(|v| *v <= 100) {
        *to = v;
    }
}

/// Where the settings file may live, most preferred first.
fn candidate_paths() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = user_dir().into_iter().map(|d| d.join("settings.txt")).collect();
    out.push(PathBuf::from("settings.txt"));
    out
}

/// The name of the per-user folder: the game's first name. It stays when the
/// game is renamed, or players would lose their settings, and the save and
/// high scores that are kept there.
const USER_FOLDER: &str = "game";

/// The game's per-user folder (it may not exist yet).
pub fn user_dir() -> Option<PathBuf> {
    let env_dir = |var: &str| std::env::var_os(var).filter(|v| !v.is_empty()).map(PathBuf::from);
    if cfg!(windows) {
        return env_dir("APPDATA").map(|d| d.join(USER_FOLDER));
    }
    if let Some(d) = env_dir("XDG_CONFIG_HOME") {
        return Some(d.join(USER_FOLDER));
    }
    let home = env_dir("HOME")?;
    let base =
        if cfg!(target_os = "macos") { home.join("Library").join("Application Support") } else { home.join(".config") };
    Some(base.join(USER_FOLDER))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_keeps_the_name_players_have_files_under() {
        // None only where the machine has no home folder.
        if let Some(dir) = user_dir() {
            assert!(dir.ends_with("game"), "{}", dir.display());
        }
    }

    #[test]
    fn round_trips() {
        let s = Settings {
            zoom: 1.5,
            sidebar_w: 400.0,
            log_h: 200.0,
            window_w: 1500.0,
            window_h: 900.0,
            ..Settings::default()
        };
        assert_eq!(Settings::parse(&s.serialize()), s);
    }

    #[test]
    fn volumes_round_trip_down_to_silence() {
        for volumes in [Volumes { all: 0, effects: 35, background: 60 }, Volumes { all: 80, effects: 0, background: 0 }]
        {
            let s = Settings { volumes, ..Settings::default() };
            assert_eq!(Settings::parse(&s.serialize()), s);
        }
        let d = Volumes::default();
        assert_eq!(Settings::parse("volume=101\nvolume_effects=-5").volumes, d);
        assert_eq!(Settings::parse("zoom=1.5").volumes, d, "a file from before there was sound");
    }

    #[test]
    fn hints_and_the_tutorial_flag_round_trip() {
        use crate::hints::Hint;
        // A file from before they existed: hints on, tutorial not offered.
        let old = Settings::parse("zoom=1.5");
        assert!(old.hints && !old.tutorial_offered && old.hints_seen == Seen::default());
        let mut s = Settings { hints: false, tutorial_offered: true, tutorial_completed: true, ..Settings::default() };
        s.hints_seen.add(Hint::Mulch);
        s.hints_seen.add(Hint::Ability);
        assert!(s
            .serialize()
            .contains("tutorial_offered=1\ntutorial_completed=1\nhints=0\nhints_seen=mulch,ability\n"));
        assert_eq!(Settings::parse(&s.serialize()), s);
    }

    #[test]
    fn ignores_junk_and_keeps_defaults() {
        let s = Settings::parse("zoom=abc\nnonsense\nsidebar_w = 300\nlog_h=-5\nfoo=1\n# zoom=9\nwindow_w=inf");
        let d = Settings::default();
        assert_eq!(s.zoom, d.zoom);
        assert_eq!(s.sidebar_w, 300.0);
        assert_eq!(s.log_h, d.log_h);
        assert_eq!(s.window_w, d.window_w);
    }

    #[test]
    fn empty_text_is_default() {
        assert_eq!(Settings::parse(""), Settings::default());
    }
}
