//! # LibraryStore::Test::Model::the_store_requirements_projection_is_current: the store requirements projection is current
//!
//! ## Contract
//!
//! - `Fn` pins the `the_store_requirements_projection_is_current` case as
//!   authored.

// Historical check; Water is a retired research archive excluded from the
// root Cargo workspace.
#[test]
#[ignore = "historical requirement projection check; Water is a retired research archive"]
fn Fn() {

	let CrateDir = Path::new(env!("CARGO_MANIFEST_DIR"));

	LibraryStore::Foundation::Spec::Emit::Fn(CrateDir, "working-tree")
		.expect("emits");

	Projective::File::Gate::Fn(
		CrateDir,

		"Requirement.md",

		&LibraryStore::Build::Model::Requirement::Fn(
			"Store",

			"working-tree",

			&LibraryStore::Foundation::Spec::Record::Fn(),
		),
	)
	.expect("the store requirement projection is current");

	// The declaration is also rows in the store: the Console's `requirement`
	// observer and every consumer read the same table, not a code constant.
	let Store = match std::env::var("LAND_STORE") {
		Ok(Path) => std::path::PathBuf::from(Path),

		Err(_) => CrateDir.join("../..").join("Target/Knowledge.redb"),
	};

	if !Store.is_file() {
		return;
	}

	LibraryStore::Projection::Requirement::Write_With(
		&Store,

		&LibraryStore::Foundation::Spec::Record::Fn(),

		"store:requirement",

		"Substrate/Store/Model/Requirement.md",
	)
	.expect("writes store requirements");

	assert!(
		LibraryStore::Projection::Requirement::Read(&Store)
			.expect("reads requirements")
			.iter()
			.any(|Each| Each.Element == "Store" && Each.ID == "Rail_Coverage"),

		"store requirements are rows in the Requirement table"
	);

	// The source-change journal: every landed edit to Land code is a row.
	let Store = match std::env::var("LAND_STORE") {
		Ok(Path) => std::path::PathBuf::from(Path),

		Err(_) => CrateDir.join("../../Target/Knowledge.redb"),
	};

	if Store.is_file() {
		let Row = LibraryStore::Knowledge::Change::Read(&Store)
			.expect("reads changes");

		let Land = CrateDir.join("../..");

		let Text = LibraryStore::Build::Model::Changes::Fn(
			"Land",

			"working-tree",

			&Row,
		);

		Projective::File::Write::Fn(&Land, "Changes.md", &Text)
			.expect("writes changes");

		Projective::File::Gate::Fn(&Land, "Changes.md", &Text)
			.expect("the change journal projection is current");

		// The protocol machines: defaults are authored; the projection is
		// generated.
		let mut Machines = LibraryStore::Lifecycle::Machine::Defaults();

		for Port in LibraryStore::Workflow::Port::Defaults() {
			Machines.extend(LibraryStore::Workflow::Port::Lifecycle::Fn(&Port));
		}

		LibraryStore::Lifecycle::Machine::Write(&Store, &Machines)
			.expect("writes machines");

		let Row = LibraryStore::Lifecycle::Machine::Read(&Store)
			.expect("reads machines");

		let Text = LibraryStore::Build::Model::Machines::Fn(
			"Store",

			"working-tree",

			&Row,
		);

		Projective::File::Write::Fn(CrateDir, "Machines.md", &Text)
			.expect("writes machines");

		Projective::File::Gate::Fn(CrateDir, "Machines.md", &Text)
			.expect("the machines projection is current");

		let Text = LibraryStore::Build::Model::States::Fn(
			"Store",

			"working-tree",

			&Row,
		);

		Projective::File::Write::Fn(CrateDir, "States.md", &Text)
			.expect("writes states");

		Projective::File::Gate::Fn(CrateDir, "States.md", &Text)
			.expect("the states projection is current");

		// Trees, capabilities, compositions and the expected compile manifest.
		let Trees = LibraryStore::Knowledge::Tree::Derive::Fn(&Store)
			.expect("derives trees");

		LibraryStore::Knowledge::Tree::Write(&Store, &Trees)
			.expect("writes trees");

		let Tree_Row = LibraryStore::Knowledge::Tree::JSON_Rows(&Store)
			.expect("reads trees");

		let Text = Projective::Render::Family::Fn(
			"Store",

			"working-tree",

			&LibraryStore::Knowledge::Tree::Descriptor(),

			&Tree_Row,
		);

		Projective::File::Write::Fn(CrateDir, "Trees.md", &Text)
			.expect("writes trees projection");

		Projective::File::Gate::Fn(CrateDir, "Trees.md", &Text)
			.expect("the trees projection is current");

		let Derived = LibraryStore::Contract::Capability::Derive::Fn(&Store)
			.expect("derives capabilities");

		LibraryStore::Contract::Capability::Write(&Store, &Derived)
			.expect("writes capabilities");

		let Capabilities = LibraryStore::Contract::Capability::Read(&Store)
			.expect("reads capabilities");

		let Text = LibraryStore::Build::Model::Capabilities::Fn(
			"Store",

			"working-tree",

			&Capabilities,
		);

		Projective::File::Write::Fn(CrateDir, "Capabilities.md", &Text)
			.expect("writes capabilities");

		Projective::File::Gate::Fn(CrateDir, "Capabilities.md", &Text)
			.expect("the capabilities projection is current");

		// Authored routes: command -> handler, owner, required capability
		// (written after capabilities: validation checks the capability
		// exists).
		LibraryStore::Contract::Route::Write(
			&Store,

			&LibraryStore::Contract::Route::Defaults(),
		)
		.expect("writes routes");

		let Row =
			LibraryStore::Contract::Route::Read(&Store).expect("reads routes");

		let Text = LibraryStore::Build::Model::Routes::Fn(
			"Store",

			"working-tree",

			&Row,
		);

		Projective::File::Write::Fn(CrateDir, "Routes.md", &Text)
			.expect("writes routes");

		Projective::File::Gate::Fn(CrateDir, "Routes.md", &Text)
			.expect("the routes projection is current");

		LibraryStore::Contract::Composition::Write(
			&Store,

			&LibraryStore::Contract::Composition::Defaults(),
		)
		.expect("writes compositions");

		let Compositions = LibraryStore::Contract::Composition::Read(&Store)
			.expect("reads compositions");

		let Text = LibraryStore::Build::Model::Compositions::Fn(
			"Store",

			"working-tree",

			&Compositions,
		);

		Projective::File::Write::Fn(CrateDir, "Compositions.md", &Text)
			.expect("writes compositions");

		Projective::File::Gate::Fn(CrateDir, "Compositions.md", &Text)
			.expect("the compositions projection is current");

		let Routes =
			LibraryStore::Contract::Route::Read(&Store).expect("reads routes");

		LibraryStore::Build::Manifest::Write(&Store, &{
			let Eliminated:Vec<LibraryStore::Build::Manifest::Type> =
				Compositions
					.iter()
					.map(|One| {
						let (Rails, _) = LibraryStore::Flow::Rail::Reduce::Fn(
							&Capabilities,

							&Compositions,

							&Routes,

							&One.ID,

							&[],
						)
						.expect("reduces rails");

						LibraryStore::Build::Manifest::Derive_From_Rails::Fn(
							One,

							&Rails,

							&Capabilities,

							&Routes,
						)
					})
					.collect();

			Eliminated
		})
		.expect("writes manifests");

		let Row = LibraryStore::Build::Manifest::Read(&Store)
			.expect("reads manifests");

		let Text = LibraryStore::Build::Model::Manifests::Fn(
			"Store",

			"working-tree",

			&Row,
		);

		Projective::File::Write::Fn(CrateDir, "Manifests.md", &Text)
			.expect("writes manifests");

		Projective::File::Gate::Fn(CrateDir, "Manifests.md", &Text)
			.expect("the manifests projection is current");

		// Rails: selections, subscriptions, reducer, journal.
		LibraryStore::Contract::Constraint::Write(
			&Store,

			&LibraryStore::Contract::Constraint::Defaults(),
		)
		.expect("writes constraints");

		LibraryStore::Contract::Selection::Write(
			&Store,

			&LibraryStore::Contract::Selection::Defaults(),
		)
		.expect("writes selections");

		LibraryStore::Projection::Subscription::Write(
			&Store,

			&LibraryStore::Projection::Subscription::Derive::Fn(&Capabilities),
		)
		.expect("writes subscriptions");

		let Active = LibraryStore::Contract::Selection::Active::Fn(&Store)
			.expect("active selection");

		let Existing =
			LibraryStore::Flow::Rail::Read(&Store).unwrap_or_default();

		let (Rails, Touches) = LibraryStore::Flow::Rail::Reduce::Fn(
			&Capabilities,

			&Compositions,

			&Routes,

			&Active.Composition,

			&Existing,
		)
		.expect("reduces rails");

		LibraryStore::Flow::Rail::Write(&Store, &Rails).expect("writes rails");

		LibraryStore::Flow::Rail::Write_Touches::Fn(&Store, &Touches)
			.expect("writes touches");

		let Row = LibraryStore::Flow::Rail::Read(&Store).expect("reads rails");

		let Text = LibraryStore::Build::Model::Rails::Fn(
			"Store",

			"working-tree",

			&Row,
		);

		Projective::File::Write::Fn(CrateDir, "Rails.md", &Text)
			.expect("writes rails");

		Projective::File::Gate::Fn(CrateDir, "Rails.md", &Text)
			.expect("the rails projection is current");

		let Row = LibraryStore::Flow::Rail::Read_Touches::Fn(&Store)
			.expect("reads touches");

		let Text = LibraryStore::Build::Model::Touches::Fn(
			"Store",

			"working-tree",

			&Row,
		);

		Projective::File::Write::Fn(CrateDir, "Touches.md", &Text)
			.expect("writes touches");

		Projective::File::Gate::Fn(CrateDir, "Touches.md", &Text)
			.expect("the touches projection is current");

		let Row = LibraryStore::Projection::Subscription::Read(&Store)
			.expect("reads subscriptions");

		let Text = LibraryStore::Build::Model::Subscriptions::Fn(
			"Store",

			"working-tree",

			&Row,
		);

		Projective::File::Write::Fn(CrateDir, "Subscriptions.md", &Text)
			.expect("writes subscriptions");

		Projective::File::Gate::Fn(CrateDir, "Subscriptions.md", &Text)
			.expect("the subscriptions projection is current");

		let Row = LibraryStore::Contract::Selection::Read(&Store)
			.expect("reads selections");

		let Text = LibraryStore::Build::Model::Selections::Fn(
			"Store",

			"working-tree",

			&Row,
		);

		Projective::File::Write::Fn(CrateDir, "Selections.md", &Text)
			.expect("writes selections");

		Projective::File::Gate::Fn(CrateDir, "Selections.md", &Text)
			.expect("the selections projection is current");

		// Checks, diagnostics and the reduction journal.
		LibraryStore::Build::Check::Write(
			&Store,

			&LibraryStore::Build::Check::Defaults(),
		)
		.expect("writes checks");

		let Digest = Projective::File::Digest_Of::Fn(
			&LibraryStore::Flow::Rail::Read(&Store)
				.expect("reads rails")
				.iter()
				.map(|Each| format!("{}={}", Each.ID, Each.State))
				.collect::<Vec<_>>()
				.join(";"),
		);

		LibraryStore::Flow::Reduction::Append::Fn(
			&Store,

			"Rail::Reduce",

			&Digest,

			&[],
		)
		.expect("appends reduction");

		LibraryStore::Workflow::Need::Write(
			&Store,

			&LibraryStore::Workflow::Need::Defaults(),
		)
		.expect("writes needs");

		LibraryStore::Lifecycle::Terminal::Write(
			&Store,

			&LibraryStore::Lifecycle::Terminal::Defaults(),
		)
		.expect("writes terminals");

		LibraryStore::Flow::Connection::Write(
			&Store,

			&LibraryStore::Flow::Connection::Defaults(),
		)
		.expect("writes connections");

		LibraryStore::Flow::Reducer::Run(&Store, "Connection::Derive")
			.expect("derives connections");

		LibraryStore::Projection::View::Write(
			&Store,

			&LibraryStore::Projection::View::Derive::Fn(&Store)
				.expect("derives views"),
		)
		.expect("writes views");

		LibraryStore::Projection::Column::Write(
			&Store,

			&LibraryStore::Projection::Column::Derive::Fn(&Store)
				.expect("derives columns"),
		)
		.expect("writes columns");

		LibraryStore::Projection::Index::Write(
			&Store,

			&LibraryStore::Projection::Index::Derive::Fn(&Store)
				.expect("derives indexes"),
		)
		.expect("writes indexes");

		LibraryStore::Projection::Listener::Write(
			&Store,

			&LibraryStore::Projection::Listener::Derive::Fn(&Store)
				.expect("derives listeners"),
		)
		.expect("writes listeners");

		LibraryStore::Foundation::Error::Write(
			&Store,

			&LibraryStore::Foundation::Error::Defaults(),
		)
		.expect("writes errors");

		let mut Families = LibraryStore::Lifecycle::StateFamily::Read(&Store)
			.unwrap_or_default();

		for Each in LibraryStore::Lifecycle::StateFamily::From_Machines(&Store)
			.unwrap_or_default()

		{
			if !Families
				.iter()
				.any(|One| One.Name == Each.Name && One.Module == Each.Module)

			{
				Families.push(Each);
			}
		}

		LibraryStore::Lifecycle::StateFamily::Write(&Store, &Families)
			.expect("writes state families");

		LibraryStore::Lifecycle::Position::Write(
			&Store,

			&LibraryStore::Lifecycle::Position::Derive::Fn(&Store)
				.expect("derives positions"),
		)
		.expect("writes positions");

		LibraryStore::Runtime::Env::Write(
			&Store,

			&LibraryStore::Runtime::Env::Derive::Fn(&Land)
				.expect("derives env keys"),
		)
		.expect("writes env keys");

		LibraryStore::Runtime::Require::Write(
			&Store,

			&LibraryStore::Runtime::Require::Derive(&Land)
				.expect("derives requirements"),
		)
		.expect("writes requirements");

		LibraryStore::Foundation::Reference::Write(
			&Store,

			&LibraryStore::Foundation::Reference::Defaults(),
		)
		.expect("writes references");

		LibraryStore::Workflow::Decision::Write(
			&Store,

			&LibraryStore::Workflow::Decision::Defaults(),
		)
		.expect("writes decisions");

		LibraryStore::Interface::Host::Write(
			&Store,

			&LibraryStore::Interface::Host::Defaults(),
		)
		.expect("writes hosts");

		LibraryStore::Interface::Host::Declaration::Entry::Write(
			&Store,

			&LibraryStore::Interface::Host::Declaration::Entry::Defaults(),
		)
		.expect("writes host entries");

		LibraryStore::Interface::Boundary::Write(
			&Store,

			&LibraryStore::Interface::Boundary::Derive(&Store)
				.expect("derives boundaries"),
		)
		.expect("writes boundaries");

		LibraryStore::Interface::Substitution::Write(
			&Store,

			&LibraryStore::Interface::Substitution::Defaults(),
		)
		.expect("writes substitutions");

		let Keys = LibraryStore::Inventory::Key::Collect(&Store)
			.expect("collects keys");

		LibraryStore::Inventory::Key::Write(&Store, &Keys)
			.expect("writes keys");

		LibraryStore::Flow::Reducer::Write(
			&Store,

			&LibraryStore::Flow::Reducer::Defaults(),
		)
		.expect("writes reducers before checks");

		let Keys = LibraryStore::Inventory::Key::Collect(&Store)
			.expect("collects keys after reducers");

		LibraryStore::Inventory::Key::Write(&Store, &Keys)
			.expect("writes keys after reducers");

		LibraryStore::Foundation::Family::Rehash::Fn(&Store)
			.expect("rehashes family digests");

		let Diagnostics =
			LibraryStore::Build::Check::Run::Fn(&Store).expect("runs checks");

		assert!(Diagnostics.is_empty(), "checks must pass: {Diagnostics:?}");

		let Row =
			LibraryStore::Build::Check::Read(&Store).expect("reads checks");

		let Text = LibraryStore::Build::Model::Checks::Fn(
			"Store",

			"working-tree",

			&Row,
		);

		Projective::File::Write::Fn(CrateDir, "Checks.md", &Text)
			.expect("writes checks");

		Projective::File::Gate::Fn(CrateDir, "Checks.md", &Text)
			.expect("the checks projection is current");

		let Row = LibraryStore::Build::Check::Read_Diagnostics::Fn(&Store)
			.expect("reads diagnostics");

		let Text = LibraryStore::Build::Model::Diagnostics::Fn(
			"Store",

			"working-tree",

			&Row,
		);

		Projective::File::Write::Fn(CrateDir, "Diagnostics.md", &Text)
			.expect("writes diagnostics");

		Projective::File::Gate::Fn(CrateDir, "Diagnostics.md", &Text)
			.expect("the diagnostics projection is current");

		let Row = LibraryStore::Flow::Reduction::Read(&Store)
			.expect("reads reductions");

		let Text = LibraryStore::Build::Model::Reductions::Fn(
			"Store",

			"working-tree",

			&Row,
		);

		Projective::File::Write::Fn(CrateDir, "Reductions.md", &Text)
			.expect("writes reductions");

		Projective::File::Gate::Fn(CrateDir, "Reductions.md", &Text)
			.expect("the reductions projection is current");

		// Reducers and features: the registries the Console and gates read.
		LibraryStore::Flow::Reducer::Write(
			&Store,

			&LibraryStore::Flow::Reducer::Defaults(),
		)
		.expect("writes reducers");

		let Row =
			LibraryStore::Flow::Reducer::Read(&Store).expect("reads reducers");

		let Text = LibraryStore::Build::Model::Reducers::Fn(
			"Store",

			"working-tree",

			&Row,
		);

		Projective::File::Write::Fn(CrateDir, "Reducers.md", &Text)
			.expect("writes reducers");

		Projective::File::Gate::Fn(CrateDir, "Reducers.md", &Text)
			.expect("the reducers projection is current");

		assert_eq!(
			LibraryStore::Flow::Cascade::Run::Order::Fn(&Store)
				.expect("derives the cascade order"),

			vec![
				"Tree::Derive",

				"Capability::Derive",

				"Subscription::Derive",

				"Position::Derive",

				"Selection::Derive",

				"Rail::Reduce",

				"Manifest::Derive_From_Rails",

				"Feature::Derive",

				"Check::Run",

				"S2::Reflow",

				"Freeze::Run",

				"Lock::Verify"
			],

			"the cascade order is derived from the Reducer graph"
		);

		// Seed only when empty: a derived Feature table (Feature::Derive from
		// the VSCode Schema) must survive a re-run of this gate.
		if LibraryStore::Contract::Feature::Read(&Store)
			.map(|Row| Row.is_empty())
			.unwrap_or(true)

		{
			let Seeded = LibraryStore::Contract::Feature::Derive::Fn(&Store)
				.expect("derives features");

			LibraryStore::Contract::Feature::Write(&Store, &Seeded)
				.expect("writes features");
		}

		let Row = LibraryStore::Contract::Feature::Read(&Store)
			.expect("reads features");

		let Text = LibraryStore::Build::Model::Features::Fn(
			"Store",

			"working-tree",

			&Row,
		);

		Projective::File::Write::Fn(CrateDir, "Features.md", &Text)
			.expect("writes features");

		Projective::File::Gate::Fn(CrateDir, "Features.md", &Text)
			.expect("the features projection is current");

		LibraryStore::Workflow::Port::Write(
			&Store,

			&LibraryStore::Workflow::Port::Defaults(),
		)
		.expect("writes ports");

		// Commitlog is not projected: its `Writes` field carries the full
		// added/removed key list per transaction, so the table grows without
		// bound and cannot be committed.
		for Family in [
			LibraryStore::Knowledge::Adapter::Descriptor(),

			LibraryStore::Knowledge::Candidate::Descriptor(),

			LibraryStore::Knowledge::Tool::Descriptor(),

			LibraryStore::Knowledge::Session::Descriptor(),

			LibraryStore::Knowledge::Turn::Descriptor(),

			LibraryStore::Knowledge::FactKind::Descriptor(),

			LibraryStore::Knowledge::Mined::Descriptor(),

			LibraryStore::Workflow::Port::Descriptor(),

			LibraryStore::Workflow::Step::Descriptor(),

			LibraryStore::Contract::Constraint::Descriptor(),

			LibraryStore::Interface::Boundary::Descriptor(),

			LibraryStore::Interface::Host::Descriptor(),

			LibraryStore::Interface::Host::Declaration::Entry::Descriptor(),

			LibraryStore::Projection::Consumer::Descriptor(),

			LibraryStore::Flow::Schedule::Descriptor(),

			LibraryStore::Flow::Connection::Descriptor(),

			LibraryStore::Build::Freeze::Descriptor(),

			LibraryStore::Build::Lock::Descriptor(),

			LibraryStore::Projection::View::Descriptor(),

			LibraryStore::Knowledge::ProducedBy::Descriptor(),

			LibraryStore::Knowledge::Concept::Descriptor(),

			LibraryStore::Projection::Column::Descriptor(),

			LibraryStore::Projection::Filter::Descriptor(),

			LibraryStore::Projection::Listener::Descriptor(),

			LibraryStore::Projection::Index::Descriptor(),
		] {
			let Row = (Family.Rows)(&Store).expect("reads family rows");

			let Text = Projective::Render::Family::Fn(
				"Store",

				"working-tree",

				&Family,

				&Row,
			);

			let File = format!("{}.md", Family.Title);

			Projective::File::Write::Fn(CrateDir, &File, &Text)
				.expect("writes family projection");

			Projective::File::Gate::Fn(CrateDir, &File, &Text)
				.expect("the family projection is current");
		}

		let State = LibraryStore::Foundation::Replay::Fn(&Store)
			.expect("replays the store");

		let Text = LibraryStore::Build::Model::Replay::Fn(
			"Store",

			"working-tree",

			&State,
		);

		Projective::File::Write::Fn(CrateDir, "Replay.md", &Text)
			.expect("writes replay");

		Projective::File::Gate::Fn(CrateDir, "Replay.md", &Text)
			.expect("the replay projection is current");
	}
}

use std::path::Path;

use crate::Support::Shared::Scratch::Fn as Scratch;
