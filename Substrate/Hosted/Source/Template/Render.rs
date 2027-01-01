//! # Hosted::Template::Render: escape values and fill placeholders
//!
//! ## Contract
//!
//! - `Fn(<Template>, <Values>, <Mode>) -> Result<String, String>`: escapes
//!   every value with `Escape::Fn(<Mode>, <Value>)`, then substitutes through
//!   `Substitute::Fn`. Unknown or malformed holes propagate the `Substitute`
//!   error.
//! - `MUST` be deterministic and never rescan substituted values.
//!
//! ## Limits
//!
//! - Escapes only substituted values; literal template text is emitted verbatim
//!   and is the caller's responsibility to keep valid for the target.

/// Escapes each value for `Mode` and renders `Template`.
pub fn Fn(
	Template: &str,

	Values: &[(&str, &str)],

	Mode: &super::Mode::TemplateModeEnum,
) -> Result<String, String> {
	let Escaped: Vec<(String, String)> = Values
		.iter()
		.map(|(Key, Value)| {
			((*Key).to_string(), super::Escape::Fn(Mode, Value))
		})
		.collect();

	let Pairs: Vec<(&str, &str)> = Escaped
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	super::Substitute::Fn(Template, &Pairs)
}
