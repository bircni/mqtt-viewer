//! The mqtt-viewer desktop application.
//!
//! [`state`] holds everything the app knows and all of its behaviour; [`ui`] only draws that state and turns
//! input into [`state::Action`]s. [`app`] glues both to the window and the broker connection.

pub mod app;
pub mod chart;
pub mod format;
pub mod forms;
pub mod highlight;
pub mod icon;
pub mod picker;
pub mod session_log;
pub mod state;
pub mod ui;

#[cfg(test)]
mod tests;

use eframe::wgpu::Backends;

const ICON_SIZE: u32 = 256;

/// Opens the main window and runs until it is closed.
///
/// # Errors
/// Fails when the window or the graphics context cannot be created.
pub fn run() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("MQTT Viewer")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([720.0, 480.0])
            .with_icon(eframe::egui::IconData { rgba: window_icon(), width: ICON_SIZE, height: ICON_SIZE }),
        wgpu_options: wgpu_options(),
        ..Default::default()
    };
    eframe::run_native("mqtt-viewer", options, Box::new(|creation| Ok(Box::new(app::App::new(creation)?))))
}

/// The graphics setup: wgpu's defaults, except for the backends [`backends`] picks.
fn wgpu_options() -> eframe::egui_wgpu::WgpuConfiguration {
    let mut options = eframe::egui_wgpu::WgpuConfiguration::default();
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_setup
        && let Some(backends) = backends(cfg!(windows), Backends::from_env())
    {
        setup.instance_descriptor.backends = backends;
    }
    options
}

/// The backends to offer wgpu, or `None` to keep its default.
///
/// wgpu prefers Vulkan on Windows, and wgpu 30 creates an empty descriptor pool with every Vulkan device, which
/// crashes older Intel drivers (`igvk64.dll`) before the first frame: <https://github.com/gfx-rs/wgpu/issues/9845>.
/// Windows therefore gets Direct3D 12, with OpenGL for machines without it, until eframe uses a wgpu with the fix
/// (31.0.0 has it, 30.0.2 does not). `WGPU_BACKEND` (`vulkan`, `dx12`, `gl`) still decides when it is set.
fn backends(windows: bool, from_env: Option<Backends>) -> Option<Backends> {
    from_env.or_else(|| windows.then_some(Backends::DX12 | Backends::GL))
}

/// The icon for the window, the taskbar and the Dock. macOS shows it in the Dock, where icons keep a margin.
fn window_icon() -> Vec<u8> {
    icon::rgba_inset(ICON_SIZE, if cfg!(target_os = "macos") { icon::MACOS_INSET } else { 0.0 })
}
