//! # Lexeme::Local::Entry: the generic local-lexeme proc-macro entry
//!
//! ## Contract
//!
//! - `Fn(<Input>) -> TokenStream`: expands one local lexeme call and renders a
//!   refusal as `compile_error!`.

/// Expand one local lexeme call.
pub(crate) fn Fn(Input:TokenStream) -> TokenStream {

	match Expand::Fn(Stream::from(Input)) {
		Ok(Output) => Output.into(),

		Err(Why) => Error::Fn(Why),
	}
}

use proc_macro::TokenStream;

use proc_macro2::TokenStream as Stream;

use crate::Error;

use super::Expand;
