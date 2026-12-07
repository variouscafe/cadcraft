//! Rust -> Java calls, through the `jni` crate and the activity android-activity hands us.

use std::path::PathBuf;
use std::sync::OnceLock;

use jni::objects::{JObject, JValue};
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
    if let Err(e) = call_activity(Call::Pick) {
        log::warn!("could not open the file picker: {e}");
    }
}

/// Leave the app (`MainActivity.exitApp()` finishes the activity).
pub fn exit_app() {
    if let Err(e) = call_activity(Call::Exit) {
        log::warn!("could not finish the activity: {e}");
    }
}

/// Start the app again in a new process (`MainActivity.restartApp()`): used when the graphics
/// path failed and the next start will take a different one. The current process ends.
pub fn restart_app() {
    if let Err(e) = call_activity(Call::Restart) {
        log::warn!("could not restart the app: {e}");
    }
}

/// Put `text` on the system clipboard (`MainActivity.copyText`).
pub fn copy_text(text: &str) {
    if let Err(e) = call_activity(Call::Copy(text)) {
        log::warn!("could not copy to the clipboard: {e}");
    }
}

/// Tell the activity how the app is themed (0 system, 1 light, 2 dark), so the status-bar and
/// navigation-bar icons keep their contrast (`MainActivity.setThemeMode`).
pub fn set_theme_mode(mode: i32) {
    if let Err(e) = call_activity(Call::Theme(mode)) {
        log::warn!("could not set the theme mode: {e}");
    }
}

/// Lock or unlock the screen orientation (`MainActivity.setRotationLock`).
pub fn set_rotation_lock(lock: bool) {
    if let Err(e) = call_activity(Call::Rotation(lock)) {
        log::warn!("could not set the rotation lock: {e}");
    }
}

/// Open the system share sheet for the file at `path` (`MainActivity.shareFile`): `mime` is its
/// type and `title` the chooser's title. The file must be under `filesDir/share`.
pub fn share_file(path: &std::path::Path, mime: &str, title: &str) {
    if let Err(e) = call_activity(Call::Share(path.to_string_lossy().as_ref(), mime, title)) {
        log::warn!("could not open the share sheet: {e}");
    }
}

enum Call<'a> {
    Pick,
    Exit,
    Restart,
    Copy(&'a str),
    Theme(i32),
    Rotation(bool),
    Share(&'a str, &'a str, &'a str),
}

#[allow(unsafe_code)]
fn call_activity(call: Call<'_>) -> Result<(), String> {
    let app = APP.get().ok_or("no app handle")?;
    // SAFETY: the pointer is the process's JavaVM, valid for the process lifetime.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) };
    vm.attach_current_thread(|env| -> Result<(), jni::errors::Error> {
        // SAFETY: the activity pointer is a global reference owned by android-activity; JObject
        // does not release it when dropped.
        let activity = unsafe { JObject::from_raw(env, app.activity_as_ptr().cast()) };
        match call {
            Call::Pick => env.call_method(&activity, jni_str!("pickFile"), jni_sig!(() -> void), &[])?,
            Call::Exit => env.call_method(&activity, jni_str!("exitApp"), jni_sig!(() -> void), &[])?,
            Call::Restart => env.call_method(&activity, jni_str!("restartApp"), jni_sig!(() -> void), &[])?,
            Call::Copy(t) => {
                let s = env.new_string(t)?;
                env.call_method(&activity, jni_str!("copyText"), jni_sig!((text: JString) -> void), &[JValue::Object(&s)])?
            }
            Call::Theme(mode) => env.call_method(&activity, jni_str!("setThemeMode"), jni_sig!("(I)V"), &[JValue::Int(mode)])?,
            Call::Rotation(lock) => env.call_method(&activity, jni_str!("setRotationLock"), jni_sig!("(Z)V"), &[JValue::Bool(lock)])?,
            Call::Share(path, mime, title) => {
                let (p, m, t) = (env.new_string(path)?, env.new_string(mime)?, env.new_string(title)?);
                let sig = jni_sig!("(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V");
                env.call_method(&activity, jni_str!("shareFile"), sig, &[JValue::Object(&p), JValue::Object(&m), JValue::Object(&t)])?
            }
        };
        Ok(())
    })
    .map_err(|e| e.to_string())
}
