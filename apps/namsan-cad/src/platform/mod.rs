//! Android-only glue: the native methods `MainActivity` calls, and the few calls the other way.

mod bridge;

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::insets;

pub use bridge::{copy_text, data_dir, exit_app, pick_file, restart_app, set_app, set_rotation_lock, set_theme_mode, share_file};

static KOREAN: AtomicBool = AtomicBool::new(false);
/// The system restored a previous instance of the activity (it ended the process earlier).
static RESTORED: AtomicBool = AtomicBool::new(false);
static NIGHT: AtomicBool = AtomicBool::new(true);
/// Java finished copying a file into the inbox.
static INBOX_DIRTY: AtomicBool = AtomicBool::new(false);
/// Back presses Java reported and the UI has not handled yet.
static BACKS: AtomicU32 = AtomicU32::new(0);
/// The egui context, to wake the UI from the Java thread that finished a copy.
static WAKE: OnceLock<Mutex<egui::Context>> = OnceLock::new();

/// Remember the context `MainActivity` wakes when a file arrives.
pub fn set_wake(ctx: egui::Context) {
    let _ = WAKE.set(Mutex::new(ctx));
}

/// Whether a file arrived since the last call.
pub fn take_inbox_dirty() -> bool {
    INBOX_DIRTY.swap(false, Ordering::AcqRel)
}

/// A Back key event reached the UI itself (systems before API 33, where winit consumes it).
pub fn note_back() {
    BACKS.fetch_add(1, Ordering::AcqRel);
}

/// How many Back presses arrived since the last call.
pub fn take_backs() -> u32 {
    BACKS.swap(0, Ordering::AcqRel)
}

/// Whether this start restores an instance the system ended (Java reports it before the app starts).
pub fn restored() -> bool {
    RESTORED.load(Ordering::Relaxed)
}

/// Whether the system is in dark mode (reported by `MainActivity`; dark until the first report).
pub fn system_is_dark() -> bool {
    NIGHT.load(Ordering::Relaxed)
}

/// Whether the system language is Korean (reported by `MainActivity` at start and on change).
pub fn system_is_korean() -> bool {
    KOREAN.load(Ordering::Relaxed)
}

/// `MainActivity.nativeInsets(int left, int top, int right, int bottom)`: system-bar and cutout
/// insets in physical pixels.
// SAFETY: a JNI entry point; the symbol name is fixed by the JVM and it only stores integers.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_namsancad_suseona_com_MainActivity_nativeInsets(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
) {
    insets::set_px(left, top, right, bottom);
}

/// `MainActivity.nativeLocale(boolean korean)`.
// SAFETY: a JNI entry point; the symbol name is fixed by the JVM and it only stores a flag.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_namsancad_suseona_com_MainActivity_nativeLocale(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void, korean: u8) {
    KOREAN.store(korean != 0, Ordering::Relaxed);
}

/// `MainActivity.nativeRestored(boolean restored)`: whether `onCreate` got a saved instance state.
// SAFETY: a JNI entry point; the symbol name is fixed by the JVM and it only stores a flag.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_namsancad_suseona_com_MainActivity_nativeRestored(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void, restored: u8) {
    RESTORED.store(restored != 0, Ordering::Relaxed);
}

/// `MainActivity.nativeNight(boolean night)`.
// SAFETY: a JNI entry point; the symbol name is fixed by the JVM and it only stores a flag.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_namsancad_suseona_com_MainActivity_nativeNight(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void, night: u8) {
    NIGHT.store(night != 0, Ordering::Relaxed);
}

/// `MainActivity.nativeInboxReady()`: a copied file is waiting in `filesDir/inbox`. Called from
/// a Java worker thread; marks the inbox dirty and wakes the UI.
// SAFETY: a JNI entry point; the symbol name is fixed by the JVM, it takes no arguments and only
// sets a flag and asks egui (thread safe) for a repaint.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_namsancad_suseona_com_MainActivity_nativeInboxReady(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void) {
    INBOX_DIRTY.store(true, Ordering::Release);
    if let Some(ctx) = WAKE.get().and_then(|m| m.lock().ok()) {
        ctx.request_repaint();
    }
}

/// `MainActivity.nativeBack()`: the Back key or gesture (from `onBackPressed` or the predictive
/// back callback), on the UI thread. Counted and the UI woken; the chain is decided in Rust.
// SAFETY: a JNI entry point; the symbol name is fixed by the JVM, it takes no arguments and only
// bumps a counter and asks egui (thread safe) for a repaint.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_namsancad_suseona_com_MainActivity_nativeBack(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void) {
    BACKS.fetch_add(1, Ordering::AcqRel);
    if let Some(ctx) = WAKE.get().and_then(|m| m.lock().ok()) {
        ctx.request_repaint();
    }
}

/// `MainActivity.nativeIme(int bottom)`: the on-screen keyboard's height in physical pixels (0
/// when hidden). Marks nothing dirty itself; the UI is woken to lay the sheets out again.
// SAFETY: a JNI entry point; the symbol name is fixed by the JVM and it only stores an integer
// and asks egui (thread safe) for a repaint.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_namsancad_suseona_com_MainActivity_nativeIme(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void, bottom: i32) {
    insets::set_ime_px(bottom);
    if let Some(ctx) = WAKE.get().and_then(|m| m.lock().ok()) {
        ctx.request_repaint();
    }
}
