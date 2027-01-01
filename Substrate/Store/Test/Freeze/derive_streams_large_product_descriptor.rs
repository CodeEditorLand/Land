//! # LibraryStore::Test::Freeze::derive_streams_large_product_descriptor: derive streams large product descriptor
//!
//! ## Contract
//!
//! - `Fn` pins the `derive_streams_large_product_descriptor` case as authored.

#[test]
fn Fn() {
	let F = Fixture::New("freeze-derive-stream");

	let At = F.Dir("Target").join("Knowledge.redb");

	F.Dir("Substrate");

	let Large = "a".repeat(3 * 64 * 1024 + 123);

	let Json = format!(
		"{{\n\t\"large\": \"{Large}\",\n\t\"dataFolderName\": \".from-file\",\n\t\"quality\": \"stable\"\n}}\n"
	);

	let Descriptor = F.File("Element/Sky/Public/product.json", &Json);

	let Env = |Key: &str, Value: &str| {
		LibraryStore::Runtime::Env::Type {
			Key: Key.to_string(),

			Profiles: vec!["test".to_string()],

			Reader: "test".to_string(),

			Value: Value.to_string(),

			Verdict: "Read".to_string(),
		}
	};

	LibraryStore::Runtime::Env::Write(
		&At,
		&[
			Env("ProductFlavor", "macos-arm64-desktop"),
			Env("ProductDataFolderName", ".from-env"),
		],
	)
	.expect("write env");

	let Rows = Freeze::Derive::Fn(&At).expect("derive large descriptor");

	let Find = |Key: &str| Rows.iter().find(|Each| Each.Key == Key).cloned();

	let Large_Row = Find("large").expect("large row");

	assert_eq!(Large_Row.Value, format!("\"{Large}\""));

	assert_eq!(Large_Row.Derivation, "Element/Sky/Public/product.json");

	assert_eq!(Find("quality").expect("quality row").Value, "\"stable\"");

	let Malformed = "{ not json";

	std::fs::write(&Descriptor, Malformed).expect("write malformed descriptor");

	let Expected = format!(
		"product descriptor {}: {}",
		Descriptor.display(),
		serde_json::from_str::<serde_json::Value>(Malformed)
			.expect_err("malformed reference")
	);

	match Freeze::Derive::Fn(&At) {
		Ok(_) => panic!("malformed descriptor must be refused"),

		Err(Why) => assert_eq!(Why, Expected),
	}
}

use LibraryStore::Build::Freeze;

use crate::Support::Shared::Fixture::Struct as Fixture;
