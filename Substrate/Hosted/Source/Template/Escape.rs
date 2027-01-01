//! # Hosted::Template::Escape: escape one placeholder value for its target
//!
//! ## Contract
//!
//! - `Fn(<Mode>, <Text>) -> String`: `Raw` returns `<Text>`; `Rust` returns
//!   `crate::Escape::Rust::Fn(<Text>)`; `JSON` returns the body of a JSON
//!   string with `"`/`\`/control characters escaped through `serde_json`.
//! - `MUST` never include surrounding quotes: templates own the delimiters.
//!
//! ## Limits
//!
//! - `JSON` follows `serde_json` string escaping (valid RFC 8259 JSON).
//! - No TypeScript/JavaScript mode: `Syntactic::TypeScript::Emit::String` and
//!   `Syntactic::TypeScript::Emit::Template` own that escaping through OXC.

/// Escapes `Text` as a value body for `Mode`.
pub fn Fn(Mode: &super::Mode::TemplateModeEnum, Text: &str) -> String {
	match Mode {
		super::Mode::TemplateModeEnum::Raw => Text.to_string(),

		super::Mode::TemplateModeEnum::Rust => crate::Escape::Rust::Fn(Text),

		super::Mode::TemplateModeEnum::JSON => {
			match serde_json::to_string(Text) {
				Ok(Quoted) => {
					Quoted
						.strip_prefix('"')
						.and_then(|Rest| Rest.strip_suffix('"'))
						.unwrap_or(Text)
						.to_string()
				},

				Err(_) => Text.to_string(),
			}
		},
	}
}
