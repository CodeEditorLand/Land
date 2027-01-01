//! # Hosted::Boundary::Scan: static scan for raw JSON tokens outside the boundary runtime
//!
//! ## Contract
//!
//! - `Fn(Text, Tokens) -> Vec<Hit>` reports one `Hit { Line, Token, Text }` per
//!   token found on a code line, with 1-based line numbers and the trimmed
//!   source line.
//! - `DefaultTokens` lists raw JSON parse/stringify/serialize tokens
//!   (`JSON.parse(`, `JSON.stringify(`, `serde_json::json!`,
//!   `serde_json::from_str`, `serde_json::from_slice`,
//!   `serde_json::from_value`).
//! - A line carrying `AllowMarker` (`boundary-runtime`) is skipped, and text
//!   after `//` is ignored.
//! - `MUST` never panic on any text or token list.
//!
//! ## Limits
//!
//! - Line-oriented, not an AST: tokens inside string literals on code lines are
//!   reported, and `//` inside a string literal truncates that line.
//! - Block comments are not stripped; callers pass handler source files and
//!   review the reported hits.

/// One raw JSON token hit on a source line.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Hit {
	pub Line: usize,

	pub Token: String,

	pub Text: String,
}

/// Tokens banned from protocol handlers outside the boundary runtime.
pub const DefaultTokens: &[&str] = &[
	"JSON.parse(",
	"JSON.stringify(",
	"serde_json::json!",
	"serde_json::from_str",
	"serde_json::from_slice",
	"serde_json::from_value",
];

/// Comment marker that opts one line out of the scan.
pub const AllowMarker: &str = "boundary-runtime";

/// Scans `Text` for each token and returns line-numbered hits.
pub fn Fn(Text: &str, Tokens: &[&str]) -> Vec<Hit> {
	let mut Hits = Vec::new();

	for (Index, RawLine) in Text.lines().enumerate() {
		if RawLine.contains(AllowMarker) {
			continue;
		}

		let Code = RawLine.split("//").next().unwrap_or(RawLine);

		for Token in Tokens {
			if Code.contains(Token) {
				Hits.push(Hit {
					Line: Index + 1,
					Token: (*Token).to_string(),
					Text: RawLine.trim().to_string(),
				});
			}
		}
	}

	Hits
}
