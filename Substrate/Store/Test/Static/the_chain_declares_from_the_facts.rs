//! # LibraryStore::Test::Static::the_chain_declares_from_the_facts: the chain declares from the facts
//!
//! ## Contract
//!
//! - `Fn` pins the `the_chain_declares_from_the_facts` case as authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("chain");

	let Store = Fixture.Store();

	LibraryStore::Workflow::Port::Write(
		&Store,

		&LibraryStore::Workflow::Port::Defaults(),
	)
	.expect("writes ports");

	let mut Machines = LibraryStore::Lifecycle::Machine::Defaults();

	for Port in LibraryStore::Workflow::Port::Defaults() {
		Machines.extend(LibraryStore::Workflow::Port::Lifecycle::Fn(&Port));
	}

	LibraryStore::Lifecycle::Machine::Write(&Store, &Machines)
		.expect("writes machines");

	LibraryStore::Contract::Capability::Write(
		&Store,

		&LibraryStore::Contract::Capability::Defaults(),
	)
	.expect("writes capabilities");

	LibraryStore::Contract::Composition::Write(
		&Store,

		&LibraryStore::Contract::Composition::Defaults(),
	)
	.expect("writes compositions");

	LibraryStore::Contract::Selection::Write(
		&Store,

		&LibraryStore::Contract::Selection::Defaults(),
	)
	.expect("writes selections");

	LibraryStore::Contract::Route::Write(
		&Store,

		&LibraryStore::Contract::Route::Defaults(),
	)
	.expect("writes routes");

	let Trees = LibraryStore::Knowledge::Tree::Derive::Fn(&Store)
		.expect("derives trees");

	LibraryStore::Knowledge::Tree::Write(&Store, &Trees).expect("writes trees");

	let Capabilities = LibraryStore::Contract::Capability::Derive::Fn(&Store)
		.expect("derives capabilities");

	LibraryStore::Contract::Capability::Write(&Store, &Capabilities)
		.expect("writes capabilities");

	let Subscriptions =
		LibraryStore::Projection::Subscription::Derive::Fn(&Capabilities);

	LibraryStore::Projection::Subscription::Write(&Store, &Subscriptions)
		.expect("writes subscriptions");

	let Compositions = LibraryStore::Contract::Composition::Read(&Store)
		.expect("reads compositions");

	let Routes =
		LibraryStore::Contract::Route::Read(&Store).expect("reads routes");

	let Active = LibraryStore::Contract::Selection::Active::Fn(&Store)
		.expect("active selection");

	let (Rails, _) = LibraryStore::Flow::Rail::Reduce::Fn(
		&Capabilities,

		&Compositions,

		&Routes,

		&Active.Composition,

		&[],
	)
	.expect("reduces rails");

	assert!(
		Rails.iter().any(|Each| {
			Each.ID == "Capability/DocumentService" && Each.State == "On"
		}),

		"the active composition provides DocumentService"
	);

	let (Headless_Rails, _) = LibraryStore::Flow::Rail::Reduce::Fn(
		&Capabilities,

		&Compositions,

		&Routes,

		"Headless",

		&[],
	)
	.expect("reduces Headless rails");

	let Manifest = LibraryStore::Build::Manifest::Derive_From_Rails::Fn(
		Compositions
			.iter()
			.find(|Each| Each.ID == "Headless")
			.expect("Headless is declared"),

		&Headless_Rails,

		&Capabilities,

		&Routes,
	);

	assert!(
		Manifest.Included.iter().any(|Each| Each == "cap:DocumentService"),

		"Headless includes DocumentService through the files tree root"
	);

	assert!(
		Manifest.Forbidden.iter().any(|Each| Each == "cap:CommandRelay"),

		"Headless forbids CommandRelay"
	);

	for Cap in Capabilities.iter().filter(|Each| Each.Compiled) {
		let Flag =
			Compositional::Cfg::Capability::Capability_Name::Fn(&Cap.Feature);

		assert!(
			Subscriptions
				.iter()
				.any(|Each| Each.Consumer == "Cfg" && Each.Detail == Flag),

			"missing Cfg subscription for `{Flag}`"
		);
	}
}

use crate::Support::Shared::Fixture::Struct as Fixture;
