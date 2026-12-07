//! Finding and starting the DWG worker process (`bin/dwg_worker.rs`). The executable ships as
//! `libdwgworker.so` next to the app's own native library, in the folder Android lets an app
//! run programs from. This module finds that folder (the pure part, tested on the desktop) and
//! decides, with a one-time start-up probe, between the isolated reader and the in-process one.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

/// Set by [`setup`] when the worker cannot run and DWG files are read inside the app.
static IN_PROCESS: AtomicBool = AtomicBool::new(false);

/// Largest DWG the app reads itself when there is no worker to shield it (a hostile or huge file
/// then ends the whole app, so the exposure is limited).
pub const IN_PROCESS_MAX_BYTES: u64 = 20 << 20;

/// Whether DWG files are being read inside the app process.
pub fn reads_in_process() -> bool {
    IN_PROCESS.load(Ordering::Relaxed)
}

/// Whether a file of `size` bytes called `name` must be refused: a DWG over the in-process limit
/// while there is no worker. (DXF is parsed by safe Rust code and is not limited here.)
pub fn refuse_in_process(name: &str, size: u64, in_process: bool) -> bool {
    in_process && size > IN_PROCESS_MAX_BYTES && name.rsplit_once('.').is_some_and(|(_, e)| e.eq_ignore_ascii_case("dwg"))
}

/// Process ids of the children of `parent` running the worker, found through `proc_root`
/// (`/proc`): the `stat` file gives the parent id, `cmdline` the program.
pub fn worker_children(proc_root: &Path, parent: u32) -> Vec<u32> {
    let Ok(dir) = std::fs::read_dir(proc_root) else { return Vec::new() };
    dir.filter_map(|e| {
        let e = e.ok()?;
        let pid: u32 = e.file_name().to_str()?.parse().ok()?;
        let stat = std::fs::read_to_string(e.path().join("stat")).ok()?;
        // "pid (comm) S ppid ...": the name may hold spaces and parentheses, so go from the last ')'.
        let ppid: u32 = stat[stat.rfind(')')? + 1..].split_whitespace().nth(1)?.parse().ok()?;
        let cmd = std::fs::read(e.path().join("cmdline")).ok()?;
        (ppid == parent && String::from_utf8_lossy(&cmd).contains(WORKER_FILE)).then_some(pid)
    })
    .collect()
}

/// End every worker process this app started (cancelling or abandoning a slow open). The read
/// that was waiting for one then fails at once.
#[cfg(target_os = "android")]
#[allow(unsafe_code)]
pub fn kill_workers() -> usize {
    let pids = worker_children(Path::new("/proc"), std::process::id());
    for pid in &pids {
        // SAFETY: `kill` only sends a signal to a process id we just found as our own child.
        let _ = unsafe { libc::kill(*pid as libc::pid_t, libc::SIGKILL) };
    }
    pids.len()
}

/// No worker processes exist off Android.
#[cfg(not(target_os = "android"))]
pub fn kill_workers() -> usize {
    0
}

/// The file name the worker is packaged under (Gradle only packages `lib*.so`).
pub const WORKER_FILE: &str = "libdwgworker.so";

/// The folder holding `library` according to the text of `/proc/self/maps`: the directory of
/// the first mapping whose path ends with the library's name.
pub fn lib_dir_from_maps(maps: &str, library: &str) -> Option<PathBuf> {
    maps.lines().find_map(|line| {
        // address perms offset dev inode path (the path may contain spaces, so split at most 5).
        let path = line.splitn(6, char::is_whitespace).nth(5)?.trim();
        let path = Path::new(path);
        (path.file_name()?.to_str()? == library).then(|| path.parent().map(Path::to_path_buf))?
    })
}

/// Where the worker should be: next to the library this code was loaded from.
pub fn worker_path(maps: &str, library: &str) -> Option<PathBuf> {
    lib_dir_from_maps(maps, library).map(|d| d.join(WORKER_FILE))
}

/// How DWG files get read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// In a child process: a hostile file can only end that process.
    Isolated,
    /// In the app process (the worker could not be started on this system).
    InProcess,
}

/// Choose the mode: isolated when the worker file exists and `probe` (a trial start) works.
pub fn decide(worker: Option<&Path>, probe: impl FnOnce(&Path) -> Result<(), String>) -> (Mode, Option<String>) {
    let Some(path) = worker else { return (Mode::InProcess, Some("no worker path (library folder not found)".into())) };
    if !path.is_file() {
        return (Mode::InProcess, Some(format!("worker missing: {}", path.display())));
    }
    match probe(path) {
        Ok(()) => (Mode::Isolated, None),
        Err(e) => (Mode::InProcess, Some(format!("worker would not start: {e}"))),
    }
}

