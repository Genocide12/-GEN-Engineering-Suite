/// A GPU brush that does not start, with `failure`
pub(super) struct NotStarting(pub(super) gentexture_engine::gpu_failure::GpuFailure);

impl gentexture_engine::brush_device::BrushDevice for NotStarting {
    fn start(
        &self,
        _: gentexture_engine::brush_device::BrushSurface,
    ) -> Result<Box<dyn gentexture_engine::brush_device::DeviceStroke>, gentexture_engine::gpu_failure::GpuFailure> {
        Err(self.0.clone())
    }
}
