//! The app-private file store: the inbox the Java side drops incoming files into, and the
//! `recent/<id>/<name>` copies the recent-files list points at. Plain `std::fs` on a root
//! folder (on Android `filesDir`), so it is tested on the desktop.

use std::fs;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::recent::{self, Entry, Recents};

/// How many bytes from each end of a file go into its id.
const SAMPLE: u64 = 64 << 10;
/// A half-written inbox folder older than this is left over from a crash and removed.
const STALE_TMP: Duration = Duration::from_secs(3600);

/// A file the Java side finished copying: `dir/name`.
#[derive(Clone, Debug)]
pub struct Incoming {
    pub dir: PathBuf,
    pub name: String,
}

impl Incoming {
    pub fn path(&self) -> PathBuf {
        self.dir.join(&self.name)
    }
}

pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn inbox_dir(&self) -> PathBuf {
        self.root.join("inbox")
    }

    fn recent_dir(&self) -> PathBuf {
        self.root.join("recent")
    }

    fn list_file(&self) -> PathBuf {
        self.recent_dir().join("recents.json")
    }

    /// The path of the kept copy of `e`.
    pub fn file_path(&self, e: &Entry) -> PathBuf {
        self.recent_dir().join(&e.id).join(&e.name)
    }

    pub fn thumb_path(&self, e: &Entry) -> PathBuf {
        self.recent_dir().join(&e.id).join("thumb.png")
    }

    /// The stored list, without entries whose copy has gone missing.
    pub fn load(&self) -> Recents {
        let text = fs::read_to_string(self.list_file()).unwrap_or_default();
        let mut r = Recents::parse(&text);
        r.entries.retain(|e| self.file_path(e).is_file());
        r
    }

    /// Store the list (written beside, then renamed, so a crash never leaves half a file).
    pub fn save(&self, r: &Recents) -> io::Result<()> {
        fs::create_dir_all(self.recent_dir())?;
        let tmp = self.recent_dir().join("recents.json.tmp");
        fs::write(&tmp, r.to_json())?;
        fs::rename(tmp, self.list_file())
    }

    /// The files waiting in the inbox, oldest first. Folders still being written (`.tmp-*`)
    /// are skipped, and stale ones removed; an empty or odd folder is removed too.
    pub fn take_inbox(&self) -> Vec<Incoming> {
        let Ok(rd) = fs::read_dir(self.inbox_dir()) else { return Vec::new() };
        let mut found: Vec<(String, Incoming)> = Vec::new();
        for item in rd.flatten() {
            let dir = item.path();
            let folder = item.file_name().to_string_lossy().into_owned();
            if !dir.is_dir() {
                continue;
            }
            if folder.starts_with('.') {
                let old = item.metadata().and_then(|m| m.modified()).ok().and_then(|t| SystemTime::now().duration_since(t).ok());
                if old.is_some_and(|age| age > STALE_TMP) {
                    let _ = fs::remove_dir_all(&dir);
                }
                continue;
            }
            let files: Vec<_> = fs::read_dir(&dir).map(|r| r.flatten().filter(|f| f.path().is_file()).collect()).unwrap_or_default();
            match files.as_slice() {
                [f] => found.push((folder, Incoming { dir: dir.clone(), name: f.file_name().to_string_lossy().into_owned() })),
                _ => {
                    let _ = fs::remove_dir_all(&dir);
                }
            }
        }
        found.sort_by(|a, b| a.0.cmp(&b.0));
        found.into_iter().map(|(_, i)| i).collect()
    }

    /// Move an inbox file into the recent store (replacing a copy of the same drawing) and
    /// return its entry. The entry is not in the list yet: the caller adds it once the drawing
    /// opened, and calls [`Store::delete`] if it did not.
    pub fn adopt(&self, inc: &Incoming, now_ms: u64) -> io::Result<Entry> {
        // Only a plain file name, whatever the sender wrote.
        let name = Path::new(&inc.name).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if name.is_empty() || name != inc.name {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "bad file name"));
        }
        let src = inc.path();
        let size = fs::metadata(&src)?.len();
        let (head, tail) = samples(&src, size)?;
        let id = recent::file_id(&name, size, &head, &tail);
        let entry = Entry { id, name, size, opened_ms: now_ms, has_thumb: false };
        let target = self.recent_dir().join(&entry.id);
        fs::create_dir_all(self.recent_dir())?;
        if target.exists() {
            fs::remove_dir_all(&target)?;
        }
        fs::rename(&inc.dir, &target)?;
        Ok(entry)
    }

    /// Delete the copy (and thumbnail) of `e`.
    pub fn delete(&self, e: &Entry) {
        let _ = fs::remove_dir_all(self.recent_dir().join(&e.id));
    }

    /// Store a thumbnail PNG for `e`; false when it could not be written.
    pub fn write_thumb(&self, e: &Entry, png: &[u8]) -> bool {
        fs::write(self.thumb_path(e), png).is_ok()
    }
}

