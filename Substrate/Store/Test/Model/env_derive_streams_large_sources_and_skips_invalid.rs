//! # LibraryStore::Test::Model::env_derive_streams_large_sources_and_skips_invalid: env derive streams large sources and skips invalid
//!
//! ## Contract
//!
//! - `Fn` pins the `env_derive_streams_large_sources_and_skips_invalid` case as
//!   authored.

#[test]
fn Fn() {
	let F = Fixture::New("env-stream");

	let Root = &F.Root;

	let mut Env = String::from(
		"# header\nProductFlavor=macos-arm64-desktop\nTierDataFolderName=\".from-env\"\nProductInvalidOnly=bad\n",
	);

	for Index in 0..3000 {
		Env.push_str(&format!("# filler {Index}\n"));
	}

	Env.push_str("ProductTail=tail-value\n");

	std::fs::write(Root.join(".env.LandLocal"), &Env).expect("env file");

	std::fs::write(
		Root.join(".env.LandBroken"),
		b"ProductBroken=1\n\xff\xfe\n",
	)
	.expect("broken env file");

	let mut Source = String::new();

	for Index in 0..3000 {
		Source.push_str(&format!("const Value{Index} = {Index};\n"));
	}

	Source.push_str("const A = process.env.ProductFlavor;\n");

	Source.push_str("const B = env!(\"TierDataFolderName\");\n");

	Source.push_str("const C = process.env.ProductTail;\n");

	Source.push_str("const D = env!(\"ProductOrphan\");\n");

	F.File("Element/Alpha/Configuration/Source/Large.ts", &Source);

	let Invalid = Root.join("Element/Beta/Configuration/Source/Invalid.ts");

	std::fs::create_dir_all(Invalid.parent().expect("invalid parent"))
		.expect("invalid parent directory");

	std::fs::write(
		&Invalid,
		b"const Bad = env!(\"ProductInvalidOnly\");\n\xff\xfe\n",
	)
	.expect("invalid source file");

	let Rows =
		LibraryStore::Runtime::Env::Derive::Fn(Root).expect("derive env");

	let Find = |Key: &str| Rows.iter().find(|Each| Each.Key == Key).cloned();

	let Flavor = Find("ProductFlavor").expect("ProductFlavor row");

	assert_eq!(Flavor.Value, "macos-arm64-desktop");

	assert_eq!(Flavor.Profiles, vec!["LandLocal".to_string()]);

	assert_eq!(Flavor.Reader, "Element/Alpha/Configuration/Source/Large.ts");

	assert_eq!(Flavor.Verdict, "Read");

	assert_eq!(
		Find("TierDataFolderName").expect("TierDataFolderName row").Value,
		".from-env"
	);

	assert_eq!(
		Find("ProductTail").expect("ProductTail row").Reader,
		"Element/Alpha/Configuration/Source/Large.ts"
	);

	assert!(
		Find("ProductBroken").is_none(),
		"invalid UTF-8 env file must be skipped whole"
	);

	let Invalid_Only =
		Find("ProductInvalidOnly").expect("ProductInvalidOnly row");

	assert_eq!(Invalid_Only.Reader, "");

	assert_eq!(Invalid_Only.Verdict, "Orphan");

	let Keys = LibraryStore::Runtime::Env::Read_Keys::Fn(Root);

	assert!(Keys.iter().any(|Each| Each == "ProductFlavor"));

	assert!(Keys.iter().any(|Each| Each == "TierDataFolderName"));

	assert!(Keys.iter().any(|Each| Each == "ProductOrphan"));

	assert!(
		!Keys.iter().any(|Each| Each == "ProductInvalidOnly"),
		"invalid UTF-8 source must contribute no keys"
	);

	// The source scan runs concurrently on native targets; repeated and
	// concurrent derivations must return the identical ordered rows.
	assert_eq!(
		LibraryStore::Runtime::Env::Derive::Fn(Root)
			.expect("repeated derive env"),
		Rows,
		"repeated env derivation equals the first pass"
	);

	let Handles: Vec<_> = (0..4)
		.map(|_| {
			let Root = Root.to_path_buf();

			std::thread::spawn(move || {
				LibraryStore::Runtime::Env::Derive::Fn(&Root)
					.expect("concurrent derive env")
			})
		})
		.collect();

	for Handle in Handles {
		assert_eq!(
			Handle.join().expect("env derive worker"),
			Rows,
			"concurrent env derivation equals the sequential rows"
		);
	}
}

use crate::Support::Shared::Fixture::Struct as Fixture;
