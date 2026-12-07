//! Coming back after the system ended the app's process (low memory, "don't keep activities"):
//! the drawing that was open and where the view was. While a drawing is showing, a small note
//! (`filesDir/resume.json`) says which recent copy it is and the view; closing the drawing or
//! leaving the app removes it. The activity tells the app whether the system is restoring a
//! previous instance; only then is the note used, so a launch the user started opens the start screen.

use std::path::{Path, PathBuf};

use cadcraft_engine::View;
use cadcraft_geom::Vec2;
use serde_json::{Value, json};

const FILE: &str = "resume.json";

/// What to bring back.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    /// The recent-list id of the drawing's kept copy.
    pub id: String,
    /// The view when the user had moved it; `None` to fit the drawing as on any open.
    pub view: Option<View>,
}

fn path(root: &Path) -> PathBuf {
    root.join(FILE)
}

pub fn to_json(note: &Note) -> String {
    let view = note.view.map(|v| json!({ "x": v.center.x, "y": v.center.y, "height": v.height, "twist": v.twist }));
    json!({ "id": note.id, "view": view }).to_string()
}

pub fn parse(text: &str) -> Option<Note> {
    let v: Value = serde_json::from_str(text).ok()?;
    let id = v.get("id")?.as_str()?.to_owned();
    let view = v.get("view").filter(|w| w.is_object()).and_then(|w| {
        let (x, y, height) = (w.get("x")?.as_f64()?, w.get("y")?.as_f64()?, w.get("height")?.as_f64()?);
        let twist = w.get("twist").and_then(Value::as_f64).unwrap_or(0.0);
        (x.is_finite() && y.is_finite() && height.is_finite() && height > 0.0).then(|| View { center: Vec2::new(x, y), height, twist })
    });
    Some(Note { id, view })
}

pub fn load(root: &Path) -> Option<Note> {
    parse(&std::fs::read_to_string(path(root)).ok()?)
}

pub fn save(root: &Path, note: &Note) {
    if let Err(e) = std::fs::write(path(root), to_json(note)) {
        log::warn!("could not write the resume note: {e}");
    }
}

pub fn clear(root: &Path) {
    let _ = std::fs::remove_file(path(root));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_note_survives_a_round_trip_with_and_without_a_view() {
        let with = Note { id: "00ab".into(), view: Some(View { center: Vec2::new(12.5, -3.0), height: 40.0, twist: 0.0 }) };
        assert_eq!(parse(&to_json(&with)), Some(with));
        let without = Note { id: "00ab".into(), view: None };
        assert_eq!(parse(&to_json(&without)), Some(without));
    }

    #[test]
    fn junk_and_bad_views_are_ignored() {
        assert_eq!(parse("not json"), None);
        assert_eq!(parse("{}"), None);
        let bad = parse(r#"{"id":"a1","view":{"x":1,"y":2,"height":0}}"#);
        assert_eq!(bad, Some(Note { id: "a1".into(), view: None }));
    }

    #[test]
    fn save_load_clear() {
        let dir = std::env::temp_dir().join(format!("namsan-resume-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("dir");
        assert_eq!(load(&dir), None);
        let n = Note { id: "ff".into(), view: None };
        save(&dir, &n);
        assert_eq!(load(&dir), Some(n));
        clear(&dir);
        assert_eq!(load(&dir), None);
    }
}
