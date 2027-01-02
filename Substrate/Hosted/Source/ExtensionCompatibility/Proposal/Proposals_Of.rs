//! # Hosted::ExtensionCompatibility::Proposal::Proposals_Of: the enabledApiProposals a manifest value declares, sorted and deduplicated

/// The `enabledApiProposals` a manifest value declares, sorted and
/// deduplicated. Accepts the array form and the object-keys form.
pub fn Fn(Manifest: &Value) -> Vec<String> {
	let mut Enabled: Vec<String> = match Manifest.get("enabledApiProposals") {
		Some(Value::Array(Items)) => {
			Items
				.iter()
				.filter_map(|Each| Each.as_str().map(str::to_string))
				.collect()
		},

		Some(Value::Object(Members)) => Members.keys().cloned().collect(),

		_ => Vec::new(),
	};

	Enabled.sort();

	Enabled.dedup();

	Enabled
}

use serde_json::Value;
