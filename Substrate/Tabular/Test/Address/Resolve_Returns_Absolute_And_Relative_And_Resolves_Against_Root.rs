//! # Tabular::Test::Address::Resolve_Returns_Absolute_And_Relative_And_Resolves_Against_Root: resolve returns absolute and relative and resolves against root

#[test]
fn Fn() {
	let Root = Scratch("resolve");

	let Store = Root.join("Substrate").join("Store").join("Knowledge.redb");

	let File =
		Root.join("Substrate").join("Store").join("Nested").join("Row.rs");

	let (Absolute, Relative) =
		Address::Resolve::Fn(&Store, &File.display().to_string())
			.expect("absolute resolve");

	assert_eq!(Absolute, File);

	assert_eq!(Relative, "Substrate/Store/Nested/Row.rs");

	let (From_Relative, Relative_Again) =
		Address::Resolve::Fn(&Store, "Substrate/Store/Nested/Row.rs")
			.expect("relative resolve");

	assert_eq!(From_Relative, File);

	assert_eq!(Relative_Again, "Substrate/Store/Nested/Row.rs");

	let _ = std::fs::remove_dir_all(&Root);
}

use Tabular::Storage::Address;

use crate::Support::Scratch::Fn as Scratch;
