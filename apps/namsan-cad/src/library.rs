//! The drawing library: files arriving from the picker or other apps, the recent list, and the
//! background reads that open them. Platform independent (a root folder is all it needs), so the
//! whole flow is tested on the desktop; `ui::open` drives it each frame.

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Instant;

use cadcraft_engine::cmd::file::{ReadFile, read_file};

use crate::recent::{self, Entry, Recents};
use crate::store::Store;

/// Drawings with more entities than this get no thumbnail (rendering one competes with the
/// gestures for the CPU, and a big drawing's picture is a blob anyway).
pub const THUMB_MAX_ENTITIES: usize = 150_000;
/// Thumbnail size in pixels.
pub const THUMB_W: u32 = 256;
pub const THUMB_H: u32 = 192;

/// A read that takes longer than this is stopped (the DWG worker killed) and reported.
pub const OPEN_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);

/// A file being read on a worker thread.
struct Job {
    entry: Entry,
    /// Added by this open (not an old recent entry): removed again if the open fails.
    fresh: bool,
    started: Instant,
    rx: Receiver<Result<ReadFile, String>>,
}

/// A finished background read.
pub struct Finished {
    pub entry: Entry,
    pub fresh: bool,
    pub result: Result<ReadFile, String>,
}

struct ThumbJob {
    id: String,
    rx: Receiver<bool>,
}

pub struct Library {
    pub store: Store,
    pub recents: Recents,
    jobs: Vec<Job>,
    thumbs: Vec<ThumbJob>,
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

impl Library {
    pub fn new(root: PathBuf) -> Self {
        let store = Store::new(root);
        let recents = store.load();
        Self { store, recents, jobs: Vec::new(), thumbs: Vec::new() }
    }

    /// Whether a drawing is being read.
    pub fn busy(&self) -> bool {
        !self.jobs.is_empty()
    }

    /// The name of the oldest drawing being read and for how many seconds.
    pub fn progress(&self) -> Option<(&str, f32)> {
        self.jobs.first().map(|j| (j.entry.name.as_str(), j.started.elapsed().as_secs_f32()))
    }

    /// Start reading the kept copy of `entry` on a worker thread; `ctx` is woken when done.
    pub fn start(&mut self, entry: Entry, fresh: bool, ctx: &egui::Context) {
        if self.jobs.iter().any(|j| j.entry.id == entry.id) {
            return;
        }
        if crate::isolation::refuse_in_process(&entry.name, entry.size, crate::isolation::reads_in_process()) {
            let (tx, rx) = channel();
            let _ = tx.send(Err(format!("open: {}", crate::open_error::TOO_LARGE_HERE)));
            self.jobs.push(Job { entry, fresh, started: Instant::now(), rx });
            return;
        }
        let (tx, rx) = channel();
        let path = self.store.file_path(&entry);
        let wake = ctx.clone();
        let spawned = std::thread::Builder::new().name("namsan-open".into()).spawn(move || {
            let _ = tx.send(read_file(&path));
            wake.request_repaint();
        });
        if spawned.is_err() {
            let (tx, rx2) = channel();
            let _ = tx.send(Err("open: could not start a reader thread".to_owned()));
            self.jobs.push(Job { entry, fresh, started: Instant::now(), rx: rx2 });
            return;
        }
        self.jobs.push(Job { entry, fresh, started: Instant::now(), rx });
    }

    /// Open an entry of the recent list again.
    pub fn open_recent(&mut self, id: &str, ctx: &egui::Context) {
        if let Some(entry) = self.recents.get(id).cloned() {
            self.start(entry, false, ctx);
        }
    }

    /// Move the files waiting in the inbox into the store and start reading each. Returns the
    /// names of files that could not be taken over (the copy is unusable), with the reason.
    pub fn take_inbox(&mut self, ctx: &egui::Context) -> Vec<(String, String)> {
        let mut failed = Vec::new();
        for inc in self.store.take_inbox() {
            match self.store.adopt(&inc, now_ms()) {
                Ok(entry) => self.start(entry, true, ctx),
                Err(e) => failed.push((inc.name.clone(), format!("open: {e}"))),
            }
        }
        failed
    }

