//! # Hosted::ExtensionCompatibility::Dependency::Same_Extension_ID: whether two extension identifiers name the same extension

/// Whether two extension identifiers name the same extension
/// (case-insensitive, matching VS Code's `areSameExtensions`).
pub fn Fn(Left: &str, Right: &str) -> bool {
	Left.trim().eq_ignore_ascii_case(Right.trim())
}
