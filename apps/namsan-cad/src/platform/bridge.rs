//! Rust -> Java calls, through the `jni` crate and the activity android-activity hands us.

use std::path::PathBuf;
use std::sync::OnceLock;

use jni::objects::JObject;
use jni::{JavaVM, jni_sig, jni_str};
use winit::platform::android::activity::AndroidApp;

static APP: OnceLock<AndroidApp> = OnceLock::new();

/// Keep the app handle (set once in `android_main`).
pub fn set_app(app: AndroidApp) {
    let _ = APP.set(app);
}

/// The app-private folder (`filesDir`), where the inbox and the recent copies live.
pub fn data_dir() -> PathBuf {
    APP.get().and_then(AndroidApp::internal_data_path).unwrap_or_else(std::env::temp_dir)
}

/// Show the system document picker (`MainActivity.pickFile()`); the chosen file arrives in the
/// inbox like one sent by another app.
pub fn pick_file() {
    if let Err(e) = call_activity() {
        log::warn!("could not open the file picker: {e}");
    }
}

#[allow(unsafe_code)]
fn call_activity() -> Result<(), String> {
    let app = APP.get().ok_or("no app handle")?;
    // SAFETY: the pointer is the process's JavaVM, valid for the process lifetime.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        // SAFETY: the activity pointer is a global reference owned by android-activity; JObject
        // does not release it when dropped.
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr().cast()) };
        env.call_method(&activity, jni_str!("pickFile"), jni_sig!(() -> void), &[])?;
        Ok(())
    })
    .map_err(|e| e.to_string())
}
