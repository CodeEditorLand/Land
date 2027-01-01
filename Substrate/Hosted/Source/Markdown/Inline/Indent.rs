//! # Hosted::Markdown::Inline::Indent: GitHub-safe non-breaking-space indentation
//!
//! ## Contract
//!
//! - `Fn(<Depth>) -> String`: renders `Depth * 4` non-breaking spaces.
//! - `MUST` multiply the depth by 4 (mechanism: `repeat(Depth * 4)`).
//!
//! ## Limits
//!
//! - Non-breaking spaces, not tabs or regular spaces.

/// Renders `Depth * 4` non-breaking spaces for GitHub-safe indentation.
pub fn Fn(Depth: usize) -> String { "&nbsp;".repeat(Depth * 4) }