/// Start the worker once with no request: it answers with an error reply and exits 0.
pub fn probe_start(path: &Path) -> Result<(), String> {
    let status = std::process::Command::new(path)
        .arg(cadcraft_io::dwg_worker::WORKER_ARG)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map_err(|e| e.to_string())?;
    status.success().then_some(()).ok_or_else(|| format!("exit {status}"))
}

/// Configure the DWG reader: the worker when it runs, else in this process (logged), because an
/// app that cannot open any DWG is worse than one that opens them unprotected.
pub fn setup(maps: &str, library: &str) -> Mode {
    let path = worker_path(maps, library);
    let (mode, why) = decide(path.as_deref(), probe_start);
    match (mode, path) {
        (Mode::Isolated, Some(p)) => {
            cadcraft_io::dwg_worker::use_worker(p.clone(), vec![cadcraft_io::dwg_worker::WORKER_ARG.into()]);
            log::info!("DWG files are read in a child process: {}", p.display());
        }
        _ => {
            IN_PROCESS.store(true, Ordering::Relaxed);
            cadcraft_io::dwg_worker::allow_in_process();
            log::warn!("DWG files are read inside the app: {}", why.unwrap_or_default());
        }
    }
    mode
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAPS: &str = "\
7f00000000-7f00001000 r--p 00000000 fd:01 123 /system/lib64/libc.so
7f10000000-7f10400000 r-xp 00000000 fd:01 456 /data/app/~~xyz==/namsancad.suseona.com-abc==/lib/arm64/libnamsan_cad.so
7f10400000-7f10500000 r--p 00400000 fd:01 456 /data/app/~~xyz==/namsancad.suseona.com-abc==/lib/arm64/libnamsan_cad.so
7f20000000-7f20001000 rw-p 00000000 00:00 0 
";

    #[test]
    fn the_worker_is_next_to_the_library_we_are_loaded_from() {
        assert_eq!(lib_dir_from_maps(MAPS, "libnamsan_cad.so"), Some(PathBuf::from("/data/app/~~xyz==/namsancad.suseona.com-abc==/lib/arm64")));
        assert_eq!(worker_path(MAPS, "libnamsan_cad.so"), Some(PathBuf::from("/data/app/~~xyz==/namsancad.suseona.com-abc==/lib/arm64/libdwgworker.so")));
        assert_eq!(lib_dir_from_maps(MAPS, "libother.so"), None);
        assert_eq!(lib_dir_from_maps("", "libnamsan_cad.so"), None);
    }

    #[test]
    fn the_in_process_limit_only_refuses_big_dwg_files() {
        let big = IN_PROCESS_MAX_BYTES + 1;
        assert!(refuse_in_process("a.dwg", big, true));
        assert!(refuse_in_process("A.DWG", big, true));
        assert!(!refuse_in_process("a.dwg", IN_PROCESS_MAX_BYTES, true));
        assert!(!refuse_in_process("a.dwg", big, false));
        assert!(!refuse_in_process("a.dxf", big, true));
    }

    #[test]
    fn workers_are_found_by_parent_and_program() {
        let root = std::env::temp_dir().join(format!("namsan-proc-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mk = |pid: &str, stat: &str, cmd: &str| {
            let d = root.join(pid);
            std::fs::create_dir_all(&d).expect("dir");
            std::fs::write(d.join("stat"), stat).expect("stat");
            std::fs::write(d.join("cmdline"), cmd).expect("cmd");
        };
        mk("101", "101 (libdwgworker.so) S 100 1 1 0", "/data/app/x/lib/arm64/libdwgworker.so\0--dwg-worker\0");
        mk("102", "102 (my (odd) name) S 100 1 1 0", "/data/app/x/lib/arm64/libdwgworker.so\0");
        mk("103", "103 (libdwgworker.so) S 999 1 1 0", "/data/app/x/lib/arm64/libdwgworker.so\0");
        mk("104", "104 (sh) S 100 1 1 0", "/system/bin/sh\0");
        std::fs::create_dir_all(root.join("self")).expect("non-numeric");
        let mut found = worker_children(&root, 100);
        found.sort_unstable();
        assert_eq!(found, vec![101, 102]);
        assert!(worker_children(&root.join("missing"), 100).is_empty());
    }

    #[test]
    fn a_missing_or_failing_worker_falls_back_to_in_process_with_a_reason() {
        assert_eq!(decide(None, |_| Ok(())).0, Mode::InProcess);
        assert_eq!(decide(Some(Path::new("/nonexistent/libdwgworker.so")), |_| Ok(())).0, Mode::InProcess);
        let here = std::env::current_exe().expect("exe");
        assert_eq!(decide(Some(&here), |_| Ok(())), (Mode::Isolated, None));
        let (mode, why) = decide(Some(&here), |_| Err("permission denied".into()));
        assert_eq!(mode, Mode::InProcess);
        assert!(why.is_some_and(|w| w.contains("permission denied")));
    }
}
