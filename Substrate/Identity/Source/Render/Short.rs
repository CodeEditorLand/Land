//! # Identity::Render::Short: the short build key of a projection
//!
//! ## Contract
//!
//! - `Fn(&Digest::IdentityDigest) -> &str`: the first twelve hexadecimal
//!   characters of the build key, or the key itself when it is shorter.
//!
//! ## Limits
//!
//! - Private to `Render`; slices the key text, never parses it.

/// The display width of a build key, or the key itself when it is shorter.
pub(super) fn Fn(Build: &Digest::IdentityDigest) -> &str {
	let Text = Build.Text();

	match Text.len() > super::Width::Const {
		true => &Text[..super::Width::Const],

		false => Text,
	}
}

use super::super::Digest;
