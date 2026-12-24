//! # Constructive::Requirement::Requirements_Test::rail_state_current

#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

	let Knowledge = Root.join("Target/Knowledge.redb");

	if !Knowledge.is_file() {
		return;
	}

	let _Guard = B!(Locked(Store_Lock()));

	let Capabilities =
		Store::Contract::Capability::Read(&Knowledge).expect("reads capabilities");

	let Compositions =
		Store::Contract::Composition::Read(&Knowledge).expect("reads compositions");

	let Routes = Store::Contract::Route::Read(&Knowledge).expect("reads routes");

	let Active =
		Store::Contract::Selection::Active::Fn(&Knowledge).expect("active selection");

	let Rails = Store::Flow::Rail::Read(&Knowledge).expect("reads rails");

	let (Expected, _) = Store::Flow::Rail::Reduce::Fn(
		&Capabilities,
		&Compositions,
		&Routes,
		&Active.Composition,
		&Rails,
	)
	.expect("reduces rails");

	for One in &Expected {
		assert_eq!(
			Rails
				.iter()
				.find(|Each| Each.ID == One.ID)
				.unwrap_or_else(|| {
					panic!("rail `{}` is absent from the store", One.ID)
				},)
				.State,
			One.State,
			"rail `{}` is stale",
			One.ID
		);
	}

	let Subscriptions =
		Store::Projection::Subscription::Read(&Knowledge).expect("reads subscriptions");

	for Capability in Capabilities.iter().filter(|Each| Each.Compiled) {
		let Rail = format!("Capability/{}", Capability.ID);

		assert!(
			Rails.iter().any(|Each| Each.ID == Rail),
			"compiled capability `{}` has no rail",
			Capability.ID
		);

	let Flag = Compositional::Cfg::Capability::Capability_Name::Fn(&Capability.Feature);

		assert!(
			Subscriptions
				.iter()
				.any(|Each| Each.Consumer == "Cfg" && Each.Detail == Flag),
			"compiled capability `{}` has no Cfg subscription for `{Flag}`",
			Capability.ID
		);
	}
}

use std::path::{Path, PathBuf};
use Store::Build::Model;
use crate::Requirement::Declaration::Records::Fn as Records;
use crate::Requirement::Declaration::Table::Spec::Const as Spec;

use crate::Requirement::Requirements_Test::Support::StoreLock::Fn as Store_Lock;
use crate::Requirement::Requirements_Test::Support::Files::Fn as Files;
