//! # Hosted::ExtensionManifest::Raw::Event_Strings: activation event strings for one contributes section field

/// `<Prefix><Field>` for every array entry of `Section` whose field is a
/// non-empty string.
pub fn Fn(
	Contributes: &Value,

	Section: &str,

	Field: &str,

	Prefix: &str,
) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	for Entry in Array(Contributes, Section) {
		if let Some(Value) = Text(Entry, Field) {
			Out.push(format!("{Prefix}{Value}"));
		}
	}

	Out
}

use serde_json::Value;

use super::Array::Fn as Array;
use super::Text::Fn as Text;
