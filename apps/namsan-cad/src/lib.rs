//! Namsan CAD: the mobile DWG/DXF viewer for Android.
//!
//! A LOCAL addition to the fork: the same [`cadcraft_ui_egui::CadApp`] the desktop and web apps
//! run, started through eframe's NativeActivity backend, with a phone-first shell on top. Build
//! the APK with `apps/namsan-cad/tools/android-build.sh`. Everything except the Android entry
//! point, the engine hooks and the eframe shell is platform independent, so `cargo test` and
//! `cargo clippy` run on the desktop too.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

pub mod back;
pub mod docinfo;
pub mod export;
pub mod format;
pub mod gesture;
pub mod insets;
pub mod library;
pub mod measure;
pub mod motion;
pub mod open_error;
pub mod recent;
pub mod select;
pub mod settings;
pub mod store;
pub mod strings;
pub mod strings_fmt;
pub mod touch;
pub mod ui;

pub mod io_hooks;
#[cfg(target_os = "android")]
mod platform;
#[cfg(target_os = "android")]
mod shell;

/// The entry point android-activity's NativeActivity glue calls on the app's main thread.
#[cfg(target_os = "android")]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("namsan"));
    io_hooks::install();
    // The DWG reader normally runs in a child process (isolation from hostile files), but an
    // Android app cannot exec its own library; see DECISIONS.md (M3) for the trade-off.
    cadcraft_io::dwg_worker::allow_in_process();
    platform::set_app(app.clone());
    let options = eframe::NativeOptions { android_app: Some(app), renderer: eframe::Renderer::Wgpu, ..Default::default() };
    if let Err(e) = eframe::run_native("Namsan CAD", options, Box::new(|cc| Ok(Box::new(shell::Shell::new(cc))))) {
        log::error!("Namsan CAD failed to start: {e}");
    }
}
