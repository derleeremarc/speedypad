//! Einstellungen und Sitzung (offene Tabs) unter %APPDATA%\SpeedyPad
//! (macOS: ~/Library/Application Support/SpeedyPad, Linux: ~/.config/speedypad).
//!
//! - `settings.json`: Sprache, Zeilenumbruch, Schriftgröße, zuletzt geöffnet …
//! - `session.json`: offene Tabs mit Cursor-Position
//! - `backup\<id>.txt`: Inhalt von ungespeicherten Tabs (UTF-8), damit nach dem
//!   Schließen und erneuten Öffnen alles wieder da ist

use crate::i18n::Lang;
use crate::syntax;
use crate::textfile::{Encoding, Eol};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub lang: Option<Lang>,
    pub recent: Vec<PathBuf>,
    pub wrap: bool,
    pub font_size: f32,
    pub line_numbers: bool,
    pub match_case: bool,
    pub whole_word: bool,
    pub regex: bool,
    pub show_whitespace: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            lang: None,
            recent: vec![],
            wrap: false,
            font_size: 14.0,
            line_numbers: true,
            match_case: false,
            whole_word: false,
            regex: false,
            show_whitespace: false,
        }
    }
}

impl Settings {
    pub fn add_recent(&mut self, p: &Path) {
        self.recent.retain(|x| x != p);
        self.recent.insert(0, p.to_path_buf());
        self.recent.truncate(12);
    }
}

#[derive(Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct SessionTab {
    pub id: u64,
    pub path: Option<PathBuf>,
    /// Name für unbenannte Tabs („Neu 1“)
    pub title: String,
    /// Ungespeicherter Inhalt liegt in backup\<id>.txt
    pub backup: bool,
    pub encoding: Encoding,
    pub eol: Eol,
    pub syntax: Option<syntax::Lang>,
    pub cursor: usize,
}

#[derive(Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Session {
    pub tabs: Vec<SessionTab>,
    pub active: usize,
}

pub fn dir() -> PathBuf {
    #[cfg(windows)]
    return std::env::var("APPDATA").map(PathBuf::from).unwrap_or_else(|_| std::env::temp_dir()).join("SpeedyPad");
    #[cfg(target_os = "macos")]
    return home().join("Library/Application Support/SpeedyPad");
    #[cfg(all(unix, not(target_os = "macos")))]
    return std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home().join(".config")).join("speedypad");
}

#[cfg(not(windows))]
fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}

pub fn backup_dir() -> PathBuf {
    dir().join("backup")
}

pub fn backup_path(id: u64) -> PathBuf {
    backup_dir().join(format!("{id}.txt"))
}

fn read_json<T: for<'de> Deserialize<'de> + Default>(name: &str) -> T {
    std::fs::read_to_string(dir().join(name)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

/// Sicher schreiben: erst temporäre Datei, dann umbenennen (kein halbes JSON bei Absturz).
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)
}

fn write_json<T: Serialize>(name: &str, v: &T) {
    if let Ok(j) = serde_json::to_string_pretty(v) {
        let _ = write_atomic(&dir().join(name), j.as_bytes());
    }
}

pub fn load() -> Settings {
    let mut s: Settings = read_json("settings.json");
    s.font_size = s.font_size.clamp(6.0, 72.0);
    s
}

pub fn save(s: &Settings) {
    write_json("settings.json", s);
}

pub fn load_session() -> Session {
    read_json("session.json")
}

pub fn save_session(s: &Session) {
    write_json("session.json", s);
}
