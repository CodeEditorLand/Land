//! # Hosted::URL::PercentDecode: VS Code-compatible `%XX` URI-path decoding
//!
//! ## Contract
//!
//! - `Fn(<Input>) -> String`: mirrors VS Code's `percentDecode`
//!   (`uri.ts:758-765`): every maximal run of `%[0-9A-Za-z][0-9A-Za-z]` escapes
//!   is decoded with `decodeURIComponentGraceful` (`uri.ts:746-756`); text
//!   outside such runs is copied verbatim.
//! - `MUST NOT` drop bytes or corrupt valid multi-byte UTF-8 sequences: a run
//!   that decodes to valid UTF-8 is returned decoded (`%C3%BC` -> `ü`).
//! - A run containing a non-hex escape or malformed UTF-8 is split like
//!   `decodeURIComponentGraceful`: the leading three characters are kept
//!   literally and the remainder is retried. A lone `%A0` therefore stays
//!   `%A0`, `%41%2G` stays `%41%2G`, and `%C3%28` becomes `%C3(`.
//! - `MUST` be iterative: the graceful split is a loop over the run, never
//!   recursion, so a long malformed run cannot exhaust the stack.
//!
//! ## Limits
//!
//! - A `%` not followed by two ASCII alphanumerics, or a trailing `%`/`%X`, is
//!   copied verbatim.
//! - Decoding is UTF-8-only, as is `decodeURIComponent`: overlong encodings,
//!   surrogate code points and code points above U+10FFFF stay literal.

/// Decode percent-encoded characters in URI paths the way VS Code's
/// `percentDecode` does.
pub fn Fn(Input: &str) -> String {
	let Bytes = Input.as_bytes();

	let mut Output = String::with_capacity(Input.len());

	let mut Last = 0usize;

	let mut Index = 0usize;

	while Index < Bytes.len() {
		if Is_Escape_At(Bytes, Index) {
			Output.push_str(&Input[Last..Index]);

			let Start = Index;

			while Is_Escape_At(Bytes, Index) {
				Index += 3;
			}

			Decode_Graceful_Into(&Input[Start..Index], &mut Output);

			Last = Index;

			continue;
		}

		Index += 1;
	}

	Output.push_str(&Input[Last..]);

	Output
}

/// Whether `Bytes[Index..]` starts a `%[0-9A-Za-z][0-9A-Za-z]` triplet.
fn Is_Escape_At(Bytes: &[u8], Index: usize) -> bool {
	Index + 2 < Bytes.len()
		&& Bytes[Index] == b'%'
		&& Bytes[Index + 1].is_ascii_alphanumeric()
		&& Bytes[Index + 2].is_ascii_alphanumeric()
}

/// `decodeURIComponentGraceful`: append the decoded run, keeping the leading
/// triplet literal whenever the remaining run is not valid UTF-8 escapes.
fn Decode_Graceful_Into(Run: &str, Output: &mut String) {
	let mut Remaining = Run;

	loop {
		if let Some(Decoded) = Decode_Whole(Remaining) {
			Output.push_str(&Decoded);

			return;
		}

		if Remaining.len() > 3 {
			Output.push_str(&Remaining[..3]);

			Remaining = &Remaining[3..];

			continue;
		}

		Output.push_str(Remaining);

		return;
	}
}

/// `decodeURIComponent(Run)` for an escape-only run: `None` when an escape is
/// not hex or the decoded bytes are not valid UTF-8.
fn Decode_Whole(Run: &str) -> Option<String> {
	let Bytes = Run.as_bytes();

	if Bytes.len() % 3 != 0 {
		return None;
	}

	let mut Decoded: Vec<u8> = Vec::with_capacity(Bytes.len() / 3);

	let mut Index = 0;

	while Index < Bytes.len() {
		if Bytes[Index] != b'%' {
			return None;
		}

		Decoded.push(
			Hex_Digit(Bytes[Index + 1])? * 16 + Hex_Digit(Bytes[Index + 2])?,
		);

		Index += 3;
	}

	String::from_utf8(Decoded).ok()
}

/// Maps one ASCII hex digit to its nibble, or `None` for a non-hex byte.
fn Hex_Digit(Byte: u8) -> Option<u8> {
	match Byte {
		b'0'..=b'9' => Some(Byte - b'0'),

		b'a'..=b'f' => Some(Byte - b'a' + 10),

		b'A'..=b'F' => Some(Byte - b'A' + 10),

		_ => None,
	}
}
