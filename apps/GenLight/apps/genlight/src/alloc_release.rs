//! Give memory the system allocator keeps after frees back to the system
//! ([`genlight_engine::memory::set_release_hook`]). The platform call lives in
//! `genlight-sysmem`, the workspace's only crate allowed `unsafe`.

/// Install the hook.
pub fn install() {
    genlight_engine::memory::set_release_hook(release);
}

fn release() {
    let _ = genlight_sysmem::release_free_memory();
}