/// The first and last `SAMPLE` bytes of the file at `path` (`size` long).
fn samples(path: &Path, size: u64) -> io::Result<(Vec<u8>, Vec<u8>)> {
    let mut f = fs::File::open(path)?;
    let mut head = Vec::new();
    (&mut f).take(SAMPLE).read_to_end(&mut head)?;
    let mut tail = Vec::new();
    f.seek(SeekFrom::Start(size.saturating_sub(SAMPLE)))?;
    f.take(SAMPLE).read_to_end(&mut tail)?;
    Ok((head, tail))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn temp_root() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        let p = std::env::temp_dir().join(format!("namsan-store-test-{}-{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).expect("temp dir");
        p
    }

    fn drop_in_inbox(store: &Store, folder: &str, name: &str, data: &[u8]) {
        let dir = store.inbox_dir().join(folder);
        fs::create_dir_all(&dir).expect("inbox");
        fs::write(dir.join(name), data).expect("write");
    }

    #[test]
    fn inbox_lists_finished_files_in_order_and_skips_tmp() {
        let store = Store::new(temp_root());
        drop_in_inbox(&store, "0002", "b.dxf", b"2");
        drop_in_inbox(&store, "0001", "a.dwg", b"1");
        drop_in_inbox(&store, ".tmp-0003", "c.dwg", b"3");
        let names: Vec<_> = store.take_inbox().into_iter().map(|i| i.name).collect();
        assert_eq!(names, ["a.dwg", "b.dxf"]);
    }

    #[test]
    fn adopt_moves_the_file_and_the_list_survives_a_reload() {
        let store = Store::new(temp_root());
        drop_in_inbox(&store, "0001", "plan.dwg", b"some drawing bytes");
        let inc = store.take_inbox().remove(0);
        let e = store.adopt(&inc, 42).expect("adopt");
        assert!(store.file_path(&e).is_file());
        assert!(!inc.path().exists());
        let mut list = store.load();
        assert!(list.entries.is_empty(), "not in the list until added");
        list.add(e.clone());
        store.save(&list).expect("save");
        assert_eq!(Store::new(store.root.clone()).load().entries, vec![e]);
    }

    #[test]
    fn the_same_file_twice_is_one_entry() {
        let store = Store::new(temp_root());
        drop_in_inbox(&store, "0001", "plan.dwg", b"same bytes");
        let a = store.adopt(&store.take_inbox().remove(0), 1).expect("adopt");
        drop_in_inbox(&store, "0002", "plan.dwg", b"same bytes");
        let b = store.adopt(&store.take_inbox().remove(0), 2).expect("adopt");
        assert_eq!(a.id, b.id);
        assert!(store.file_path(&b).is_file());
    }

    #[test]
    fn entries_with_a_missing_copy_are_dropped_on_load() {
        let store = Store::new(temp_root());
        drop_in_inbox(&store, "0001", "plan.dxf", b"x");
        let e = store.adopt(&store.take_inbox().remove(0), 1).expect("adopt");
        let mut list = Recents::default();
        list.add(e.clone());
        store.save(&list).expect("save");
        store.delete(&e);
        assert!(store.load().entries.is_empty());
    }

    #[test]
    fn path_like_names_are_refused() {
        let store = Store::new(temp_root());
        let inc = Incoming { dir: store.inbox_dir().join("0001"), name: "../evil.dwg".into() };
        assert!(store.adopt(&inc, 1).is_err());
    }
}
