//! Namsan CAD: the mobile DWG/DXF viewer for Android.
//!
//! A LOCAL addition to the fork: the same [`cadcraft_ui_egui::CadApp`] the desktop and web apps
//! run, started through eframe's NativeActivity backend, with a phone-first shell on top. Build
//! the APK with `apps/namsan-cad/tools/android-build.sh`. Everything except the Android entry
//! point, the engine hooks and the eframe shell is platform independent, so `cargo test` and
//! `cargo clippy` run on the desktop too.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

pub mod back;
pub mod crash;
pub mod docinfo;
pub mod export;
pub mod format;
pub mod gpu;
pub mod gesture;
pub mod insets;
pub mod library;
pub mod measure;
pub mod motion;
pub mod open_error;
pub mod recent;
pub mod resume;
pub mod select;
pub mod settings;
pub mod store;
pub mod strings;
pub mod strings_fmt;
pub mod touch;
pub mod ui;

pub mod io_hooks;
pub mod isolation;
#[cfg(target_os = "android")]
mod platform;
#[cfg(target_os = "android")]
mod shell;
#[cfg(target_os = "android")]
mod startup;

/// The entry point android-activity's NativeActivity glue calls on the app's main thread.
#[cfg(target_os = "android")]
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("namsan"));
    platform::set_app(app.clone());
    let root = platform::data_dir();
    // First, so a panic anywhere below is logged and leaves the "problem last time" note.
    crash::install(root.clone());
    io_hooks::install();
    // The DWG reader runs in a child process when the system lets the app start it.
    let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
    isolation::setup(&maps, "libnamsan_cad.so");
    let settings = settings::Settings::load(&root.join("settings.json"));
    let plan = startup::start_plan(&root, settings.gl_compat);
    log::info!("graphics path: {plan:?}");
    let options = startup::native_options(app, plan, &root);
    let shell_root = root.clone();
    if let Err(e) = eframe::run_native("Namsan CAD", options, Box::new(move |cc| Ok(Box::new(shell::Shell::new(cc, plan, shell_root))))) {
        log::error!("Namsan CAD failed to start with the {plan:?} graphics path: {e}");
        // The record says "trying", so the next start takes the next path down: start again now
        // (a second event loop cannot be made in this process). Nothing is left after the last one.
        if plan != gpu::Plan::NoWgpu {
            platform::restart_app();
        }
    }
}
