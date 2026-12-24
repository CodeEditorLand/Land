//! # Lexical::Lexeme::Render: pieces back to source text
//!
//! ## Contract
//!
//! - Rendering MUST walk a piece tree and write every leaf's text and group
//!   delimiters; the result MUST keep the author's layout with holes filled.
//! - Rendering MUST be total.
//!
//! ## Limits
//!
//! - One renderer shared by expander, reference table and tests.
//! - Expansion produces pieces, not strings.

pub mod Text;
