//! # FactoryMacro::Compile: compile the shared lexicon
//!
//! ## What this is
//!
//! Compiles the shared `Factory/Source/Definition.rs` block through
//! `Factory::Global::Compile()` fresh for one proc-macro invocation.
//!
//! ## Why it exists
//!
//! `T!` and `reference!` share one table loader; the fresh call keeps
//! `proc_macro2::Span` values invocation-scoped (a cached table in a
//! `thread_local!` can trigger a rustc use-after-free ICE).
//!
//! ## What it refuses
//!
//! A definition that does not compile is returned as `Err(String)` and
//! rendered by `Error::Fn` as `compile_error!`.

/// Compile the shared lexicon from its definition file.
pub(crate) fn Fn() -> Result<Lexicon::Table::Table, String> {
	Factory::Global::Compile()
}
