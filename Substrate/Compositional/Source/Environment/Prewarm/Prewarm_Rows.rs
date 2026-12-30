//! # Environment::Prewarm::Prewarm_Rows: Prewarm_Rows

/// The build-only rows pre-warmed into `cargo:rustc-env` and the generated
/// module: every resolved environment row whose
/// `Hosted::Environment::Registry` scope is `Scope::Baked`, in sorted key
/// order. Product identity and tier capabilities resolve through their
/// generated owners (`Common::Generated::ProductIdentity`/`BuildInfo`,
/// `ProductRouter::Identity`, `Generated_FeatureCore::Runtime`), so they are
/// never baked here.
pub fn Fn(
	Environment:&BBTreeMap<String, String>,

	_Discovered:&BBTreeSet<String>,
) -> Vec<(String, String)> {
	let mut Rows:Vec<(String, String)> = Environment
		.iter()
		.filter(|(Key, _)| {
			Hosted::Environment::Registry::Find(Key.as_str()).is_some_and(|Row| {
				Row.Scope == Hosted::Environment::Registry::Scope::Baked
			})
		})
		.map(|(Key, Value)| (Key.clone(), Value.clone()))
		.collect();

	Rows.sort();

	Rows
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

#[cfg(test)]
mod Tests {
	use bbtree::unsync::{BBTreeMap, BBTreeSet};

	use super::Fn;

	/// Only `Scope::Baked` registry rows are baked: build-only inputs stay,
	/// product identity and tier capabilities are owned by their generated
	/// projections and never enter the snapshot.
	#[test]
	fn prewarm_rows_select_only_registry_baked_inputs() {
		let mut Environment:BBTreeMap<String, String> = BBTreeMap::new();

		for (Key, Value) in [
			("MistDNS", "Enabled"),
			("TierCommandEventBroadcast", "On"),
			("ProductVersion", "9.9.9"),
			("TierIPC", "Node"),
			("TierWebSocket", "Mist"),
			("NetworkMountainPort", "50051"),
		] {
			Environment.insert(Key.to_string(), Value.to_string());
		}

		assert_eq!(
			Fn(&Environment, &BBTreeSet::new()),
			vec![
				("MistDNS".to_string(), "Enabled".to_string()),
				(
					"TierCommandEventBroadcast".to_string(),
					"On".to_string()
				),
			]
		);
	}
}
