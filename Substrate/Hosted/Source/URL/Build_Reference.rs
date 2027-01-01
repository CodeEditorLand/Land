//! # Hosted::URL::Build_Reference: raw reference-form URI assembly
//!
//! ## Contract
//!
//! - `Fn(<Scheme>, <Authority>, <Path>, <Query>, <Fragment>) -> String`:
//!   assembles `scheme:` followed by `//<Authority>` only when the authority is
//!   non-empty or the scheme is `file`, then `<Path>`, `?<Query>` and
//!   `#<Fragment>` only when non-empty.
//! - `MUST` mirror the raw `URI.toString(true)` shape without encoding
//!   (mechanism: `push_str` / `push`).
//!
//! ## Limits
//!
//! - No validation, normalisation or percent-encoding; components are trusted.
//! - Scheme comparison is exact: callers pass a lower-case scheme.

/// Assembles a raw reference-form URI
/// (`scheme:[//authority]path[?query][#fragment]`).
pub fn Fn(
	Scheme: &str,

	Authority: &str,

	Path: &str,

	Query: &str,

	Fragment: &str,
) -> String {
	let mut Out = String::with_capacity(
		Scheme.len()
			+ Authority.len()
			+ Path.len()
			+ Query.len()
			+ Fragment.len()
			+ 5,
	);

	Out.push_str(Scheme);

	Out.push(':');

	if !Authority.is_empty() || Scheme == "file" {
		Out.push_str("//");
	}

	Out.push_str(Authority);

	Out.push_str(Path);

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
