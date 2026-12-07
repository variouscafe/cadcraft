//! The user's settings: appearance, lineweights, language, rotation lock. Pure data plus a small
//! JSON file (`settings.json` in the app-private folder), so it is tested on the desktop. A missing
//! or damaged file gives the defaults; unknown fields are ignored and missing ones keep their
//! default, so a newer or older build can read the same file.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};

/// How the app is coloured.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeChoice {
    /// Follow the system's dark mode.
    #[default]
    System,
    Light,
    Dark,
}

/// The interface language.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LangChoice {
    /// Follow the system language (Korean, else English).
    #[default]
    System,
    Ko,
    En,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub theme: ThemeChoice,
    pub language: LangChoice,
    /// Draw objects with their lineweights (off: hairlines, the clearest on a small screen).
    pub lineweights: bool,
    /// Keep the screen in its current orientation.
    pub rotation_lock: bool,
    /// Draw through OpenGL ES instead of Vulkan (a hidden option; takes effect on the next start).
    pub gl_compat: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { theme: ThemeChoice::System, language: LangChoice::System, lineweights: false, rotation_lock: false, gl_compat: false }
    }
}

impl ThemeChoice {
    fn code(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    fn from_code(s: &str) -> Option<Self> {
        Some(match s {
            "system" => Self::System,
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => return None,
        })
    }

    /// The number `MainActivity.setThemeMode` takes (0 system, 1 light, 2 dark).
    pub fn java_mode(self) -> i32 {
        match self {
            Self::System => 0,
            Self::Light => 1,
            Self::Dark => 2,
        }
    }
}

impl LangChoice {
    fn code(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Ko => "ko",
            Self::En => "en",
        }
    }

    fn from_code(s: &str) -> Option<Self> {
        Some(match s {
            "system" => Self::System,
            "ko" => Self::Ko,
            "en" => Self::En,
            _ => return None,
        })
    }
}

impl Settings {
    /// Whether the app draws dark, given whether the system is in dark mode.
    pub fn dark(&self, system_dark: bool) -> bool {
        match self.theme {
            ThemeChoice::System => system_dark,
            ThemeChoice::Light => false,
            ThemeChoice::Dark => true,
        }
    }

    /// The language code (`"ko"` or `"en"`) given whether the system language is Korean.
    pub fn language_code(&self, system_korean: bool) -> &'static str {
        match self.language {
            LangChoice::Ko => "ko",
            LangChoice::En => "en",
            LangChoice::System if system_korean => "ko",
            LangChoice::System => "en",
        }
    }

    pub fn to_json(&self) -> Value {
        json!({
            "theme": self.theme.code(),
            "language": self.language.code(),
            "lineweights": self.lineweights,
            "rotation_lock": self.rotation_lock,
            "gl_compat": self.gl_compat,
        })
    }

    /// Settings from file text; anything unreadable keeps its default.
    pub fn from_json_str(s: &str) -> Self {
        let mut out = Self::default();
        let Ok(v) = serde_json::from_str::<Value>(s) else { return out };
        if let Some(t) = v.get("theme").and_then(Value::as_str).and_then(ThemeChoice::from_code) {
            out.theme = t;
        }
        if let Some(l) = v.get("language").and_then(Value::as_str).and_then(LangChoice::from_code) {
            out.language = l;
        }
        if let Some(b) = v.get("lineweights").and_then(Value::as_bool) {
            out.lineweights = b;
        }
        if let Some(b) = v.get("rotation_lock").and_then(Value::as_bool) {
            out.rotation_lock = b;
        }
        if let Some(b) = v.get("gl_compat").and_then(Value::as_bool) {
            out.gl_compat = b;
        }
        out
    }

    /// Read `path`; the defaults when it is missing or damaged.
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path).map(|s| Self::from_json_str(&s)).unwrap_or_default()
    }

    /// Write to `path` (through a temporary file, so a crash never leaves half a file).
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, self.to_json().to_string())?;
        fs::rename(&tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_follow_the_system_with_hairlines() {
        let s = Settings::default();
        assert_eq!((s.theme, s.language, s.lineweights, s.rotation_lock, s.gl_compat), (ThemeChoice::System, LangChoice::System, false, false, false));
    }

    #[test]
    fn json_round_trips() {
        let s = Settings { theme: ThemeChoice::Dark, language: LangChoice::Ko, lineweights: true, rotation_lock: true, gl_compat: true };
        assert_eq!(Settings::from_json_str(&s.to_json().to_string()), s);
    }

    #[test]
    fn damaged_or_partial_files_keep_defaults() {
        assert_eq!(Settings::from_json_str("not json"), Settings::default());
        assert_eq!(Settings::from_json_str(""), Settings::default());
        let s = Settings::from_json_str(r#"{"theme":"light","language":"klingon","lineweights":"yes","extra":1}"#);
        assert_eq!(s, Settings { theme: ThemeChoice::Light, ..Settings::default() });
    }

    #[test]
    fn explicit_choices_beat_the_system() {
        let mut s = Settings::default();
        assert!(s.dark(true) && !s.dark(false));
        s.theme = ThemeChoice::Light;
        assert!(!s.dark(true));
        s.theme = ThemeChoice::Dark;
        assert!(s.dark(false));
        assert_eq!(s.language_code(true), "ko");
        s.language = LangChoice::En;
        assert_eq!(s.language_code(true), "en");
        s.language = LangChoice::Ko;
        assert_eq!(s.language_code(false), "ko");
    }

    #[test]
    fn save_and_load_use_a_file() {
        let dir = std::env::temp_dir().join(format!("namsan-settings-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let path = dir.join("settings.json");
        assert_eq!(Settings::load(&path), Settings::default());
        let s = Settings { lineweights: true, ..Settings::default() };
        assert!(s.save(&path).is_ok());
        assert_eq!(Settings::load(&path), s);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn java_modes_are_stable() {
        assert_eq!([ThemeChoice::System.java_mode(), ThemeChoice::Light.java_mode(), ThemeChoice::Dark.java_mode()], [0, 1, 2]);
    }
}
