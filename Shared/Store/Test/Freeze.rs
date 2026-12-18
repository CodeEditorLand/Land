//! # Store::Freeze / Store::Lock test: sealed constants and their variant lock

use std::path::PathBuf;

use Store::{Freeze, Lock};

fn Scratch(Name:&str) -> PathBuf {
	let At = std::env::temp_dir()
		.join(format!("land-store-freeze-{Name}-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	At
}

fn Row(
	Variant:&str,

	Kind:&str,

	Target:&str,

	Key:&str,

	Value:&str,
) -> Freeze::Type {
	let mut Each = Freeze::Type {
		Id:format!("{Variant}/{Kind}/{Target}/{Key}"),

		Variant:Variant.to_string(),

		Kind:Kind.to_string(),

		Target:Target.to_string(),

		Key:Key.to_string(),

		Value:Value.to_string(),

		Digest:String::new(),

		Derivation:"platform.ts".to_string(),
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
		Id:"macos-arm64-desktop/Release".to_string(),

		Variant:"macos-arm64-desktop".to_string(),

		Count:Rows.len() as u32,

		Digest:Freeze::Set_Digest(&Rows),

		Derivation:"Maintain".to_string(),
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

	Store::Family::Txn(&At, || {
		Freeze::Write(&At, &Rows)?;

		Lock::Write(
			&At,
			&[Lock::Type {
				Id:"macos-arm64-desktop/Current".to_string(),
				Variant:"macos-arm64-desktop".to_string(),
				Count,
				Digest,
				Derivation:"test".to_string(),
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
			Id:"macos-arm64-desktop/Current".to_string(),
			Variant:"macos-arm64-desktop".to_string(),
			Count:Rows.len() as u32,
			Digest:Freeze::Set_Digest(&Rows),
			Derivation:"test".to_string(),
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
	let Root = std::env::temp_dir()
		.join(format!("land-store-freeze-derive-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Element/Sky/Public"))
		.expect("descriptor dir");

	std::fs::create_dir_all(Root.join("Shared")).expect("shared dir");

	std::fs::create_dir_all(Root.join("Target")).expect("target dir");

	std::fs::write(
		Root.join("Element/Sky/Public/product.json"),
		"{\n	\"dataFolderName\": \".from-file\",\n	\"enableTelemetry\": \
		 false,\n	\"quality\": \"stable\"\n}\n",
	)
	.expect("write descriptor");

	let At = Root.join("Target/Knowledge.redb");

	let Env = |Key:&str, Value:&str| {
		Store::Env::Type {
			Key:Key.to_string(),

			Profiles:vec!["test".to_string()],

			Value:Value.to_string(),

			Reader:"test".to_string(),

			Verdict:"Read".to_string(),
		}
	};

	Store::Env::Write(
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

	assert!(
		Rows.iter()
			.all(|Each| Each.Kind == "Product" && Each.Target == "product"
				|| Each.Kind == "Platform"
					&& Each.Target == "vs/base/common/platform")
	);

	let Platform = Rows
		.iter()
		.filter(|Each| Each.Kind == "Platform")
		.count();

	assert_eq!(Platform, 11, "one platform freeze per flag");

	let Mac = Find("isMacintosh").expect("isMacintosh row");

	assert_eq!(
		Mac.Value,
		match std::env::consts::OS == "macos" {
			true => "true",

			false => "false",
		}
	);

	let _ = std::fs::remove_dir_all(&Root);
}
