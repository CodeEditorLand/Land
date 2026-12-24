//! # LibraryStore::Test::Freeze::derive_reads_the_product_descriptor_and_overlays_env: derive reads the product descriptor and overlays env
//!
//! ## Contract
//!
//! - `Fn` pins the `derive_reads_the_product_descriptor_and_overlays_env` case as authored.

#[test]
fn Fn() {
	let F = Fixture::New("freeze-derive");

	let At = F.Dir("Target").join("Knowledge.redb");

	F.Dir("Substrate");

	F.File(
		"Element/Sky/Public/product.json",
		"{\n	\"dataFolderName\": \".from-file\",\n	\"enableTelemetry\": \
		 false,\n	\"quality\": \"stable\"\n}\n",
	);

	let Env = |Key:&str, Value:&str| {
		LibraryStore::Runtime::Env::Type {
			Key:Key.to_string(),

			Profiles:vec!["test".to_string()],

			Reader:"test".to_string(),

			Value:Value.to_string(),

			Verdict:"Read".to_string(),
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

	let Rows = Freeze::Derive::Fn(&At).expect("derive");

	let Find = |Key:&str| Rows.iter().find(|Each| Each.Key == Key).cloned();

	let Folder = Find("dataFolderName").expect("dataFolderName row");

	assert_eq!(Folder.Variant, "macos-arm64-desktop");

	assert_eq!(Folder.Value, "\".from-env\"");

	assert_eq!(Folder.Derivation, "Env/ProductDataFolderName");

	let Telemetry = Find("enableTelemetry").expect("enableTelemetry row");

	assert_eq!(Telemetry.Value, "false");

	assert_eq!(Telemetry.Derivation, "Element/Sky/Public/product.json");

	let Quality = Find("quality").expect("quality row");

	assert_eq!(Quality.Value, "\"stable\"");

	assert!(Rows.iter().all(|Each| {
		Each.Kind == "Product" && Each.Target == "product"
			|| Each.Kind == "Platform"
				&& Each.Target == "vs/base/common/platform"
	}));

	let Platform = Rows.iter().filter(|Each| Each.Kind == "Platform").count();

	assert_eq!(Platform, 11, "one platform freeze per flag");

	let Mac = Find("isMacintosh").expect("isMacintosh row");

	assert_eq!(
		Mac.Value,
		match std::env::consts::OS == "macos" {
			true => "true",

			false => "false",
		}
	);
}

use std::path::PathBuf;
use LibraryStore::Build::Freeze;
use LibraryStore::Build::Lock;
use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Shared::Scratch::Fn as Scratch;
