//! The DWG reader's child process. The app starts this executable (shipped as
//! `libdwgworker.so` in the native library folder, the one place Android lets an app execute
//! from) for every DWG it opens, sends the file on standard input and reads the converted drawing
//! from standard output. A hostile file that exhausts memory, overflows the stack or aborts the
//! decoder then ends only this process (see DECISIONS.md, M5b).
//!
//! The memory and CPU limits are set before the request is read.

#[cfg(target_os = "android")]
#[allow(unsafe_code)]
fn limit_resources() {
    /// Most private writable memory the worker may use. `RLIMIT_DATA`, not `RLIMIT_AS`: Android's
    /// allocator reserves a large address range up front, which the latter would count.
    const DATA_BYTES: libc::rlim_t = 3 << 30;
    /// Most CPU seconds one worker may use (a decoder stuck in a loop).
    const CPU_SECS: libc::rlim_t = 600;
    for (resource, value) in [(libc::RLIMIT_DATA, DATA_BYTES), (libc::RLIMIT_CPU, CPU_SECS)] {
        let limit = libc::rlimit { rlim_cur: value, rlim_max: value };
        // SAFETY: `setrlimit` only reads the struct we pass; it has no other memory effects.
        let _ = unsafe { libc::setrlimit(resource, &limit) };
    }
}

#[cfg(not(target_os = "android"))]
fn limit_resources() {}

fn main() {
    limit_resources();
    // `serve_if_asked` answers one request when started with the worker argument.
    let code = cadcraft_io::dwg_worker::serve_if_asked().unwrap_or(2);
    std::process::exit(code);
}
