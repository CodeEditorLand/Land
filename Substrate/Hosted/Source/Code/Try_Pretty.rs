//! # Hosted::Code::Try_Pretty: strict formatted Rust source from tokens
//!
//! ## Contract
//!
//! - `Fn(<Tokens>) -> Result<String, String>`: parses with `syn::parse2` and
//!   formats with `prettyplease`; a parse failure is an `Err` with the parser
//!   reason (no fallback text).
//! - `MUST` be the strict render path for generated executable Rust source and
//!   for `Store::Build::Emit::Render_Header`; `Pretty::Fn` stays tolerant only
//!   for callers that explicitly accept the `Render::Fn` fallback.
//!
//! ## Limits
//!
//! - Parses one complete Rust file; a fragment is not a file and is refused.
//! - Error text reports the `syn` message; no source span table is produced.

/// Parse and pretty-print one complete Rust file, refusing a parse failure.
pub fn Fn(Tokens: TokenStream) -> Result<String, String> {
	syn::parse2::<syn::File>(Tokens)
		.map(|File| prettyplease::unparse(&File))
		.map_err(|Each| format!("Rust tokens do not parse as a file: {Each}"))
}

use proc_macro2::TokenStream;
