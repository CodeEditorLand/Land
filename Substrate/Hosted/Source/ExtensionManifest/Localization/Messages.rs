//! # Hosted::ExtensionManifest::Localization::Messages: flatten one package.nls.json value

/// Flatten `package.nls.json` into `key -> message`, accepting a string or a
/// `{ "message": ... }` entry.
pub fn Fn(Source: &Value) -> Map<String, Value> {
	let mut Out = Map::new();

	if let Some(Each) = Source.as_object() {
		for (Key, Value) in Each {
			let Message = match Value {
				Value::String(Text) => Some(Text.clone()),

				Value::Object(Object) => {
					Object
						.get("message")
						.and_then(Value::as_str)
						.map(str::to_string)
				},

				_ => None,
			};

			if let Some(Message) = Message {
				Out.insert(Key.clone(), Value::String(Message));
			}
		}
	}

	Out
}

use serde_json::{Map, Value};
