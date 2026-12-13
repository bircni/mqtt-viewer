use eframe::wgpu::Backends;

use crate::backends;

#[test]
fn windows_avoids_vulkan_by_default() {
    let chosen = backends(true, None);
    assert_eq!(chosen, Some(Backends::DX12 | Backends::GL), "Windows should start on Direct3D 12 or OpenGL");
}

#[test]
fn wgpu_backend_overrides_the_windows_default() {
    let chosen = backends(true, Some(Backends::VULKAN));
    assert_eq!(chosen, Some(Backends::VULKAN), "WGPU_BACKEND should still pick Vulkan when asked to");
}

#[test]
fn other_platforms_keep_the_wgpu_default() {
    assert_eq!(backends(false, None), None, "macOS and Linux should keep wgpu's own choice");
}
