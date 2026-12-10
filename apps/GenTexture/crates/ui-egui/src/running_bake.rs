use std::sync::Arc;

use gentexture_engine::bake::Progress;

/// The texture set baking on a worker thread: its progress, its result and the maps it finishes
/// on the way (the 3D view shows one per UI poll).
pub struct RunningBake {
    pub set_index: usize,
    pub progress: Arc<Progress>,
    pub receiver: std::sync::mpsc::Receiver<gentexture_engine::Result<gentexture_engine::StreamedBake>>,
    pub maps: std::sync::mpsc::Receiver<gentexture_engine::StreamedMap>,
    /// Maps finished so far, and how many the set makes.
    pub maps_done: Arc<std::sync::atomic::AtomicUsize>,
    pub maps_total: usize,
    /// The maps received so far, kept when the bake is canceled even if the preview has closed
    pub finished: gentexture_engine::compose::BakedMaps,
    /// What the task bakes from and the newest stroke it saw, recorded with the finished maps a cancel keeps
    pub sources: std::collections::BTreeMap<gentexture_engine::core::BakedMap, gentexture_engine::core::BakeSource>,
    pub painted_stroke: u64,
}
