//! # LibraryStore::Projection::Subscription::Derive: derive the `Cfg` subscriptions mechanically: one per compiled capability (`land_cap_<Feature>` on rail `Capability/<ID>`) plus the authored non-`Cfg` rows

/// Derive the `Cfg` subscriptions mechanically: one per compiled capability
/// (`land_cap_<Feature>` on rail `Capability/<ID>`), plus the authored
/// non-`Cfg` rows (projection subscribers and the like).
pub fn Fn(Capabilities: &[crate::Contract::Capability::Type]) -> Vec<Type> {
	let mut Out: Vec<Type> =
		Defaults().into_iter().filter(|Each| Each.Consumer != "Cfg").collect();

	for Cap in Capabilities {
		if !Cap.Compiled || Cap.Feature.is_empty() {
			continue;
		}

		let ID = format!("cfg:{}", Cap.ID);

		if Out.iter().any(|Each| Each.ID == ID) {
			continue;
		}

		Out.push(Type {
			Consumer: String::from("Cfg"),
			Detail: Compositional::Cfg::Capability::Capability_Name::Fn(
				&Cap.Feature,
			),
			ID,
			Rail: format!("Capability/{}", Cap.ID),
		});
	}

	crate::Foundation::Family::Sort_By::Fn(&mut Out, |Each| Each.ID.clone());

	Out
}

use super::*;
