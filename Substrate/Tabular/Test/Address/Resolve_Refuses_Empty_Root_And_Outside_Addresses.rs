//! # Tabular::Test::Address::Resolve_Refuses_Empty_Root_And_Outside_Addresses: resolve refuses empty root and outside addresses

#[test]
fn Fn() {
	let Root = Scratch("refuse");

	let Store = Root.join("Substrate").join("Store").join("Knowledge.redb");

	assert!(Address::Resolve::Fn(&Store, "").is_err());

	assert!(Address::Resolve::Fn(&Store, &Root.display().to_string()).is_err());

	assert!(
		Address::Resolve::Fn(
			&Store,
			&Root
				.parent()
				.unwrap()
				.join(format!(
					"TabularAddress-Outside-{}.rs",
					std::process::id()
				))
				.display()
				.to_string()
		)
		.is_err()
	);

	assert!(Address::Resolve::Fn(&Store, "../outside.rs").is_err());

	let _ = std::fs::remove_dir_all(&Root);
}

use Tabular::Storage::Address;

use crate::Support::Scratch::Fn as Scratch;
