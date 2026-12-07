//! Which graphics path the app starts with, and how it falls back when one does not work.
//!
//! The paths, from best to last resort: wgpu with its default backends (Vulkan first), wgpu with
//! OpenGL ES only, and no wgpu at all (egui draws the drawing with plain shapes through eframe's
//! glow renderer). winit cannot create a second event loop in an Android process, so a failed
//! path cannot simply be retried: a small state file records what the last start tried and
//! whether a frame was shown, and the next start moves one path down when it was not. That also
//! covers a driver that crashes the process instead of reporting an error. Pure logic plus one
//! small file, so it is tested on the desktop.

use std::fs;
use std::path::{Path, PathBuf};

/// A way to put the canvas on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Plan {
    /// wgpu, default backends (Vulkan, with GL as a second adapter).
    Auto,
    /// wgpu on OpenGL ES only ("graphics compatibility").
    Gl,
    /// No wgpu: eframe's glow renderer, the canvas drawn with egui shapes.
    NoWgpu,
}

impl Plan {
    fn code(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Gl => "gl",
            Self::NoWgpu => "nowgpu",
        }
    }

    fn from_code(s: &str) -> Option<Self> {
        Some(match s {
            "auto" => Self::Auto,
            "gl" => Self::Gl,
            "nowgpu" => Self::NoWgpu,
            _ => return None,
        })
    }

    /// The next path down; the last resort stays itself.
    pub fn worse(self) -> Self {
        match self {
            Self::Auto => Self::Gl,
            Self::Gl | Self::NoWgpu => Self::NoWgpu,
        }
    }
}

/// What the last start recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Record {
    pub plan: Plan,
    /// A frame was shown with `plan`.
    pub worked: bool,
}

impl Record {
    pub fn to_text(self) -> String {
        format!("{} {}", self.plan.code(), if self.worked { "ok" } else { "trying" })
    }

    pub fn from_text(s: &str) -> Option<Self> {
        let (plan, phase) = s.trim().split_once(' ')?;
        let worked = match phase {
            "ok" => true,
            "trying" => false,
            _ => return None,
        };
        Some(Self { plan: Plan::from_code(plan)?, worked })
    }
}

/// The path to start with: the user's compatibility choice (`force_gl`) at least, and no better
/// than what the record says worked (or one worse than what it says was being tried).
pub fn choose(force_gl: bool, last: Option<Record>) -> Plan {
    let floor = if force_gl { Plan::Gl } else { Plan::Auto };
    let from_record = match last {
        None => Plan::Auto,
        Some(Record { plan, worked: true }) => plan,
        Some(Record { plan, worked: false }) => plan.worse(),
    };
    floor.max(from_record)
}

/// The state file inside the app folder.
pub fn state_path(root: &Path) -> PathBuf {
    root.join("gpu_state")
}

/// What `root` records, `None` when nothing (or something unreadable) is there.
pub fn load(root: &Path) -> Option<Record> {
    Record::from_text(&fs::read_to_string(state_path(root)).ok()?)
}

/// Record `record`; failing to is logged and otherwise ignored.
pub fn save(root: &Path, record: Record) {
    if let Err(e) = fs::write(state_path(root), record.to_text()) {
        log::warn!("could not record the graphics path: {e}");
    }
}

/// Forget the record (the user changed the compatibility choice).
pub fn clear(root: &Path) {
    let _ = fs::remove_file(state_path(root));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(plan: Plan, worked: bool) -> Option<Record> {
        Some(Record { plan, worked })
    }

    #[test]
    fn a_first_start_uses_the_default_path() {
        assert_eq!(choose(false, None), Plan::Auto);
        assert_eq!(choose(true, None), Plan::Gl);
    }

    #[test]
    fn a_path_that_showed_a_frame_is_kept() {
        assert_eq!(choose(false, rec(Plan::Auto, true)), Plan::Auto);
        assert_eq!(choose(false, rec(Plan::Gl, true)), Plan::Gl);
        assert_eq!(choose(false, rec(Plan::NoWgpu, true)), Plan::NoWgpu);
    }

    #[test]
    fn a_path_that_never_showed_a_frame_is_left() {
        assert_eq!(choose(false, rec(Plan::Auto, false)), Plan::Gl);
        assert_eq!(choose(false, rec(Plan::Gl, false)), Plan::NoWgpu);
        assert_eq!(choose(false, rec(Plan::NoWgpu, false)), Plan::NoWgpu);
    }

    #[test]
    fn the_users_choice_is_a_floor_not_a_ceiling() {
        assert_eq!(choose(true, rec(Plan::Auto, true)), Plan::Gl);
        assert_eq!(choose(true, rec(Plan::Gl, false)), Plan::NoWgpu);
    }

    #[test]
    fn records_round_trip_and_garbage_is_ignored() {
        for plan in [Plan::Auto, Plan::Gl, Plan::NoWgpu] {
            for worked in [true, false] {
                let r = Record { plan, worked };
                assert_eq!(Record::from_text(&r.to_text()), Some(r));
            }
        }
        assert_eq!(Record::from_text("vulkan ok"), None);
        assert_eq!(Record::from_text("gl maybe"), None);
        assert_eq!(Record::from_text(""), None);
    }

    #[test]
    fn the_file_is_read_written_and_cleared() {
        let dir = std::env::temp_dir().join(format!("namsan-gpu-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        assert_eq!(load(&dir), None);
        save(&dir, Record { plan: Plan::Gl, worked: false });
        assert_eq!(load(&dir), Some(Record { plan: Plan::Gl, worked: false }));
        clear(&dir);
        assert_eq!(load(&dir), None);
        let _ = fs::remove_dir_all(&dir);
    }
}
