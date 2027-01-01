//! # Hosted::URL::PercentEncode: VS Code-compatible URI component encoding
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> String`: encodes one URI component like VS Code's
//!   `encodeURIComponentFast`: unreserved `A-Za-z0-9-._~` stay literal, the RFC
//!   3986 reserved table (`: / ? # [ ] @ ! $ & ' ( ) * + , ; =` and space) uses
//!   uppercase `%XX`, and every other character is encoded as its UTF-8 bytes
//!   in uppercase hex.
//! - `Fn_With(<Text>, <IsPath>, <IsAuthority>, <SkipEncoding>) -> String`: when
//!   `SkipEncoding` is true, only `?` and `#` are encoded (VS Code's
//!   `encodeURIComponentMinimal`); otherwise `IsPath` keeps `/` literal and
//!   `IsAuthority` keeps `[`, `]` and `:` literal.
//! - `Minimal::Fn(<Text>) -> String`: encodes only `?` and `#`; every other
//!   character (including non-ASCII) is copied unchanged.
//! - `MUST` encode a multi-byte character one `%XX` per UTF-8 byte, uppercase
//!   hex, and never panic for any `str`.
//!
//! ## Limits
//!
//! - Operates on valid Rust `str` only; lone UTF-16 surrogates cannot occur.
//! - No validation of the surrounding URI or scheme.

/// Encodes one URI component like VS Code's `encodeURIComponentFast`.
pub fn Fn(Text: &str) -> String { Fn_With(Text, false, false, false) }

/// Encodes one URI component with path, authority and minimal-encoding options.
pub fn Fn_With(
	Text: &str,

	IsPath: bool,

	IsAuthority: bool,

	SkipEncoding: bool,
) -> String {
	if SkipEncoding {
		return Minimal::Fn(Text);
	}

	if IsPath
		&& !Text.chars().any(|Character| {
			!(Character.is_ascii_alphanumeric()
				|| matches!(Character, '-' | '.' | '_' | '~' | '/'))
		}) {
		return Text.to_string();
	}

	let mut Encoded = String::with_capacity(Text.len());

	for Character in Text.chars() {
		let Unreserved = Character.is_ascii_alphanumeric()
			|| matches!(Character, '-' | '.' | '_' | '~')
			|| (IsPath && Character == '/')
			|| (IsAuthority && matches!(Character, '[' | ']' | ':'));

		if Unreserved {
			Encoded.push(Character);

			continue;
		}

		if let Some(Escape) = Reserved(Character) {
			Encoded.push_str(Escape);

			continue;
		}

		let mut Buffer = [0u8; 4];

		for Byte in Character.encode_utf8(&mut Buffer).as_bytes() {
			Encoded.push('%');

			Encoded.push(Hex(*Byte >> 4));

			Encoded.push(Hex(*Byte & 0x0F));
		}
	}

	Encoded
}

/// RFC 3986 reserved-character escape table (`encodeTable`).
fn Reserved(Character: char) -> Option<&'static str> {
	match Character {
		':' => Some("%3A"),

		'/' => Some("%2F"),

		'?' => Some("%3F"),

		'#' => Some("%23"),

		'[' => Some("%5B"),

		']' => Some("%5D"),

		'@' => Some("%40"),

		'!' => Some("%21"),

		'$' => Some("%24"),

		'&' => Some("%26"),

		'\'' => Some("%27"),

		'(' => Some("%28"),

		')' => Some("%29"),

		'*' => Some("%2A"),

		'+' => Some("%2B"),

		',' => Some("%2C"),

		';' => Some("%3B"),

		'=' => Some("%3D"),

		' ' => Some("%20"),

		_ => None,
	}
}

/// Upper-case hex digit for one nibble.
fn Hex(Nibble: u8) -> char {
	const DIGITS: &[u8; 16] = b"0123456789ABCDEF";

	DIGITS[(Nibble & 0x0F) as usize] as char
}

/// `encodeURIComponentMinimal`: escape only `?` and `#`.
pub mod Minimal;
