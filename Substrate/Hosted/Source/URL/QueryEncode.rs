//! # Hosted::URL::QueryEncode: percent-encoding for a query value
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: percent-encodes a query value, keeping ASCII
//!   alphanumerics, `-`, `_`, `.` and `~`, using `+` for spaces and uppercase
//!   hex escapes.
//! - Reuses `PercentEncode::Fn` for the unreserved set, the RFC 3986 reserved
//!   table and UTF-8 byte escapes, then maps each `%20` (which only a literal
//!   space can produce, because a literal `%` is already `%25`) to `+`.
//! - `MUST` encode UTF-8 bytes one at a time as `%XX` uppercase.
//!
//! ## Limits
//!
//! - Encodes bytes, not characters: a multi-byte character becomes one `%XX`
//!   per byte.
//! - Does not decode. Unlike `PercentEncode::Fn` (used for URI components,
//!   space `%20`), this is the `application/x-www-form-urlencoded` query-value
//!   spelling with space `+`.

/// Percent-encodes a query value, using `+` for spaces.
pub fn Fn(Text:&str) -> String {
	let Encoded = super::PercentEncode::Fn(Text);

	if Encoded.contains("%20") {
		Encoded.replace("%20", "+")
	} else {
		Encoded
	}
}
