//! # Factory::Test::Support::Parses: structured parse of expanded Rust
//!
//! ## Contract
//!
//! - `Fn(<Source>) -> syn::File` parses expanded output through `syn` and
//!   panics with the parser diagnostic and the source when it is not valid
//!   Rust, so shape tests assert structure instead of token spelling alone.

/// Parse expanded Rust through `syn`, panicking with the diagnostic and the
/// source when it is not a valid file.
pub fn Fn(Source:&str) -> syn::File {

	syn::parse_file(Source).unwrap_or_else(|Why| {
		panic!("expanded output is not valid Rust: {Why}\n{Source}")
	})
}
