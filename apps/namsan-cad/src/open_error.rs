//! Turns what the engine says about a failed open into a problem a person can act on.
//! The engine's text is English and technical; the app shows a localized explanation of the
//! likely cause and keeps the original as a small "details" line.

use crate::strings::Key;

/// Why a drawing could not be opened, as far as the file name, size and message tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    /// Zero bytes.
    Empty,
    /// Not a DWG or DXF.
    Unsupported,
    /// Over the size the app reads.
    TooLarge,
    /// A `.dwg` that did not decode: damaged, or a version not read.
    Dwg,
    /// A `.dxf` that did not parse.
    Dxf,
    /// The copy could not be made or read.
    Unreadable,
    /// Took longer than the time limit and was stopped.
    TimedOut,
    /// A big DWG, and the isolated reader is not available on this device.
    TooLargeHere,
}

impl Problem {
    pub fn title(self) -> Key {
        match self {
            Self::Empty => Key::ErrEmptyTitle,
            Self::Unsupported => Key::ErrUnsupportedTitle,
            Self::TooLarge => Key::ErrTooLargeTitle,
            Self::Dwg | Self::Dxf => Key::ErrCorruptTitle,
            Self::Unreadable => Key::ErrUnreadableTitle,
            Self::TimedOut => Key::ErrTimeoutTitle,
            Self::TooLargeHere => Key::ErrTooLargeTitle,
        }
    }

    pub fn hint(self) -> Key {
        match self {
            Self::Empty => Key::ErrEmptyHint,
            Self::Unsupported => Key::ErrUnsupportedHint,
            Self::TooLarge => Key::ErrTooLargeHint,
            Self::Dwg => Key::ErrDwgHint,
            Self::Dxf => Key::ErrDxfHint,
            Self::Unreadable => Key::ErrUnreadableHint,
            Self::TimedOut => Key::ErrTimeoutHint,
            Self::TooLargeHere => Key::ErrTooLargeHereHint,
        }
    }
}

fn extension(name: &str) -> String {
    name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default()
}

/// The message `library.rs` gives a DWG refused for its size when there is no isolated reader.
pub const TOO_LARGE_HERE: &str = "dwg too large for in-process reading";

/// Classify a failure of `name` (`size` bytes) whose engine message is `raw`.
pub fn classify(name: &str, size: u64, raw: &str) -> Problem {
    let low = raw.to_ascii_lowercase();
    if size == 0 {
        return Problem::Empty;
    }
    if low.contains("timed out") {
        return Problem::TimedOut;
    }
    if low.contains(TOO_LARGE_HERE) {
        return Problem::TooLargeHere;
    }
    if low.contains("larger than") || low.contains("too large") || low.contains("too big") {
        return Problem::TooLarge;
    }
    if low.contains("could not start") || low.contains("no such file") || low.contains("permission denied") || low.contains("could not be read") {
        return Problem::Unreadable;
    }
    match extension(name).as_str() {
        "dwg" => Problem::Dwg,
        "dxf" => Problem::Dxf,
        _ if low.contains("unsupported file type") => Problem::Unsupported,
        _ => Problem::Unsupported,
    }
}

/// The engine message without its `open:` prefix, the private path of the copy, and any
/// excess length, for the small details line.
pub fn detail(raw: &str, max_chars: usize) -> String {
    let mut s = raw.trim();
    s = s.strip_prefix("open:").unwrap_or(s).trim();
    s = s.strip_prefix("invalid parameters for `open`:").unwrap_or(s).trim();
    // Messages start with the file's path: hide the private location, keep the file name.
    let s = match s.split_once(": ") {
        Some((path, rest)) if path.contains('/') => rest.to_owned(),
        _ => s.to_owned(),
    };
    if s.chars().count() <= max_chars {
        return s;
    }
    s.chars().take(max_chars.saturating_sub(1)).collect::<String>() + "…"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_files_are_called_empty_whatever_the_message() {
        assert_eq!(classify("a.dwg", 0, "open: x: not a drawing"), Problem::Empty);
    }

    #[test]
    fn by_extension_and_message() {
        assert_eq!(classify("a.dwg", 100, "open: bad header"), Problem::Dwg);
        assert_eq!(classify("A.DXF", 100, "open: unexpected end"), Problem::Dxf);
        assert_eq!(classify("notes.txt", 100, "open: unsupported file type `txt`"), Problem::Unsupported);
        assert_eq!(classify("noext", 100, "open: whatever"), Problem::Unsupported);
        assert_eq!(classify("a.dwg", 100, "open: file is larger than 512 MB"), Problem::TooLarge);
        assert_eq!(classify("a.dwg", 100, "open: /x/a.dwg: the file could not be read"), Problem::Unreadable);
        assert_eq!(classify("a.dwg", 100, "open: timed out after 120 s"), Problem::TimedOut);
        assert_eq!(classify("a.dwg", 100, &format!("open: {TOO_LARGE_HERE}")), Problem::TooLargeHere);
    }

    #[test]
    fn every_problem_has_a_title_and_hint() {
        for p in [Problem::Empty, Problem::Unsupported, Problem::TooLarge, Problem::Dwg, Problem::Dxf, Problem::Unreadable, Problem::TimedOut, Problem::TooLargeHere] {
            assert_ne!(p.title(), p.hint());
        }
    }

    #[test]
    fn detail_hides_the_private_path_and_is_cut() {
        assert_eq!(detail("open: /data/user/0/app/files/recent/ab/a.dwg: bad header", 80), "bad header");
        assert_eq!(detail("open: short", 80), "short");
        assert_eq!(detail("invalid parameters for `open`: DWG: bad", 80), "DWG: bad");
        let long = detail(&"x".repeat(300), 20);
        assert_eq!(long.chars().count(), 20);
        assert!(long.ends_with('…'));
    }
}
