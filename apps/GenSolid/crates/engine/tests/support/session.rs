// The root of each engine test binary includes this file (`include!`), so its tests name these as
// `crate::session()` and so on. Every session a test makes comes from here: the commands of the
// family crates (crates/engine-*) are installed first (`gensolid_engine_app::install`), and a
// command lookup before that panics.

/// [`gensolid_engine::Session::default`], with every command family installed.
#[allow(dead_code)]
pub(crate) fn session() -> gensolid_engine::Session {
    gensolid_engine_app::install();
    gensolid_engine::Session::default()
}

/// [`gensolid_engine::Session::new`], with every command family installed.
#[allow(dead_code)]
pub(crate) fn session_new(doc: gensolid_doc::Document) -> gensolid_engine::Session {
    gensolid_engine_app::install();
    gensolid_engine::Session::new(doc)
}

/// [`gensolid_engine::Session::opened_at`], with every command family installed.
#[allow(dead_code)]
pub(crate) fn session_opened_at(
    doc: gensolid_doc::Document,
    saved: Option<&gensolid_doc::SavedModel>,
    path: Option<&str>,
) -> gensolid_engine::Session {
    gensolid_engine_app::install();
    gensolid_engine::Session::opened_at(doc, saved, path)
}
