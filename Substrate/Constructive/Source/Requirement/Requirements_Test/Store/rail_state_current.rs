//! # Constructive::Requirement::Requirements_Test::rail_state_current: stored rail states match the reduced rails and every compiled capability has a rail and cfg subscription

#[test]
fn Fn() {
	let Root = TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"));

	let Knowledge = Root.join("Target/Knowledge.redb");

	if !Knowledge.is_file() {
		return;
	}

	let _Guard = B!(Locked(Store_Lock()));

	let Capabilities = Store::Contract::Capability::Read(&Knowledge)
		.expect("reads capabilities");

	let Compositions = Store::Contract::Composition::Read(&Knowledge)
		.expect("reads compositions");

	let Routes =
		Store::Contract::Route::Read(&Knowledge).expect("reads routes");

	let Active = Store::Contract::Selection::Active::Fn(&Knowledge)
		.expect("active selection");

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

	let Subscriptions = Store::Projection::Subscription::Read(&Knowledge)
		.expect("reads subscriptions");

	for Capability in Capabilities.iter().filter(|Each| Each.Compiled) {
		let Rail = format!("Capability/{}", Capability.ID);

		assert!(
			Rails.iter().any(|Each| Each.ID == Rail),
			"compiled capability `{}` has no rail",
			Capability.ID
		);

		let Flag = Compositional::Cfg::Capability::Capability_Name::Fn(
			&Capability.Feature,
		);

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

use crate::Requirement::{
	Declaration::{Records::Fn as Records, Table::Spec::Const as Spec},
	Requirements_Test::Support::{
		Files::Fn as Files,
		StoreLock::Fn as Store_Lock,
	},
};
