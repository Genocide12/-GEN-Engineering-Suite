//! Review of PR #4992: a test that needs a device takes the render device (`shared_device`) and
//! creates one of its own only when no render device can exist in the process (a second Vulkan
//! instance races the render device: Vulkan-Loader#1863). Another test turning GPU rendering off,
//! or the window's device being adopted, must not make `shared_device` say there is none while a
//! render could still create it. One test in its own process: the switches are process-wide.

use std::time::Duration;

#[test]
fn the_shared_device_is_settled_while_gpu_rendering_is_off_or_the_window_device_pending() {
    genlight_gpu::set_window_device_pending(true);
    genlight_gpu::set_enabled(false);
    let t0 = std::time::Instant::now();
    let adoption = std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(200));
        // (the adoption couldn't start)
        genlight_gpu::set_window_device_pending(false);
    });
    let shared = genlight_gpu::shared_device();
    let waited = t0.elapsed();
    adoption.join().unwrap();
    if genlight_gpu::env_off_reason().is_none() {
        assert!(waited >= Duration::from_millis(200), "waited for the window's device ({waited:?})");
    }
    // created, or failed for good, or switched off by the environment: no render device can appear later
    assert!(genlight_gpu::ready(), "the render device is settled");
    genlight_gpu::set_enabled(true);
    assert_eq!(shared.is_some(), genlight_gpu::available(), "the device renders use");
    if shared.is_none() {
        genlight_testkit::skip!(Gpu, "no GPU device: {:?}", genlight_gpu::unavailable_reason());
    }
}
