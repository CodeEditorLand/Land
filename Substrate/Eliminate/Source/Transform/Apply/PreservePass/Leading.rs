//! # Eliminate::Transform::Apply::PreservePass::Leading: the comment block above a binding
//!
//! Delegates to `Eliminate::Stage::TypeScript::Edit::Leading`, the single
//! owner of the leading-comment byte range.

/// The byte range of the contiguous comment lines directly above `Start`,
/// when the line directly above is a comment; `None` otherwise.
pub(super) fn Fn(Source: &str, Start: usize) -> Option<(usize, usize)> {
	crate::Stage::TypeScript::Leading::Fn(Source, Start)
}
