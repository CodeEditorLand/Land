//! # Hosted::MIME::Bare: drop parameters from a canonical media type
//!
//! ## Contract
//!
//! - `Fn(<MediaType>) -> &'static str`: returns the part of a media type before
//!   the first `;`, with trailing spaces removed.
//! - `MUST` return the input unchanged when it carries no parameter.
//!
//! ## Limits
//!
//! - Intended for a `&'static str` from this crate's table; it does not parse
//!   or validate arbitrary media-type syntax.

/// The media type without its `; charset=...` or other parameters.
pub fn Fn(MediaType:&'static str) -> &'static str {

	match MediaType.split_once(';') {
		Some((Base, _)) => Base.trim_end(),

		None => MediaType,
	}
}
