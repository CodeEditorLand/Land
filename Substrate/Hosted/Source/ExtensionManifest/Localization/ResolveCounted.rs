//! # Hosted::ExtensionManifest::Localization::ResolveCounted: replace %key% values and count substitutions and unresolved keys

/// Replace `%key%` string values and count substitutions and unresolved keys.
pub fn Fn(
	Value: &mut Value,

	NLS: &Map<String, Value>,

	Replaced: &mut u32,

	Unresolved: &mut u32,
) {
	match Value {
		Value::String(Text) => {
			if Text.len() >= 2 && Text.starts_with('%') && Text.ends_with('%') {
				let Key = &Text[1..Text.len() - 1];

				if !Key.is_empty() && !Key.contains('%') {
					match NLS.get(Key).and_then(|Each| Each.as_str()) {
						Some(Message) => {
							*Text = Message.to_string();

							*Replaced += 1;
						},

						None => {
							*Unresolved += 1;
						},
					}
				}
			}
		},

		Value::Array(Items) => {
			for Item in Items {
				Fn(Item, NLS, Replaced, Unresolved);
			}
		},

		Value::Object(Object) => {
			for (_, Field) in Object {
				Fn(Field, NLS, Replaced, Unresolved);
			}
		},

		_ => {},
	}
}

use serde_json::{Map, Value};
