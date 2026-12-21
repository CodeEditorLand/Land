//! # Tabular::JSON: pure JSON parse, render and value extraction
//!
//! ## Contract
//!
//! - `Parse` MUST parse text into a JSON value; `Parse_Optional` MUST return
//!   `None` on malformed text.
//! - `Pretty`/`Text` MUST serialize with `serde_json` (pretty/compact).
//! - `Tabbed` MUST serialize pretty JSON indented with tabs, without a trailing
//!   newline.
//! - `Str`, `Strings`, `Strings_Of` and `String_Map` MUST extract string fields
//!   from JSON values without panicking on a missing or mistyped field.
//!
//! ## Limits
//!
//! - Pure JSON value mechanics; no file I/O.

use bbtree::unsync::BBTreeMap;
use serde::Serialize;
use serde_json::Value;

/// Parses JSON text into a value.
pub fn Parse(Text:&str) -> Result<Value, String> {
	serde_json::from_str(Text).map_err(|Error| Error.to_string())
}

/// Parses JSON text, returning `None` when it does not parse.
pub fn Parse_Optional(Text:&str) -> Option<Value> {
	serde_json::from_str(Text).ok()
}

/// Renders a value as pretty JSON.
pub fn Pretty<T:Serialize + ?Sized>(Value:&T) -> Result<String, String> {
	serde_json::to_string_pretty(Value).map_err(|Error| Error.to_string())
}

/// Renders a value as compact JSON.
pub fn Text<T:Serialize + ?Sized>(Value:&T) -> Result<String, String> {
	serde_json::to_string(Value).map_err(|Error| Error.to_string())
}

/// Renders a value as pretty JSON indented with tabs, without a trailing
/// newline.
pub fn Tabbed<T:Serialize + ?Sized>(Value:&T) -> Result<String, String> {
	let mut Out:Vec<u8> = Vec::new();

	let Formatter = serde_json::ser::PrettyFormatter::with_indent(b"	");

	let mut Writer =
		serde_json::Serializer::with_formatter(&mut Out, Formatter);

	Value.serialize(&mut Writer).map_err(|Error| Error.to_string())?;

	String::from_utf8(Out).map_err(|Error| Error.to_string())
}

/// The string field `Key` of `Value`, if present and a string.
pub fn Str<'a>(Value:&'a Value, Key:&str) -> Option<&'a str> {
	Value.get(Key).and_then(|Item| Item.as_str())
}

/// The array of strings under `Key`, empty when missing or mistyped.
pub fn Strings(Value:&Value, Key:&str) -> Vec<String> {
	Value.get(Key).map(Strings_Of).unwrap_or_default()
}

/// The strings of an array value, empty when not an array.
pub fn Strings_Of(Value:&Value) -> Vec<String> {
	Value
		.as_array()
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Item| Item.as_str().map(|Text| Text.to_string()))
				.collect()
		})
		.unwrap_or_default()
}

/// The object of string fields under `Key`, empty when missing or mistyped.
pub fn String_Map(Value:&Value, Key:&str) -> BBTreeMap<String, String> {
	Value
		.get(Key)
		.and_then(|Item| Item.as_object())
		.map(|Map| {
			Map.iter()
				.filter_map(|(Name, Value)| {
					Value.as_str().map(|Text| (Name.clone(), Text.to_string()))
				})
				.collect()
		})
		.unwrap_or_default()
}
