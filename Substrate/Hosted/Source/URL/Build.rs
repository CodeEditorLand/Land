//! # Hosted::URL::Build: URL assembly from components
//!
//! ## Contract
//!
//! - `Fn(<Scheme>, <Authority>, <Path>, <Query>, <Fragment>) -> String`:
//!   assembles `<Scheme>://<Authority><Path>` with `?<Query>` and `#<Fragment>`
//!   appended only when non-empty.
//! - `MUST` append `?` only for a non-empty query and `#` only for a non-empty
//!   fragment (mechanism: `is_empty` checks).
//!
//! ## Limits
//!
//! - Performs no validation or normalisation; components are trusted.
//! - Does not percent-encode: the caller owns the query text.

/// Assembles a URL from its components without validation or normalisation.
pub fn Fn(
	Scheme: &str,

	Authority: &str,

	Path: &str,

	Query: &str,

	Fragment: &str,
) -> String {
	let mut Out = format!("{Scheme}://{Authority}{Path}");

	if !Query.is_empty() {
		Out.push('?');

		Out.push_str(Query);
	}

	if !Fragment.is_empty() {
		Out.push('#');

		Out.push_str(Fragment);
	}

	Out
}
