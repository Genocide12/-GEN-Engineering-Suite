use std::sync::Arc;

use gentexture_compose::{BakedMaps, ImageStore, Inputs, PaintTarget, PixelStore};
use gentexture_core::Project;
use gentexture_geom::{Mesh, UvGBuffer};

/// Compositor inputs frozen at stroke start. A mask target identifies the layer that owns it;
/// no target reads the document's composite.
#[derive(Clone, Debug)]
pub struct PickupSnapshot {
    pub project: Project,
    pub ts: usize,
    pub target: Option<PaintTarget>,
    pub mesh: Arc<Mesh>,
    pub bounds: (gentexture_geom::glam::Vec3, gentexture_geom::glam::Vec3),
    pub pixels: PixelStore,
    pub baked: BakedMaps,
    pub images: ImageStore,
}

impl PickupSnapshot {
    pub(super) fn inputs<'a>(&'a self, gbuf: &'a UvGBuffer) -> Option<Inputs<'a>> {
        let set = self.project.texture_sets.get(self.ts)?;
        Some(Inputs {
            project: &self.project,
            ts: self.ts,
            mesh: &self.mesh,
            gbuf,
            pixels: &self.pixels,
            baked: &self.baked,
            block_scales: set.block_scales(),
            preview: None,
            images: &self.images,
            bounds: self.bounds,
        })
    }
}
