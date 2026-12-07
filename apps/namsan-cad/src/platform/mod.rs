//! Android-only glue: the native methods `MainActivity` calls.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::insets;

static KOREAN: AtomicBool = AtomicBool::new(false);
static NIGHT: AtomicBool = AtomicBool::new(true);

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

/// `MainActivity.nativeNight(boolean night)`.
// SAFETY: a JNI entry point; the symbol name is fixed by the JVM and it only stores a flag.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub extern "system" fn Java_namsancad_suseona_com_MainActivity_nativeNight(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void, night: u8) {
    NIGHT.store(night != 0, Ordering::Relaxed);
}