    /// The reads that have finished since the last call.
    pub fn poll(&mut self) -> Vec<Finished> {
        let mut done = Vec::new();
        self.jobs.retain(|j| match j.rx.try_recv() {
            Ok(result) => {
                done.push(Finished { entry: j.entry.clone(), fresh: j.fresh, result });
                false
            }
            Err(TryRecvError::Empty) => true,
            Err(TryRecvError::Disconnected) => {
                done.push(Finished { entry: j.entry.clone(), fresh: j.fresh, result: Err("open: the file could not be read".into()) });
                false
            }
        });
        done
    }

    /// Stop every read in progress without a message: the user cancelled. The DWG worker is ended
    /// (a read inside the app cannot be stopped, its result is just dropped); copies made for
    /// these opens are deleted again.
    pub fn cancel(&mut self) {
        crate::isolation::kill_workers();
        for job in std::mem::take(&mut self.jobs) {
            self.failed(&job.entry, job.fresh);
        }
    }

    /// Reads running longer than `limit` are stopped like a cancel and returned as failures.
    pub fn expire(&mut self, limit: std::time::Duration) -> Vec<Finished> {
        if !self.jobs.iter().any(|j| j.started.elapsed() > limit) {
            return Vec::new();
        }
        crate::isolation::kill_workers();
        let (late, rest): (Vec<Job>, Vec<Job>) = std::mem::take(&mut self.jobs).into_iter().partition(|j| j.started.elapsed() > limit);
        self.jobs = rest;
        late.into_iter().map(|j| Finished { entry: j.entry, fresh: j.fresh, result: Err(format!("open: timed out after {} s", limit.as_secs())) }).collect()
    }

    /// A drawing opened: it goes first in the list, old copies beyond the limits are deleted.
    pub fn opened(&mut self, mut entry: Entry) {
        entry.opened_ms = now_ms();
        if let Some(old) = self.recents.get(&entry.id) {
            entry.has_thumb = old.has_thumb && self.store.thumb_path(old).is_file();
        }
        let id = entry.id.clone();
        self.recents.add(entry);
        for gone in self.recents.prune(recent::MAX_ENTRIES, recent::MAX_BYTES, Some(&id)) {
            self.store.delete(&gone);
        }
        self.save();
    }

    /// A drawing failed to open: a copy made for this open is deleted again.
    pub fn failed(&mut self, entry: &Entry, fresh: bool) {
        if fresh {
            self.store.delete(entry);
            if self.recents.remove(&entry.id).is_some() {
                self.save();
            }
        }
    }

    /// Remove an entry and its copy.
    pub fn delete(&mut self, id: &str) {
        if let Some(e) = self.recents.remove(id) {
            self.store.delete(&e);
            self.save();
        }
    }

    fn save(&self) {
        if let Err(e) = self.store.save(&self.recents) {
            log::warn!("could not store the recent list: {e}");
        }
    }

    /// Render a thumbnail of `drawing` on a worker thread and store it for `entry`.
    pub fn make_thumb(&mut self, entry: &Entry, drawing: std::sync::Arc<cadcraft_engine::doc::Drawing>, ctx: &egui::Context) {
        let (tx, rx) = channel();
        let (store_path, id, wake) = (self.store.thumb_path(entry), entry.id.clone(), ctx.clone());
        let spawned = std::thread::Builder::new().name("namsan-thumb".into()).spawn(move || {
            let png = std::panic::catch_unwind(|| cadcraft_io::png(&drawing, &cadcraft_engine::doc::Space::Model, THUMB_W, THUMB_H));
            let ok = match png {
                Ok(Ok(bytes)) => std::fs::write(&store_path, bytes).is_ok(),
                _ => false,
            };
            let _ = tx.send(ok);
            wake.request_repaint();
        });
        if spawned.is_ok() {
            self.thumbs.push(ThumbJob { id, rx });
        }
    }

