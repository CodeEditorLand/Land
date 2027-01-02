//! # LibraryStore::Build::Emit::Render_Header: render tokens as formatted Rust under an explicit documented header
//!
//! ## Contract
//!
//! - `Fn(Tokens, Banner) -> Result<String, String>`: formats tokens through the
//!   strict `Hosted::Code::Try_Pretty::Fn` and returns its parse error; when
//!   `Banner` is non-empty it is emitted above the formatted file with one
//!   separating newline.
//! - `MUST` refuse tokens that do not parse as a complete Rust file; there is
//!   no fallback text (mechanism: `Try_Pretty::Fn`).
//! - Generated files MUST be built from `quote!`/`syn` tokens passed here;
//!   string-concatenated source is refused by the `Emit` contract.
//!
//! ## Limits
//!
//! - Formatting and banner placement only; callers own the token model and the
//!   write decision.

/// Render tokens as formatted Rust under an explicit documented header.
pub fn Fn(Tokens: TokenStream, Banner: &str) -> Result<String, String> {
	let Body = Hosted::Code::Try_Pretty::Fn(Tokens)?;

	Ok(match Banner.is_empty() {
		true => Body,

		false => format!("{Banner}\n{Body}"),
	})
}

use super::*;
