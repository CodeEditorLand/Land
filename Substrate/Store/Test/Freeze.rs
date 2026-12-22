//! # LibraryStore::Test::Freeze: sealed constants and their variant lock
//!
//! ## Contract
//!
//! - `Freeze::Write(<At>, <Rows>)` MUST refuse a row whose `Digest` does not
//!   match `Freeze::Digest_For(<Row>)` (mechanism: `Result`).
//! - `Freeze::For_Variant(<At>, <Variant>)` MUST return only that variant's
//!   rows, and `Freeze::Set_Digest(<Rows>)` MUST summarize them for a lock.
//! - `Lock::Write(<At>, <Rows>)` MUST refuse a lock whose digest does not match
//!   the variant's current freeze set (mechanism: `Result`).
//! - `Lock::Verify(<At>)` MUST accept a fresh lock and MUST refuse after the
//!   freeze set changes.
//! - A lock written in the same transaction MUST see uncommitted freezes.
//! - `Freeze::Derive(<At>)` MUST read `product.json`, overlay matching `Env`
//!   rows, and emit one platform freeze per flag.
//!
//! ## Limits
//!
//! - The derive test pins the fixture's 11 platform flags and OS-dependent
//!   `isMacintosh` value; missing or malformed `product.json` is not covered.
//! - Only one variant (`macos-arm64-desktop`) and a `Server` fixture row are
//!   exercised.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::PathBuf;

use LibraryStore::{Freeze, Lock};

mod Support;

use Support::{Fixture, Scratch};

fn Row(
	Variant:&str,

	Kind:&str,

	Target:&str,

	Key:&str,

	Value:&str,
) -> Freeze::Type {
	let mut Each = Freeze::Type {
		Derivation:"platform.ts".to_string(),

		Digest:String::new(),

		ID:format!("{Variant}/{Kind}/{Target}/{Key}"),

		Key:Key.to_string(),

		Kind:Kind.to_string(),

		Target:Target.to_string(),

		Value:Value.to_string(),

		Variant:Variant.to_string(),
	};

	Each.Digest = Freeze::Digest_For(&Each);

	Each
}

#[test]
fn a_freeze_is_self_sealing() {
	let At = Scratch("seal");

	let Good = Row(
		"macos-arm64-desktop",
		"Platform",
		"vs/base/common/platform",
		"isMacintosh",
		"true",
	);

	Freeze::Write(&At, &[Good.clone()]).expect("write freeze");

	let mut Bad = Good;

	Bad.Value = "false".to_string();

	assert!(
		Freeze::Write(&At, &[Bad]).is_err(),
		"a tampered value breaks the seal"
	);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_lock_pins_the_variant_freeze_set() {
	let At = Scratch("lock");

	Freeze::Write(
		&At,
		&[
			Row(
				"macos-arm64-desktop",
				"Platform",
				"vs/base/common/platform",
				"isMacintosh",
				"true",
			),
			Row(
				"macos-arm64-desktop",
				"Product",
				"product",
				"dataFolderName",
				"\".fiddee\"",
			),
			Row(
				"Server",
				"Platform",
				"vs/base/common/platform",
				"isMacintosh",
				"false",
			),
		],
	)
	.expect("write freezes");

	let Rows = Freeze::For_Variant(&At, "macos-arm64-desktop")
		.expect("variant freezes");

	assert_eq!(Rows.len(), 2);

	let Lock_Row = Lock::Type {
		Count:Rows.len() as u32,

		Derivation:"Maintain".to_string(),

		Digest:Freeze::Set_Digest(&Rows),

		ID:"macos-arm64-desktop/Release".to_string(),

		Variant:"macos-arm64-desktop".to_string(),
	};

	Lock::Write(&At, &[Lock_Row.clone()]).expect("write lock");

	let mut Stale = Lock_Row;

	Stale.Digest = "0000".to_string();

	assert!(Lock::Write(&At, &[Stale]).is_err(), "a stale lock is refused");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn a_lock_in_the_same_transaction_sees_uncommitted_freezes() {

	let At = Scratch("compose");

	let Rows = vec![Row(
		"macos-arm64-desktop",

		"Platform",

		"vs/base/common/platform",

		"isMacintosh",

		"true",
	)];

	let Count = Rows.len() as u32;

	let Digest = Freeze::Set_Digest(&Rows);

	LibraryStore::Family::Txn(&At, || {
		Freeze::Write(&At, &Rows)?;

		Lock::Write(
			&At,

			&[Lock::Type {
				Count,
				Derivation:"test".to_string(),
				Digest,
				ID:"macos-arm64-desktop/Current".to_string(),
				Variant:"macos-arm64-desktop".to_string(),
			}],
		)?;

		Ok(())
	})
	.expect("composed freeze+lock in one transaction");

	assert_eq!(Lock::Read(&At).expect("locks").len(), 1);

	let _ = std::fs::remove_file(&At);
}

#[test]
fn lock_verify_detects_a_changed_freeze() {

	let At = Scratch("verify");

	let First = Row(
		"macos-arm64-desktop",

		"Platform",

		"vs/base/common/platform",

		"isMacintosh",

		"true",
	);

	Freeze::Write(&At, &[First]).expect("write freeze");

	let Rows =
		Freeze::For_Variant(&At, "macos-arm64-desktop").expect("freezes");

	Lock::Write(
		&At,

		&[Lock::Type {
			Count:Rows.len() as u32,
			Derivation:"test".to_string(),
			Digest:Freeze::Set_Digest(&Rows),
			ID:"macos-arm64-desktop/Current".to_string(),
			Variant:"macos-arm64-desktop".to_string(),
		}],
	)
	.expect("write lock");

	Lock::Verify(&At).expect("fresh lock verifies");

	let Changed = Row(
		"macos-arm64-desktop",

		"Platform",

		"vs/base/common/platform",

		"isMacintosh",

		"false",
	);

	Freeze::Write(&At, &[Changed]).expect("write changed freeze");

	assert!(Lock::Verify(&At).is_err(), "the lock is now stale");

	let _ = std::fs::remove_file(&At);
}

#[test]
fn derive_reads_the_product_descriptor_and_overlays_env() {

	let F = Fixture::New("freeze-derive");

	let At = F.Dir("Target").join("Knowledge.redb");

	F.Dir("Substrate");

	F.File(
		"Element/Sky/Public/product.json",

		"{\n	\"dataFolderName\": \".from-file\",\n	\"enableTelemetry\": \
		 false,\n	\"quality\": \"stable\"\n}\n",
	);

	let Env = |Key:&str, Value:&str| {
		LibraryStore::Env::Type {
			Key:Key.to_string(),

			Profiles:vec!["test".to_string()],

			Reader:"test".to_string(),

			Value:Value.to_string(),

			Verdict:"Read".to_string(),
		}
	};

	LibraryStore::Env::Write(
		&At,

		&[
			Env("ProductFlavor", "macos-arm64-desktop"),

			Env("ProductDataFolderName", ".from-env"),
		],
	)
	.expect("write env");

	let Rows = Freeze::Derive(&At).expect("derive");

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