    /// Record the thumbnails that finished; true when the list changed.
    pub fn poll_thumbs(&mut self) -> bool {
        let mut changed = false;
        let recents = &mut self.recents;
        self.thumbs.retain(|t| match t.rx.try_recv() {
            Ok(ok) => {
                if let Some(e) = recents.entries.iter_mut().find(|e| e.id == t.id) {
                    e.has_thumb = ok;
                    changed = true;
                }
                false
            }
            Err(TryRecvError::Empty) => true,
            Err(TryRecvError::Disconnected) => false,
        });
        if changed {
            self.save();
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadcraft_engine::Session;
    use std::time::Duration;

    fn temp_root(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("namsan-lib-test-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).expect("temp dir");
        p
    }

    fn put_in_inbox(lib: &Library, folder: &str, name: &str, data: &[u8]) {
        let dir = lib.store.inbox_dir().join(folder);
        std::fs::create_dir_all(&dir).expect("inbox");
        std::fs::write(dir.join(name), data).expect("write");
    }

    fn wait(lib: &mut Library) -> Vec<Finished> {
        for _ in 0..400 {
            let done = lib.poll();
            if !done.is_empty() {
                return done;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        Vec::new()
    }

    #[test]
    fn a_dxf_in_the_inbox_opens_and_is_remembered_across_restarts() {
        crate::io_hooks::install();
        let root = temp_root("ok");
        let mut lib = Library::new(root.clone());
        let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/apartment.dxf")).expect("sample");
        put_in_inbox(&lib, "0001", "apartment.dxf", &bytes);
        assert!(lib.take_inbox(&egui::Context::default()).is_empty());
        let mut done = wait(&mut lib);
        let f = done.remove(0);
        let mut session = Session::new();
        let file = f.result.expect("opens");
        let before = session.docs.len();
        session.finish_open(file).expect("added");
        assert_eq!(session.docs.len(), before + 1);
        lib.opened(f.entry.clone());
        // A new process reads the same list and still finds the copy.
        let again = Library::new(root);
        assert_eq!(again.recents.entries.len(), 1);
        assert_eq!(again.recents.entries[0].name, "apartment.dxf");
        assert!(again.store.file_path(&again.recents.entries[0]).is_file());
    }

    #[test]
    fn a_broken_file_fails_and_leaves_no_copy_or_entry() {
        crate::io_hooks::install();
        let mut lib = Library::new(temp_root("bad"));
        put_in_inbox(&lib, "0001", "broken.dwg", b"this is not a drawing at all, just some text");
        lib.take_inbox(&egui::Context::default());
        let f = wait(&mut lib).remove(0);
        assert!(f.result.is_err());
        lib.failed(&f.entry, f.fresh);
        assert!(!lib.store.file_path(&f.entry).exists());
        assert!(lib.recents.entries.is_empty());
    }

    #[test]
    fn a_cancelled_open_leaves_no_copy_and_no_result() {
        crate::io_hooks::install();
        let mut lib = Library::new(temp_root("cancel"));
        let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/apartment.dxf")).expect("sample");
        put_in_inbox(&lib, "0001", "apartment.dxf", &bytes);
        lib.take_inbox(&egui::Context::default());
        assert!(lib.busy());
        lib.cancel();
        assert!(!lib.busy());
        assert!(lib.recents.entries.is_empty());
        std::thread::sleep(Duration::from_millis(200));
        assert!(lib.poll().is_empty());
    }

    #[test]
    fn a_read_over_the_time_limit_is_reported_as_timed_out() {
        crate::io_hooks::install();
        let mut lib = Library::new(temp_root("late"));
        let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/apartment.dxf")).expect("sample");
        put_in_inbox(&lib, "0001", "apartment.dxf", &bytes);
        lib.take_inbox(&egui::Context::default());
        assert!(lib.expire(Duration::from_secs(60)).is_empty());
        let late = lib.expire(Duration::ZERO);
        assert_eq!(late.len(), 1);
        assert!(late[0].result.as_ref().is_err_and(|e| e.contains("timed out")));
        assert!(!lib.busy());
    }

    #[test]
    fn deleting_removes_the_copy_and_the_entry() {
        let mut lib = Library::new(temp_root("del"));
        put_in_inbox(&lib, "0001", "a.dxf", b"0\nEOF\n");
        let inc = lib.store.take_inbox().remove(0);
        let e = lib.store.adopt(&inc, 1).expect("adopt");
        lib.opened(e.clone());
        assert_eq!(lib.recents.entries.len(), 1);
        lib.delete(&e.id);
        assert!(lib.recents.entries.is_empty());
        assert!(!lib.store.file_path(&e).exists());
    }
}
