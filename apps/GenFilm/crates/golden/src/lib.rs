//! Golden-image tests for GenFilm's renderer (test-only crate; the library is empty).
//!
//! `tests/golden.rs` builds small procedural projects (no media files), renders one frame of each
//! through the CPU reference compositor (`genfilm-render`) and compares it with a committed PNG
//! in `goldens/` using `genfilm_testkit::golden`. The same scenes are composited on the GPU
//! (`genfilm-gpu`) when an adapter is available and compared with the CPU result.
//!
//! Regenerate references with `GENFILM_BLESS=1 cargo test -p genfilm-golden`.
