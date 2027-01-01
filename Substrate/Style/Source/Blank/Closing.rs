//! # Style::Blank::Closing: whether a line continues with a closing delimiter
//!
//! ## Contract
//!
//! - `Fn(Line:&str) -> bool` MUST report whether `Line` begins with a delimiter
//!   that continues the previous line (a leading `}`, `)`, `]`, `,` or `;`).
//!
//! ## Limits
//!
//! - Leading whitespace only; no comment handling.

/// Whether `Line` begins with a delimiter that continues the previous line.
pub fn Fn(Line: &str) -> bool {
	match Line.trim_start().chars().next() {
		Some('}') | Some(')') | Some(']') | Some(',') | Some(';') => true,

		_ => false,
	}
}
