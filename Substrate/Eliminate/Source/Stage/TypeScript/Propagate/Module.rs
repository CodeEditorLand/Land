//! # Eliminate::Stage::TypeScript::Propagate::Module: one workspace module path and text

/// One workspace module path and its current text.
pub struct ModuleRow {
	/// Normalized absolute module path key.
	pub Path: String,

	/// The module's current source text.
	pub Text: String,
}
