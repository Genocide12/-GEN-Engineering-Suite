use gentexture_bake::tracing::Tracer;

pub(super) struct NamedTracer;

impl Tracer for NamedTracer {
    fn name(&self) -> String {
        "gpu".into()
    }

    fn scene<'a>(
        &'a self,
        _: &[gentexture_bake::tracing::TraceMesh<'a>],
    ) -> std::result::Result<Box<dyn gentexture_bake::tracing::RayScene + 'a>, gentexture_bake::BakeError> {
        Err(gentexture_bake::BakeError::Tracer("test tracer".into()))
    }
}
