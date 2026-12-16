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
//! Nothing beyond `Factory::Global::Compile`; a bad definition is a build
//! failure, not a call-site refusal.

/// Compile the shared lexicon from its definition file.
pub(crate) fn Fn() -> Lexicon::Table::Table {
	Factory::Global::Compile()
}
