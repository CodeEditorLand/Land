//! # Rail::At_Call_Site: a call-site compile error
//!
//! ## Contract
//!
//! - `Fn(<Message>) -> syn::Error` MUST convert a refusal message into a
//!   call-site compile error.
//!
//! ## Limits
//!
//! - No source span beyond the call site.

use proc_macro2::Span;

/// Convert a refusal message into a call-site compile error.
pub(crate) fn Fn(Message:String) -> syn::Error {
	syn::Error::new(Span::call_site(), Message)
}
