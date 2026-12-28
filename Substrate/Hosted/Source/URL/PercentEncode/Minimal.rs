//! # Hosted::URL::PercentEncode::Minimal: escape only `?` and `#`
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: mirrors VS Code's `encodeURIComponentMinimal`: `?`
//!   becomes `%3F`, `#` becomes `%23`, and every other character is copied
//!   unchanged.
//!
//! ## Limits
//!
//! - Deliberately not a full URI encoder: it is the `SkipEncoding` fast path of
//!   `URI.toString(true)`.

/// Encodes only `?` and `#`, leaving every other character unchanged.
pub fn Fn(Text:&str) -> String {

	let Start = match Text
		.find(|Character:char| Character == '?' || Character == '#')

	{
		Some(Index) => Index,

		None => return Text.to_string(),
	};

	let mut Encoded = String::with_capacity(Text.len() + 4);

	Encoded.push_str(&Text[..Start]);

	for Character in Text[Start..].chars() {
		match Character {
			'?' => Encoded.push_str("%3F"),

			'#' => Encoded.push_str("%23"),

			_ => Encoded.push(Character),
		}
	}

	Encoded
}
