pub(super) struct TileStroke {
    pub(super) size: (u32, u32),
    pub(super) fail: bool,
}

impl crate::brush_device::DeviceStroke for TileStroke {
    fn append_world(&mut self, _: &[gentexture_paint::Stamp], _: bool) -> Result<crate::brush_device::BrushTiles, String> {
        Err("texture-space strokes only".into())
    }

    fn append_uv(&mut self, stamps: &[gentexture_paint::UvStamp]) -> Result<crate::brush_device::BrushTiles, String> {
        use gentexture_texel::TILE;
        if self.fail {
            return Err("The GPU reported an error in a test".into());
        }

        Ok(stamps.iter().map(|stamp| ((stamp.center.x * self.size.0 as f32) as u32 / TILE, (stamp.center.y * self.size.1 as f32) as u32 / TILE)).collect())
    }

    fn read_alpha(&self, tiles: &crate::brush_device::BrushTiles) -> Result<gentexture_texel::TileImage, String> {
        let mut alpha = gentexture_texel::TileImage::new(self.size.0, self.size.1, 1);
        for &(x, y) in tiles {
            alpha.set_tile(x, y, Some(std::sync::Arc::new(vec![u16::MAX; gentexture_texel::TILE_AREA])));
        }
        Ok(alpha)
    }

    fn read_projection(&self, _: &crate::brush_device::BrushTiles) -> Result<crate::brush_device::ProjectedTiles, String> {
        Err("no projection".into())
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
