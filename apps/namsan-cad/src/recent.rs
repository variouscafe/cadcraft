//! The recent-files list: which drawings the app keeps a private copy of, newest first.
//! Pure data and policy (JSON, limits, ids); the files themselves are handled by `store.rs`.

use serde_json::{Value, json};

/// At most this many drawings are kept.
pub const MAX_ENTRIES: usize = 20;
/// The copies together may take this many bytes; the oldest go first.
pub const MAX_BYTES: u64 = 500 << 20;

/// One kept drawing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// Stable id derived from the file's name, size and content samples (also its folder name).
    pub id: String,
    /// The file name shown (with extension).
    pub name: String,
    pub size: u64,
    /// When it was last opened, milliseconds since the Unix epoch.
    pub opened_ms: u64,
    /// A `thumb.png` was stored next to the copy.
    pub has_thumb: bool,
}

/// The list, newest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Recents {
    pub entries: Vec<Entry>,
}

/// FNV-1a over `parts`, hex: cheap and stable across builds (unlike `DefaultHasher`).
fn fnv(parts: &[&[u8]]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for part in parts {
        for b in *part {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
        // Separate the parts so ("ab","c") and ("a","bc") differ.
        h ^= 0xff;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// The id of a file: the same drawing opened twice gets the same id and replaces its entry.
/// `head` and `tail` are the first and last bytes of the file (a sample is enough here).
pub fn file_id(name: &str, size: u64, head: &[u8], tail: &[u8]) -> String {
    format!("{:016x}", fnv(&[name.as_bytes(), &size.to_le_bytes(), head, tail]))
}

impl Recents {
    /// Parse the stored JSON. Anything unreadable gives an empty list (a lost list is a minor
    /// loss; a crash at start is not), and entries missing a field are skipped.
    pub fn parse(text: &str) -> Self {
        let Ok(v) = serde_json::from_str::<Value>(text) else { return Self::default() };
        let items = v.get("recent").and_then(Value::as_array).cloned().unwrap_or_default();
        let entries = items
            .iter()
            .filter_map(|e| {
                let id = e.get("id")?.as_str()?.to_owned();
                // The id names a folder: only plain hex ever came from us.
                if id.is_empty() || !id.chars().all(|c| c.is_ascii_hexdigit()) {
                    return None;
                }
                Some(Entry {
                    id,
                    name: e.get("name")?.as_str()?.to_owned(),
                    size: e.get("size")?.as_u64()?,
                    opened_ms: e.get("opened_ms").and_then(Value::as_u64).unwrap_or(0),
                    has_thumb: e.get("thumb").and_then(Value::as_bool).unwrap_or(false),
                })
            })
            .collect();
        Self { entries }
    }

    pub fn to_json(&self) -> String {
        let items: Vec<Value> = self
            .entries
            .iter()
            .map(|e| json!({ "id": e.id, "name": e.name, "size": e.size, "opened_ms": e.opened_ms, "thumb": e.has_thumb }))
            .collect();
        json!({ "version": 1, "recent": items }).to_string()
    }

    pub fn get(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    /// Put `entry` first, replacing an entry with the same id.
    pub fn add(&mut self, entry: Entry) {
        self.entries.retain(|e| e.id != entry.id);
        self.entries.insert(0, entry);
    }

    pub fn remove(&mut self, id: &str) -> Option<Entry> {
        let at = self.entries.iter().position(|e| e.id == id)?;
        Some(self.entries.remove(at))
    }

    /// Drop the oldest entries until the list fits the limits; `keep` (the drawing just opened)
    /// is never dropped. Returns what was dropped, so the caller can delete the copies.
    pub fn prune(&mut self, max_entries: usize, max_bytes: u64, keep: Option<&str>) -> Vec<Entry> {
        let mut dropped = Vec::new();
        loop {
            let total: u64 = self.entries.iter().map(|e| e.size).sum();
            if self.entries.len() <= max_entries && total <= max_bytes {
                break;
            }
            let Some(at) = self.entries.iter().rposition(|e| Some(e.id.as_str()) != keep) else { break };
            dropped.push(self.entries.remove(at));
        }
        dropped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, size: u64, ms: u64) -> Entry {
        Entry { id: id.into(), name: format!("{id}.dwg"), size, opened_ms: ms, has_thumb: false }
    }

    #[test]
    fn json_round_trips() {
        let mut r = Recents::default();
        r.add(Entry { has_thumb: true, ..entry("ab12", 5, 9) });
        r.add(entry("cd34", 7, 10));
        assert_eq!(Recents::parse(&r.to_json()), r);
    }

    #[test]
    fn garbage_gives_an_empty_list() {
        assert!(Recents::parse("").entries.is_empty());
        assert!(Recents::parse("{\"recent\": 3}").entries.is_empty());
        assert!(Recents::parse("[1,2").entries.is_empty());
    }

    #[test]
    fn bad_entries_are_skipped_and_ids_must_be_hex() {
        let r = Recents::parse(r#"{"recent":[{"id":"../x","name":"a","size":1},{"id":"ab","name":"b"},{"id":"0a","name":"c.dxf","size":2}]}"#);
        assert_eq!(r.entries.len(), 1);
        assert_eq!(r.entries[0].name, "c.dxf");
    }

    #[test]
    fn adding_again_moves_to_front_without_duplicates() {
        let mut r = Recents::default();
        r.add(entry("aa", 1, 1));
        r.add(entry("bb", 1, 2));
        r.add(entry("aa", 1, 3));
        let ids: Vec<_> = r.entries.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ["aa", "bb"]);
    }

    #[test]
    fn prune_by_count_drops_the_oldest() {
        let mut r = Recents::default();
        for i in 0..25 {
            r.add(entry(&format!("{i:02x}"), 1, i));
        }
        let dropped = r.prune(MAX_ENTRIES, MAX_BYTES, None);
        assert_eq!(r.entries.len(), 20);
        assert_eq!(dropped.len(), 5);
        assert_eq!(dropped[0].id, "00");
    }

    #[test]
    fn prune_by_bytes_keeps_the_current_one_even_if_huge() {
        let mut r = Recents::default();
        r.add(entry("aa", 100, 1));
        r.add(entry("bb", 100, 2));
        r.add(entry("cc", 900, 3));
        let dropped = r.prune(20, 500, Some("cc"));
        assert_eq!(r.entries.len(), 1);
        assert_eq!(r.entries[0].id, "cc");
        assert_eq!(dropped.len(), 2);
    }

    #[test]
    fn ids_depend_on_every_part() {
        let a = file_id("a.dwg", 10, b"head", b"tail");
        assert_eq!(a, file_id("a.dwg", 10, b"head", b"tail"));
        assert_ne!(a, file_id("b.dwg", 10, b"head", b"tail"));
        assert_ne!(a, file_id("a.dwg", 11, b"head", b"tail"));
        assert_ne!(a, file_id("a.dwg", 10, b"hea", b"dtail"));
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()) && a.len() == 16);
    }
}
