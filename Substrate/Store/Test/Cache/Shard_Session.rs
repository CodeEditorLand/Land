//! # LibraryStore::Test::Cache::Shard_Session: source-group sharded fact-scan cache
//!
//! ## Contract
//!
//! - `Shard::Of::Relative` maps `vs/<group>/...` and `extensions/...` paths to
//!   their closed source-group shard and unknown/empty paths to `Other`;
//!   `Shard::All::Fn` returns every shard in fixed order and `Shard::Path::Fn`
//!   is `<Directory>/<shard>/records.redb`.
//! - Writing the same records through the sharded session and through the
//!   single-database session produces equal counts, keys, stored record bytes
//!   and decoded envelopes; reads route by `(Relative, Key)` and writes by
//!   `Record.Relative`.
//! - A legacy `<Directory>/records.redb` migrates into its shards without
//!   recomputation (decodable records by `Relative`, undecodable/foreign rows
//!   into `Other`), removes the legacy file, is idempotent on rerun and leaves
//!   an absent legacy untouched.
//! - Per-shard advisory fallback keeps a shard with a held writer readable and
//!   read-only while other shards stay writable; holding every shard makes
//!   `Is_Writable` false, writes no-ops, prune zero and clear an error.
//! - `Prune_Each` evicts stale generations per shard and enforces a proportional
//!   budget whose total retained bytes stay at most `Max_Bytes`; `Compact::Fn`
//!   compacts only shards with removals/bloat, leaving other shard files and
//!   reports untouched.
//! - Parallel workers writing distinct shards through one shared session
//!   commit and read back every record.
//!
//! ## Limits
//!
//! - Scratch directories only; metrics assertions use per-path scheduler
//!   reports, never global counter totals.

const Version:&str = "store-factscan-test/1";

fn Configuration(Directory:PathBuf) -> Configuration::FactScanConfigurationRow {

	Configuration::FactScanConfigurationRow {
		Enabled:true,

		Directory,

		Max_Bytes:0,

		Batch_Records:1_000,

		Batch_Bytes:0,

		Version:String::from(Version),

		Threads:0,
	}
}

fn Envelope(
	Relative:&str,

	Key:&str,

	Version:&str,

	Payload:&[u8],
) -> LibraryStore::Cache::FactScan::Record::Envelope {

	LibraryStore::Cache::FactScan::Record::Envelope {
		Schema:Hosted::FactScan::Schema.to_string(),

		Key:Key.to_string(),

		Version:Version.to_string(),

		Relative:Relative.to_string(),

		Content_SHA256:String::from("content-sha"),

		Kinds_SHA256:String::new(),

		Enums_SHA256:String::new(),

		Payload:Payload.to_vec(),
	}
}

