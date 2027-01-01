//! # Projective::Render::Text::When_Lines: break one `When` expression
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<(usize, String)>` MUST break one `When` expression into
//!   `(level, text)` lines through `Expression_Lines::Fn(Text, false)`.
//!
//! ## Limits
//!
//! - The `When` rules only; no chord pipe break.

/// Break one `When` expression into `(level, text)` lines: after each `(` the
/// next part starts a new line one level deeper; after each `,` the next part
/// starts a new line at the current level; a `)` closes at the parent level.
/// Quoted text is copied verbatim; a `//` comment runs to the end of its line
/// unsplit; a source line break starts a new line at the current level.
pub(in crate::Render) fn Fn(Text: &str) -> Vec<(usize, String)> {
	super::Expression_Lines::Fn(Text, false)
}
