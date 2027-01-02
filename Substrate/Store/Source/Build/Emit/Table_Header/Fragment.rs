//! # LibraryStore::Build::Emit::Table_Header::Fragment: renders the documented header for one include!d generated table template

/// Renders the documented header for one generated table template whose file
/// is `include!`d, so every line is a plain `//` comment: rustc refuses inner
/// doc comments (`//!`) inside an `include!`d file (E0753).
pub fn Fn(Table: &str, Tuple: &str, Lookup: &str) -> String {
	let Docs = super::Fn(Table, Tuple, Lookup);

	let mut Out = String::with_capacity(Docs.len());

	for Line in Docs.split_inclusive('\n') {
		match Line.strip_prefix("//!") {
			Some(Rest) => {
				Out.push_str("//");

				Out.push_str(Rest);
			},

			None => Out.push_str(Line),
		}
	}

	Out
}
