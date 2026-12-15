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
}
