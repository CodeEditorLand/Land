//! The store's own requirements projection must equal what its declaration
//! renders now.

use std::path::Path;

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
	}
}
