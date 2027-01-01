//! # Projective::Render::Text::Key_Lines: break one `Key` expression
//!
//! ## Contract
//!
//! - `Fn(Text) -> Vec<(usize, String)>` MUST break one `Key` expression into
//!   `(level, text)` lines: the `When` rules, plus a chord's `|` starts a new
//!   line at the current level.
//!
//! ## Limits
//!
//! - Breaks on `|` in addition to the `When` rules.

/// Break one `Key` expression into `(level, text)` lines: the `When` rules,
/// plus a chord's `|` starts a new line at the current level so each key
/// part sits on its own indented line.
pub(in crate::Render) fn Fn(Text: &str) -> Vec<(usize, String)> {
	super::Expression_Lines::Fn(Text, true)
}
