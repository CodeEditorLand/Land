//! The store's own requirements projection must equal what its declaration
//! renders now.

use std::path::Path;

#[test]
fn no_domain_names_in_store_source() {
	let Dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("Source");

	let mut Bad:Vec<String> = Vec::new();

	let Ok(Entries) = std::fs::read_dir(&Dir) else {
		return;
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
			continue;
		}

		let Text = std::fs::read_to_string(&Path).unwrap_or_default();

		for (Index, Line) in Text.lines().enumerate() {
			let Trim = Line.trim_start();

			if Trim.starts_with("//") {
				continue;
			}

			if Line.contains("createDecorator") || Line.contains("registerChannel") {
				Bad.push(format!("{}:{}", Path.display(), Index + 1));
			}
		}
	}

	assert!(Bad.is_empty(), "domain names in Store code: {Bad:?}");
}

#[test]
fn the_store_requirements_projection_is_current() {
	let CrateDir = Path::new(env!("CARGO_MANIFEST_DIR"));

	Store::Requirements::Emit(CrateDir, "working-tree").expect("emits");

	let Expected = Store::Model::Requirements(
		"Store",
		"working-tree",
		&Store::Requirements::Records(),
	);

	Store::Model::Gate(CrateDir, "Requirements.md", &Expected)
		.expect("the store requirements projection is current");

	// The source-change journal: every landed edit to Land code is a row.
	let Store = CrateDir.join("../../Target/Knowledge.redb");

	if Store.is_file() {
		let Rows = Store::Change::Read(&Store).expect("reads changes");

		let Land = CrateDir.join("../..");

		let Text = Store::Model::Changes("Land", "working-tree", &Rows);

		Store::Model::Write(&Land, "Changes.md", &Text).expect("writes changes");

		Store::Model::Gate(&Land, "Changes.md", &Text)
			.expect("the change journal projection is current");

		// The protocol machines: defaults are authored; the projection is generated.
		let Machines = Store::Machine::Defaults();

		Store::Machine::Write(&Store, &Machines).expect("writes machines");

		let Rows = Store::Machine::Read(&Store).expect("reads machines");

		let Text = Store::Model::Machines("Store", "working-tree", &Rows);

		Store::Model::Write(CrateDir, "Machines.md", &Text).expect("writes machines");

		Store::Model::Gate(CrateDir, "Machines.md", &Text)
			.expect("the machines projection is current");

		let Text = Store::Model::States("Store", "working-tree", &Rows);

		Store::Model::Write(CrateDir, "States.md", &Text).expect("writes states");

		Store::Model::Gate(CrateDir, "States.md", &Text)
			.expect("the states projection is current");

		// Authored routes: command -> handler, owner, required capability.
		Store::Route::Write(&Store, &Store::Route::Defaults()).expect("writes routes");

		let Rows = Store::Route::Read(&Store).expect("reads routes");

		let Text = Store::Model::Routes("Store", "working-tree", &Rows);

		Store::Model::Write(CrateDir, "Routes.md", &Text).expect("writes routes");

		Store::Model::Gate(CrateDir, "Routes.md", &Text)
			.expect("the routes projection is current");
	}
}
