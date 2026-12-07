//! Panics: written to the log and to a small file, so the next start can say "there was a problem
//! last time". Nothing leaves the device. Only the file and the formatting are here (testable on
//! the desktop); `install` sets the hook.
//!
//! Panics on the app's own helper threads (named `namsan-...`: reading a drawing, exporting) are
//! caught by their callers and shown as an ordinary failure, so they are logged but do not leave
//! a notice. A panic anywhere else ends the app, and the notice is what the next start shows.

use std::fs;
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};

use crate::gpu::{self, Record};

/// Longest report kept (bytes of text).
const MAX_REPORT: usize = 1024;
/// Prefix of the helper threads whose panics are handled.
const HANDLED_PREFIX: &str = "namsan-";

fn report_path(root: &Path) -> PathBuf {
    root.join("last_problem.txt")
}

/// `text` cut to at most `max` characters.
fn cut(text: &str, max: usize) -> String {
    if text.chars().count() <= max { text.to_owned() } else { text.chars().take(max.saturating_sub(1)).collect::<String>() + "…" }
}

/// One line describing a panic: where, on which thread, and what it said.
pub fn describe(thread: &str, location: Option<&str>, message: &str) -> String {
    cut(&format!("{thread} @ {}: {message}", location.unwrap_or("?")), MAX_REPORT)
}

/// Whether a panic at `location` came from the graphics stack (wgpu, glow, glutin, eframe).
pub fn is_graphics_panic(location: Option<&str>) -> bool {
    location.is_some_and(|l| ["wgpu", "glow", "glutin", "eframe"].iter().any(|g| l.contains(g)))
}

/// Whether a panic on `thread` ends the app (the notice is for those).
pub fn is_fatal(thread: &str) -> bool {
    !thread.starts_with(HANDLED_PREFIX)
}

fn payload_text(info: &PanicHookInfo<'_>) -> String {
    let p = info.payload();
    p.downcast_ref::<&str>().map(|s| (*s).to_owned()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_else(|| "(no message)".to_owned())
}

/// Log every panic, and keep a report of the ones that end the app in `root`.
pub fn install(root: PathBuf) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current().name().unwrap_or("unnamed").to_owned();
        let location = info.location().map(|l| format!("{}:{}", l.file(), l.line()));
        let line = describe(&thread, location.as_deref(), &payload_text(info));
        log::error!("PANIC {line}");
        if is_fatal(&thread) {
            let _ = fs::write(report_path(&root), &line);
            // The graphics path was still "being tried", but this was the app's own bug and not
            // the driver's: the next start must not fall back to a worse path because of it.
            if !is_graphics_panic(location.as_deref())
                && let Some(Record { plan, worked: false }) = gpu::load(&root)
            {
                gpu::save(&root, Record { plan, worked: true });
            }
        }
        previous(info);
    }));
}

/// The report the last run left, if any.
pub fn pending(root: &Path) -> Option<String> {
    fs::read_to_string(report_path(root)).ok().filter(|s| !s.trim().is_empty())
}

/// Forget the report (the user has seen it).
pub fn dismiss(root: &Path) {
    let _ = fs::remove_file(report_path(root));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_report_says_where_and_what_and_is_bounded() {
        assert_eq!(describe("main", Some("src/a.rs:3"), "boom"), "main @ src/a.rs:3: boom");
        assert_eq!(describe("t", None, "x"), "t @ ?: x");
        assert_eq!(describe("t", None, &"y".repeat(5000)).chars().count(), MAX_REPORT);
    }

    #[test]
    fn graphics_panics_are_told_from_the_apps_own() {
        assert!(is_graphics_panic(Some("/home/x/.cargo/registry/src/wgpu-27/src/api/surface.rs:10")));
        assert!(is_graphics_panic(Some("eframe/src/native/run.rs:3")));
        assert!(!is_graphics_panic(Some("apps/namsan-cad/src/ui/sheet.rs:99")));
        assert!(!is_graphics_panic(None));
    }

    #[test]
    fn helper_threads_are_not_fatal() {
        assert!(!is_fatal("namsan-open"));
        assert!(is_fatal("main"));
        assert!(is_fatal("unnamed"));
    }

    /// The installed hook writes the report for a fatal panic and keeps the graphics record from
    /// blaming the driver for it. (One test installs the process-wide hook.)
    #[test]
    fn a_fatal_panic_leaves_a_report_and_pins_the_graphics_path() {
        let dir = std::env::temp_dir().join(format!("namsan-crash-hook-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        gpu::save(&dir, Record { plan: gpu::Plan::Auto, worked: false });
        install(dir.clone());
        let handled = std::thread::Builder::new().name("namsan-open".into()).spawn(|| std::panic::panic_any("handled")).map(|h| h.join().is_err());
        assert_eq!(handled.ok(), Some(true));
        assert_eq!(pending(&dir), None, "a handled helper-thread panic leaves no notice");
        let fatal = std::thread::Builder::new().name("crash-test-fatal".into()).spawn(|| std::panic::panic_any("boom")).map(|h| h.join().is_err());
        assert_eq!(fatal.ok(), Some(true));
        let report = pending(&dir).unwrap_or_default();
        assert!(report.contains("crash-test-fatal") && report.contains("boom"), "{report}");
        assert_eq!(gpu::load(&dir), Some(Record { plan: gpu::Plan::Auto, worked: true }));
        let _ = std::panic::take_hook();
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_hook_leaves_a_report_that_is_pending_until_dismissed() {
        let dir = std::env::temp_dir().join(format!("namsan-crash-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        assert_eq!(pending(&dir), None);
        fs::write(report_path(&dir), "main @ x.rs:1: boom").ok();
        assert_eq!(pending(&dir).as_deref(), Some("main @ x.rs:1: boom"));
        dismiss(&dir);
        assert_eq!(pending(&dir), None);
        let _ = fs::remove_dir_all(&dir);
    }
}
