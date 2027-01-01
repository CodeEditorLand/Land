//! # Hosted::Code::Parse: read and parse one Rust file
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<syn::File, Vec<String>>`: reads one Rust file as
//!   UTF-8 and parses it with `syn::parse_file`, naming the path in every
//!   error.
//! - Refuses an unreadable file or a parse error with one message naming the
//!   path (mechanism: `Err(vec![format!(...)]`)`).
//!
//! ## Limits
//!
//! - Returns a single-element error vector, not a list of diagnostics.
//! - Reads the file through the shared bounded `Hosted::Scan::File::Text`
//!   cache; the text is cached, not streamed.

/// Reads and parses one Rust file, naming the path in every error.
pub fn Fn(Path:&std::path::Path) -> Result<syn::File, Vec<String>> {

	let Text = match crate::Scan::File::Text(Path) {
		Ok(Text) => Text,

		Err(Error) => {
			return Err(vec![format!("{}: {Error}", Path.display())]);
		},
	};

	match syn::parse_file(&Text) {
		Ok(File) => Ok(File),

		Err(Error) => Err(vec![format!("{}: {Error}", Path.display())]),
	}
}
