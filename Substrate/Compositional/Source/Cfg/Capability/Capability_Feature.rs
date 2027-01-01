//! # Cfg::Capability::Capability_Feature: Capability_Feature

/// The feature spelling of a capability name (`CommandRelay` ->
/// `command_relay`).
pub fn Fn(Name: &str) -> String {
	let mut Out = String::with_capacity(Name.len() + 4);

	for (Index, Character) in Name.chars().enumerate() {
		if Character.is_uppercase() && Index > 0 && !Out.ends_with('_') {
			Out.push('_');
		}

		for Lower in Character.to_lowercase() {
			Out.push(Lower);
		}
	}

	Out
}
