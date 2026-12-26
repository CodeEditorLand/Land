//! # Tabular::Record::JSON::Encode::Tabbed: Tabbed

/// Renders a value as pretty JSON indented with tabs, without a trailing
/// newline.
pub fn Fn<T:Serialize + ?Sized>(Value:&T) -> Result<String, String> {

	let mut Out:Vec<u8> = Vec::new();

	let mut Writer = serde_json::Serializer::with_formatter(
		&mut Out,

		serde_json::ser::PrettyFormatter::with_indent(b"	"),
	);

	Value.serialize(&mut Writer).map_err(|Error| Error.to_string())?;

	String::from_utf8(Out).map_err(|Error| Error.to_string())
}

use bbtree::unsync::BBTreeMap;

use serde::Serialize;

use serde_json::Value;
