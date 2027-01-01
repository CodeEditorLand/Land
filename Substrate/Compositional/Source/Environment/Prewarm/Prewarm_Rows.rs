//! # Environment::Prewarm::Prewarm_Rows: Prewarm_Rows

/// The build-only rows pre-warmed into `cargo:rustc-env` and the generated
/// module: every resolved environment row whose
/// `Hosted::Environment::Registry` scope is `Scope::Baked`, in sorted key
/// order. Product identity and tier capabilities resolve through their
/// generated owners (`Common::Generated::ProductIdentity`/`BuildInfo`,
/// `ProductRouter::Identity`, `Generated_FeatureCore::Runtime`), so they are
/// never baked here.
pub fn Fn(
	Environment: &BBTreeMap<String, String>,

	_Discovered: &BBTreeSet<String>,
) -> Vec<(String, String)> {
	let mut Rows: Vec<(String, String)> = Environment
		.iter()
		.filter(|(Key, _)| {
			Hosted::Environment::Registry::Find(Key.as_str()).is_some_and(
				|Row| Row.Scope == Hosted::Environment::Registry::Scope::Baked,
			)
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

	/// Only `Scope::Baked` registry rows are baked: the returned rows are a
	/// sorted subset of the resolved environment that excludes generated
	/// product identity and tier capabilities, and selection is deterministic.
	#[test]
	fn Select_Only_Registry_Baked_Inputs_In_Sorted_Order() {
		let mut Environment: BBTreeMap<String, String> = BBTreeMap::new();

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

		let Rows = Fn(&Environment, &BBTreeSet::new());

		assert!(Rows.windows(2).all(|Pair| Pair[0].0 < Pair[1].0));

		for (Key, Value) in &Rows {
			assert_eq!(Environment.get(Key), Some(Value));

			assert_eq!(
				Hosted::Environment::Registry::Find(Key).map(|Row| Row.Scope),
				Some(Hosted::Environment::Registry::Scope::Baked)
			);
		}

		for Excluded in [
			"ProductVersion",
			"TierIPC",
			"TierWebSocket",
			"NetworkMountainPort",
		] {
			assert!(Rows.iter().all(|(Key, _)| Key != Excluded));
		}

		assert!(Rows.iter().any(|(Key, _)| Key == "MistDNS"));

		assert_eq!(Rows, Fn(&Environment, &BBTreeSet::new()));
	}
}
