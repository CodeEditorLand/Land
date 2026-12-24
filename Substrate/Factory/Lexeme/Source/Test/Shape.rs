//! # Lexeme::Test::Shape: shape templates and the URI value shape
//!
//! ## Contract
//!
//! - Every shape emits its template tokens; `Uri_Value` expands to one valid
//!   Rust expression that decodes `file://` URLs without `replace`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod The_Shapes_Emit_Their_Templates;

pub mod Uri_Value_Decodes_File_Urls;