#[test]
fn Routing_And_Single_Cache_Equivalence() {

	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "shard-routing");

	let Sharded_Config = Configuration(Root.join("sharded"));

	let Single_Config = Configuration(Root.join("single"));

	assert_eq!(
		Shard::All::Fn().len(),

		8,

		"every source group has one shard"
	);

	let Cases = [
		("src/vs/base/common/a.ts", Shard::FactScanShard::Base),

		("src/vs/editor/common/b.ts", Shard::FactScanShard::Editor),

		("src/vs/platform/c.ts", Shard::FactScanShard::Platform),

		("src/vs/workbench/d.ts", Shard::FactScanShard::Workbench),

		("extensions/x/e.ts", Shard::FactScanShard::Extensions),

		("src/vs/server/f.ts", Shard::FactScanShard::Server),

		("src/vs/code/g.ts", Shard::FactScanShard::Code),

		("vs/product/h.ts", Shard::FactScanShard::Other),

		("", Shard::FactScanShard::Other),
	];

	for (Relative, Expected) in Cases {
		assert_eq!(
			Shard::Of::Relative(Relative),

			Expected,

			"relative {Relative}"
		);
	}

	let Records:Vec<(&str, &str, &[u8])> = vec![
		("src/vs/base/common/a.ts", "base-key", b"base"),

		("src/vs/editor/common/b.ts", "editor-key", b"editor"),

		("src/vs/platform/c.ts", "platform-key", b"platform"),

		("src/vs/workbench/d.ts", "workbench-key", b"workbench"),

		("extensions/x/e.ts", "extensions-key", b"extensions"),

		("src/vs/server/f.ts", "server-key", b"server"),

		("src/vs/code/g.ts", "code-key", b"code"),

		("vs/product/h.ts", "other-key", b"other"),

		("", "manifest-key", b"manifest"),
	];

	let Sharded = Shard::Session::Open(&Sharded_Config).expect("sharded opens");

	let Single = LibraryStore::Cache::FactScan::Session::Open(&Single_Config)
		.expect("single opens");

	for (Relative, Key, Payload) in &Records {
		let Relative = *Relative;

		let Key = *Key;

		let Payload = *Payload;

		let Record = Envelope(Relative, Key, Version, Payload);

		assert_eq!(Sharded.Write(&Record), Ok(true));

		assert_eq!(Single.Write(&Record), Ok(true));
	}

	assert_eq!(Sharded.Flush(), Ok(Records.len()));

	assert_eq!(Single.Flush(), Ok(Records.len()));

	for Each_Shard in Shard::All::Fn() {
		assert!(
			Shard::Path::Fn(&Sharded_Config, Each_Shard).is_file(),

			"shard {} database exists",

			Each_Shard.Name()
		);
	}

	assert_eq!(Sharded.Count(), Single.Count());

	assert_eq!(Sharded.Count(), Ok(Records.len()));

	assert_eq!(Sharded.Keys(), Single.Keys());

	for (Relative, Key, Payload) in &Records {
		let Relative = *Relative;

		let Key = *Key;

		let Payload = *Payload;

		let From_Shard = Sharded
			.Read(Relative, Key)
			.expect("shard record decodes");

		let From_Single = Single.Read(Key).expect("single record decodes");

		assert_eq!(From_Shard.Key, Key);

		assert_eq!(From_Shard.Relative, Relative);

		assert_eq!(From_Shard.Payload, Payload);

		assert_eq!(From_Single.Relative, Relative);

		assert_eq!(From_Single.Payload, Payload);

		assert_eq!(
			Sharded.Read_Raw(Relative, Key),

			Single.Read_Raw(Key),

			"stored bytes match for {Key}"
		);
	}

	assert_eq!(
		Sharded.Remove("src/vs/base/common/a.ts", "base-key"),

		Ok(true)
	);

	assert_eq!(Single.Remove("base-key"), Ok(true));

	assert_eq!(Sharded.Flush(), Ok(1));

	assert_eq!(Single.Flush(), Ok(1));

	assert_eq!(Sharded.Count(), Ok(Records.len() - 1));

	assert_eq!(Sharded.Keys(), Single.Keys());

	drop(Sharded);

	drop(Single);

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn Migration_Idempotent_And_Legacy_Adopted() {

	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "shard-migrate");

	let Config = Configuration(Root.join("cache"));

	let Legacy_Path = LibraryStore::Cache::FactScan::Path::Fn(&Config);

	let Seed = || {
		let Session = LibraryStore::Cache::FactScan::Session::Open(&Config)
			.expect("legacy opens");

		assert_eq!(
			Session.Write(&Envelope(
				"src/vs/base/common/a.ts",

				"legacy-base",

				Version,

				b"base"
			)),

			Ok(true)
		);

		assert_eq!(
			Session.Write(&Envelope(
				"src/vs/workbench/b.ts",

				"legacy-workbench",

				Version,

				b"workbench"
			)),

			Ok(true)
		);

		assert_eq!(
			Session.Write(&Envelope(
				"",

				"legacy-manifest",

				Version,

				b"manifest"
			)),

			Ok(true)
		);

		assert_eq!(
			Session.Write_Raw("legacy-raw", b"not-a-record"),

			Ok(true)
		);

		assert_eq!(
			Session.Write_Raw("legacy-foreign", &[b'x'; 64]),

			Ok(true)
		);

		assert_eq!(Session.Flush(), Ok(5));
	};

	Seed();

	assert!(Legacy_Path.is_file());

	assert_eq!(Shard::Migrate::Fn(&Config), Ok(5));

	assert!(!Legacy_Path.is_file());

	assert!(Shard::Present::Fn(&Config));

	let Sharded = Shard::Session::Open(&Config).expect("sharded opens");

	assert_eq!(Sharded.Count(), Ok(5));

	assert_eq!(
		Sharded
			.Read("src/vs/base/common/a.ts", "legacy-base")
			.expect("base migrated")
			.Payload,

		b"base".to_vec()
	);

	assert_eq!(
		Sharded
			.Read("src/vs/workbench/b.ts", "legacy-workbench")
			.expect("workbench migrated")
			.Payload,

		b"workbench".to_vec()
	);

	assert_eq!(
		Sharded
			.Read("", "legacy-manifest")
			.expect("manifest migrated")
			.Payload,

		b"manifest".to_vec()
	);

	assert_eq!(
		Sharded.Read_Raw("", "legacy-raw"),

		Some(b"not-a-record".to_vec())
	);

	assert_eq!(
		Sharded.Read_Raw("", "legacy-foreign"),

		Some(vec![b'x'; 64])
	);

	drop(Sharded);

	assert_eq!(Shard::Migrate::Fn(&Config), Ok(0));

	// Idempotent re-adoption: identical records are a no-op in the shards.
	Seed();

	assert_eq!(Shard::Migrate::Fn(&Config), Ok(5));

	assert!(!Legacy_Path.is_file());

	let Again = Shard::Session::Open(&Config).expect("reopens");

	assert_eq!(Again.Count(), Ok(5));

	drop(Again);

	let Missing = Configuration(Root.join("missing"));

	assert_eq!(Shard::Migrate::Fn(&Missing), Ok(0));

	assert!(!Missing.Directory.exists());

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn Advisory_Read_Only_Per_Shard() {

	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "shard-advisory");

	let Config = Configuration(Root.join("cache"));

	{
		let Session = Shard::Session::Open(&Config).expect("opens");

		assert_eq!(
			Session.Write(&Envelope(
				"src/vs/base/common/a.ts",

				"base-key",

				Version,

				b"base"
			)),

			Ok(true)
		);

		assert_eq!(
			Session.Write(&Envelope(
				"src/vs/editor/common/b.ts",

				"editor-key",

				Version,

				b"editor"
			)),

			Ok(true)
		);

		assert_eq!(Session.Flush(), Ok(2));
	};

	let Held = LibraryStore::Cache::FactScan::Session::Open(
		&Shard::Configuration::Fn(&Config, Shard::FactScanShard::Base),
	)
	.expect("hold base writer");

	let Advisory = Shard::Session::Open_Advisory(&Config).expect("advisory opens");

	assert!(Advisory.Is_Writable(), "other shards stay writable");

	assert!(
		Advisory
			.Read("src/vs/base/common/a.ts", "base-key")
			.is_some(),

		"contended shard stays readable"
	);

	assert_eq!(
		Advisory.Write(&Envelope(
			"src/vs/base/common/c.ts",

			"base-new",

			Version,

			b"blocked"
		)),

		Ok(false),

		"contended shard is read-only"
	);

	assert_eq!(
		Advisory.Write(&Envelope(
			"src/vs/editor/common/c.ts",

			"editor-new",

			Version,

			b"written"
		)),

		Ok(true)
	);

	assert_eq!(Advisory.Flush(), Ok(1));

	drop(Advisory);

	drop(Held);

	let Held_All:Vec<_> = Shard::All::Fn()
		.into_iter()
		.map(|Each_Shard| {
			LibraryStore::Cache::FactScan::Session::Open(
				&Shard::Configuration::Fn(&Config, Each_Shard),
			)
			.expect("hold every shard");
		})
		.collect();

	let Read_Only = Shard::Session::Open_Advisory(&Config).expect("all read-only");

	assert!(!Read_Only.Is_Writable());

	assert!(
		Read_Only
			.Read("src/vs/base/common/a.ts", "base-key")
			.is_some()
	);

	assert!(
		Read_Only
			.Read("src/vs/editor/common/c.ts", "editor-new")
			.is_some()
	);

	assert_eq!(
		Read_Only.Write(&Envelope(
			"src/vs/base/common/d.ts",

			"base-more",

			Version,

			b"blocked"
		)),

		Ok(false)
	);

	assert_eq!(Read_Only.Flush(), Ok(0));

	assert_eq!(
		Read_Only.Prune(1024, &Hosted::Time::Manual_Clock::New(1_700_000_000_000)),

		Ok(0)
	);

	assert!(Read_Only.Clear().is_err());

	drop(Read_Only);

	drop(Held_All);

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn Per_Shard_Prune_And_Compaction() {

	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "shard-compact");

	let mut Config = Configuration(Root.join("cache"));

	Config.Max_Bytes = 10 * 1024 * 1024;

	let Clock = Hosted::Time::Manual_Clock::New(1_700_000_000_000);

	{
		let Session = Shard::Session::Open(&Config).expect("opens");

		for Index in 0..40 {
			let Record = Envelope(
				&format!("src/vs/base/common/f{Index:02}.ts"),

				&format!("base-{Index:02}"),

				"old-version",

				&vec![b'x'; 64 * 1024],
			);

			assert_eq!(Session.Write(&Record), Ok(true));
		}

		for Index in 0..2 {
			let Record = Envelope(
				&format!("src/vs/editor/common/e{Index}.ts"),

				&format!("editor-{Index}"),

				Version,

				&vec![b'y'; 32],
			);

			assert_eq!(Session.Write(&Record), Ok(true));
		}

		assert_eq!(Session.Flush(), Ok(42));
	}

	let Base_Path = Shard::Path::Fn(&Config, Shard::FactScanShard::Base);

	let Editor_Path = Shard::Path::Fn(&Config, Shard::FactScanShard::Editor);

	let Base_Before = std::fs::metadata(&Base_Path).expect("base file").len();

	let Editor_Before =
		std::fs::metadata(&Editor_Path).expect("editor file").len();

	let Removed = {
		let Session = Shard::Session::Open(&Config).expect("reopens");

		let Removed = Session
			.Prune_Each(Config.Max_Bytes, &Clock)
			.expect("prunes");

		assert_eq!(Removed.get(&Shard::FactScanShard::Base).copied(), Some(40));

		assert_eq!(Removed.get(&Shard::FactScanShard::Editor).copied(), Some(0));

		assert_eq!(Session.Count(), Ok(2));

		Removed
	};

	let Mutated:BBTreeSet<Shard::FactScanShard> = Removed
		.iter()
		.filter(|(_, Count)| **Count > 0)
		.map(|(Shard, _)| *Shard)
		.collect();

	assert_eq!(Shard::Compact::Fn(&Config, &Mutated), Ok(1));

	let Report = Shard::Report::Fn(&Config, Shard::FactScanShard::Base)
		.expect("base scheduler outcome");

	assert!(Report.Compacted);

	assert_eq!(
		Report.Reason,

		LibraryStore::Derived::Compact::Decision::Reason::Compacted
	);

	assert!(Report.Reclaimed_Bytes > 0);

	assert!(Shard::Report::Fn(&Config, Shard::FactScanShard::Editor).is_none());

	let Base_After = std::fs::metadata(&Base_Path).expect("base file").len();

	assert!(Base_After < Base_Before);

	assert_eq!(
		std::fs::metadata(&Editor_Path).expect("editor file").len(),

		Editor_Before
	);

	{
		let Session = Shard::Session::Open(&Config).expect("reopens");

		assert_eq!(Session.Count(), Ok(2));

		assert!(Session
			.Read("src/vs/editor/common/e0.ts", "editor-0")
			.is_some());
	}

	// Proportional per-shard budget keeps total record bytes bounded.
	let mut Budget_Config = Configuration(Root.join("budget"));

	Budget_Config.Max_Bytes = 700 * 1024;

	{
		let Session = Shard::Session::Open(&Budget_Config).expect("budget opens");

		for Index in 0..20 {
			assert_eq!(
				Session.Write(&Envelope(
					&format!("src/vs/base/common/b{Index:02}.ts"),

					&format!("budget-base-{Index:02}"),

					Version,

					&vec![b'z'; 64 * 1024],
				)),

				Ok(true)
			);
		}

		for Index in 0..2 {
			assert_eq!(
				Session.Write(&Envelope(
					&format!("src/vs/editor/common/b{Index}.ts"),

					&format!("budget-editor-{Index}"),

					Version,

					&vec![b'z'; 32],
				)),

				Ok(true)
			);
		}

		assert_eq!(Session.Flush(), Ok(22));

		let Removed = Session
			.Prune_Each(Budget_Config.Max_Bytes, &Clock)
			.expect("budget prunes");

		assert!(Removed.values().copied().sum::<usize>() > 0);

		let Bytes = Session.Record_Bytes_Each().expect("shard bytes");

		let Total:u64 = Bytes.values().copied().sum();

		assert!(
			Total <= Budget_Config.Max_Bytes,

			"retained {Total} exceeds {}",

			Budget_Config.Max_Bytes
		);
	}

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn Parallel_Workers_Write_Distinct_Shards() {

	let Root = TestSupport::Scratch::Dir::Fn("store-factscan", "shard-parallel");

	let Config = Configuration(Root.join("cache"));

	let Session = Shard::Session::Open(&Config).expect("opens");

	let Groups = [
		(Shard::FactScanShard::Base, "base"),

		(Shard::FactScanShard::Editor, "editor"),

		(Shard::FactScanShard::Platform, "platform"),

		(Shard::FactScanShard::Workbench, "workbench"),
	];

	std::thread::scope(|Scope| {
		for (Shard, Group) in Groups {
			let Session = &Session;

			Scope.spawn(move || {
				for Index in 0..16 {
					let Relative = format!("src/vs/{Group}/common/p{Index:02}.ts");

					let Key = format!("{Group}-{Index:02}");

					let Record = Envelope(
						&Relative,

						&Key,

						Version,

						&vec![b'p'; 128],
					);

					assert_eq!(Session.Write(&Record), Ok(true));
				}
			});
		}
	});

	assert_eq!(Session.Flush(), Ok(64));

	assert_eq!(Session.Count(), Ok(64));

	for (Each_Shard, Group) in Groups {
		assert!(Shard::Path::Fn(&Config, Each_Shard).is_file());

		for Index in 0..16 {
			let Relative = format!("src/vs/{Group}/common/p{Index:02}.ts");

			let Key = format!("{Group}-{Index:02}");

			assert!(
				Session.Read(&Relative, &Key).is_some(),

				"{Key} reads back"
			);
		}
	}

	drop(Session);

	TestSupport::Scratch::Clean::Fn(&Root);
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeSet;

use Hosted::FactScan::Configuration;

use LibraryStore::Cache::FactScan::Shard;
