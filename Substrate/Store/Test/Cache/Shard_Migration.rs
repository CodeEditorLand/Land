//! # LibraryStore::Test::Cache::Shard_Migration: migration rollback, corruption and idempotency
//!
//! ## Contract
//!
//! - A migration that fails on a blocked shard path rolls back shard databases
//!   newly created by that attempt, leaves pre-existing shard databases and the
//!   legacy `records.redb` untouched, and returns an error.
//! - After the block is removed, a retry migrates every legacy row, removes the
//!   legacy file, keeps the pre-existing shard's record, and a rerun is
//!   idempotent (`Ok(0)`).
//! - A corrupt legacy database fails migration with the legacy file untouched
//!   and no shard database created.

const Version: &str = "store-factscan-test/1";

fn Configuration(
	Directory: PathBuf,
) -> Configuration::FactScanConfigurationRow {
	Configuration::FactScanConfigurationRow {
		Enabled: true,

		Directory,

		Max_Bytes: 0,

		Batch_Records: 1_000,

		Batch_Bytes: 0,

		Version: String::from(Version),

		Threads: 0,
	}
}

fn Envelope(
	Relative: &str,

	Key: &str,

	Payload: &[u8],
) -> LibraryStore::Cache::FactScan::Record::Envelope {
	LibraryStore::Cache::FactScan::Record::Envelope {
		Schema: Hosted::FactScan::Schema.to_string(),

		Key: Key.to_string(),

		Version: String::from(Version),

		Relative: Relative.to_string(),

		Content_SHA256: String::from("content-sha"),

		Kinds_SHA256: String::new(),

		Enums_SHA256: String::new(),

		Payload: Payload.to_vec(),
	}
}

#[test]
fn Fn() {
	let Root = TestSupport::Scratch::Dir::Fn(
		"store-factscan",
		"shard-migrate-rollback",
	);

	let Config = Configuration(Root.join("cache"));

	let Legacy_Path = LibraryStore::Cache::FactScan::Path::Fn(&Config);

	// A pre-existing Platform shard record must survive a failed migration.
	let Platform_Config =
		Shard::Configuration::Fn(&Config, Shard::FactScanShard::Platform);

	{
		let Session =
			LibraryStore::Cache::FactScan::Session::Open(&Platform_Config)
				.expect("open platform shard");

		assert_eq!(
			Session.Write(&Envelope(
				"vs/platform/common/p.ts",
				"pre-key",
				b"pre"
			)),
			Ok(true)
		);

		assert_eq!(Session.Flush(), Ok(1));
	}

	// Block the Editor shard path with a directory so the migration fails.
	let Blocked_Path = Shard::Path::Fn(&Config, Shard::FactScanShard::Editor);

	std::fs::create_dir_all(&Blocked_Path).expect("block editor shard path");

	{
		let Session = LibraryStore::Cache::FactScan::Session::Open(&Config)
			.expect("open legacy");

		assert_eq!(
			Session.Write(&Envelope(
				"vs/base/common/a.ts",
				"legacy-base",
				b"base"
			)),
			Ok(true)
		);

		assert_eq!(
			Session.Write(&Envelope(
				"vs/editor/common/b.ts",
				"legacy-editor",
				b"editor"
			)),
			Ok(true)
		);

		assert_eq!(
			Session.Write(&Envelope(
				"vs/workbench/c.ts",
				"legacy-workbench",
				b"workbench"
			)),
			Ok(true)
		);

		assert_eq!(Session.Write_Raw("legacy-raw", b"raw"), Ok(true));

		assert_eq!(Session.Flush(), Ok(4));
	}

	assert!(Shard::Migrate::Fn(&Config).is_err());

	// Rollback: legacy untouched, pre-existing Platform shard kept, newly
	// created shard databases removed, blocked Editor path still blocked.
	assert!(Legacy_Path.is_file());

	assert!(Shard::Path::Fn(&Config, Shard::FactScanShard::Platform).is_file());

	for Shard_Enum in [
		Shard::FactScanShard::Base,
		Shard::FactScanShard::Workbench,
		Shard::FactScanShard::Other,
	] {
		assert!(
			!Shard::Path::Fn(&Config, Shard_Enum).is_file(),
			"newly created shard {} rolled back",
			Shard_Enum.Name()
		);
	}

	assert!(Blocked_Path.is_dir());

	{
		let Session =
			LibraryStore::Cache::FactScan::Session::Open(&Platform_Config)
				.expect("platform shard reopens");

		assert!(Session.Read("pre-key").is_some());
	}

	// Unblock and retry: every legacy row is adopted, legacy is removed, and
	// the pre-existing Platform record stays.
	std::fs::remove_dir_all(&Blocked_Path).expect("unblock editor shard path");

	assert_eq!(Shard::Migrate::Fn(&Config), Ok(4));

	assert!(!Legacy_Path.is_file());

	assert_eq!(Shard::Migrate::Fn(&Config), Ok(0));

	let Session = Shard::Session::Open(&Config).expect("sharded opens");

	assert_eq!(Session.Count(), Ok(5));

	assert_eq!(
		Session
			.Read("vs/base/common/a.ts", "legacy-base")
			.expect("base migrated")
			.Payload,
		b"base".to_vec()
	);

	assert_eq!(
		Session
			.Read("vs/editor/common/b.ts", "legacy-editor")
			.expect("editor migrated")
			.Payload,
		b"editor".to_vec()
	);

	assert_eq!(
		Session
			.Read("vs/workbench/c.ts", "legacy-workbench")
			.expect("workbench migrated")
			.Payload,
		b"workbench".to_vec()
	);

	assert_eq!(Session.Read_Raw("", "legacy-raw"), Some(b"raw".to_vec()));

	assert_eq!(
		Session
			.Read("vs/platform/common/p.ts", "pre-key")
			.expect("pre-existing platform record kept")
			.Payload,
		b"pre".to_vec()
	);

	drop(Session);

	// Corrupt legacy database: migration errors, leaves the legacy file intact
	// and creates no shard database.
	let Corrupt_Config = Configuration(Root.join("corrupt"));

	let Corrupt_Legacy =
		LibraryStore::Cache::FactScan::Path::Fn(&Corrupt_Config);

	std::fs::create_dir_all(&Corrupt_Config.Directory)
		.expect("corrupt cache dir");

	std::fs::write(&Corrupt_Legacy, b"not a redb database")
		.expect("write corrupt legacy");

	assert!(Shard::Migrate::Fn(&Corrupt_Config).is_err());

	assert_eq!(
		std::fs::read(&Corrupt_Legacy).expect("corrupt legacy readable"),
		b"not a redb database".to_vec()
	);

	assert!(!Shard::Present::Fn(&Corrupt_Config));

	TestSupport::Scratch::Clean::Fn(&Root);
}

use std::path::PathBuf;

use Hosted::FactScan::Configuration;
use LibraryStore::Cache::FactScan::Shard;
