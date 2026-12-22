//! # Hosted::Code::Ident: a call-site identifier
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> IdentToken`: a call-site identifier.
//! - `MUST` use `Span::call_site()` (mechanism: `IdentToken::new`).
//!
//! ## Limits
//!
//! - Does not validate `Name` as a Rust identifier; `proc_macro2` panics on an
//!   invalid one.

use proc_macro2::{
	Ident as IdentToken,
	Span,
};

/// Creates a call-site identifier.
pub fn Fn(Name:&str) -> IdentToken {
	IdentToken::new(Name, Span::call_site())
}
