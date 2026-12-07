//! Android start-up: which graphics path to run (see `gpu.rs`), and the eframe options for it.

use std::path::Path;

use eframe::egui_wgpu::WgpuSetup;
use eframe::wgpu::Backends;
use winit::platform::android::activity::AndroidApp;

use crate::gpu::{self, Plan, Record};

/// A file in the app folder that makes the named paths fail on purpose (for testing the
/// fallback on a device with a working GPU). Absent in normal use. Contents: plan codes
/// separated by spaces, such as `auto gl`.
const FORCE_FAIL_FILE: &str = "gpu_force_fail";

/// The eframe options for `plan`.
pub fn native_options(app: AndroidApp, plan: Plan, root: &Path) -> eframe::NativeOptions {
    let mut options = eframe::NativeOptions { android_app: Some(app), ..Default::default() };
    let fail = std::fs::read_to_string(root.join(FORCE_FAIL_FILE)).unwrap_or_default();
    let forced = fail.split_whitespace().any(|c| matches!((c, plan), ("auto", Plan::Auto) | ("gl", Plan::Gl)));
    if forced {
        log::warn!("graphics path {plan:?} is made to fail by {FORCE_FAIL_FILE}");
    }
    match plan {
        Plan::Auto | Plan::Gl => {
            options.renderer = eframe::Renderer::Wgpu;
            if let WgpuSetup::CreateNew(create) = &mut options.wgpu_options.wgpu_setup {
                if plan == Plan::Gl {
                    create.instance_descriptor.backends = Backends::GL;
                }
                if forced {
                    // No backend at all: the adapter request fails, as on a broken driver.
                    create.instance_descriptor.backends = Backends::empty();
                }
            }
        }
        Plan::NoWgpu => options.renderer = eframe::Renderer::Glow,
    }
    options
}

/// The path to run now, recorded as "trying" until the shell has shown frames.
pub fn start_plan(root: &Path, force_gl: bool) -> Plan {
    let plan = gpu::choose(force_gl, gpu::load(root));
    gpu::save(root, Record { plan, worked: false });
    plan
}
