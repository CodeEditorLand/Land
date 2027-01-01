//! # Hosted::Test::FactScan: shared fact-scan cache primitives
//!
//! ## Contract
//!
//! - Key material is the exact NUL-separated schema/kind/version/relative/
//!   content/extras sequence; extras order and kind changes alter the key.
//! - Structured digest helpers are deterministic and match their documented
//!   material.
//! - A generic record envelope round-trips, accepts only its own identity and
//!   rejects a mismatched schema, key, version, relative path or digest.
//! - The exclusive lock is RAII, refuses a live holder, takes over a dead-PID
//!   lock immediately, keeps modification-time age as the fallback for
//!   unparseable/foreign locks and honours cancellation without touching an
//!   existing lock.
//! - Bounded parallel helpers preserve order and clamp worker counts.
//! - Scan stats render the exact diagnostic line, including the read-only
//!   advisory cache fallback flag.
//! - Cache configuration resolves the portable commit batch bounds
//!   (`Batch_Records`, `Batch_Bytes`) and the default `Struct` carries them.
//! - `Version::Fn` is the purely semantic
//!   `<Schema>|<Collector_Version>|<Codec_Version>` composition: deterministic,
//!   free of any executable size/mtime stamp, and changed by a collector or
//!   codec bump.
//! - `FactSnapshot::Manifest::Add_Table_File` and `Add_Input_File` stream a
//!   large multi-chunk table/input to the same rows and digests as the
//!   in-memory `Add_Table`/`Add_Input`, and `Verify_Tables`/`Verify_Inputs`
//!   accept them. Both verify recorded files concurrently through the shared
//!   Hosted Rayon pool (wasm sequential) and report problems in BBTreeMap key
//!   order on repeated and concurrent calls.
//!
//! ## Limits
//!
//! - Scratch directories live under the OS temp dir, never under the repo.
//! - No environment mutation, clock waits beyond one bounded lock refusal or
//!   repository artifact is used; dead-PID tests spawn one short-lived child.
//! - Typed record storage is tested in `LibraryStore` (`Test/Cache`), because
//!   Hosted cannot depend on Store.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::{path::PathBuf, sync::atomic::AtomicBool, time::Duration};

use Hosted::{
	FactScan::{Digest, Key, Lock, Parallel, Record, Stats, Version},
	Time::{Manual_Clock, System_Clock},
};

use serde::{Deserialize, Serialize};

use TestSupport::Scratch;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "Kind", content = "Value")]
enum Payload {

	Contribution(Vec<String>),

	Symbols { Enums: Vec<(String, String)>, Consts: Vec<(String, String)> },
}

/// Spawns a short-lived child, waits for it to exit and returns its now-dead
/// PID so dead-holder takeover is proven through the real OS liveness probe.
fn Dead_PID() -> u32 {

	#[cfg(windows)]
	let mut Child = std::process::Command::new("cmd")
		.args(["/C", "exit", "0"])
		.spawn()
		.expect("spawn short-lived child");

	#[cfg(not(windows))]
	let mut Child = std::process::Command::new("sh")
		.args(["-c", "exit 0"])
		.spawn()
		.expect("spawn short-lived child");

	let PID = Child.id();

	let _ = Child.wait();

	assert!(
		!Hosted::Platform::Process::Is_Alive(PID),

		"spawned child PID {PID} must be dead"
	);

	PID
}

#[test]
fn Key_Material_Is_Ordered_And_NUL_Separated() {

	let Material =
		"land.fact-cache/1\0contribution\0v1\0vs/a.ts\0abc\0kinds\0enums";

	let Expected = Hosted::Digest::Bytes::Fn(Material.as_bytes());

	assert_eq!(
		Key::Of(
			"land.fact-cache/1",

			"contribution",

			"v1",

			"vs/a.ts",

			"abc",

			&["kinds", "enums"]
		),

		Expected
	);

	assert_ne!(
		Key::Of(
			"land.fact-cache/1",

			"contribution",

			"v1",

			"vs/a.ts",

			"abc",

			&["enums", "kinds"]
		),

		Expected
	);

	assert_ne!(
		Key::Of(
			"land.fact-cache/1",

			"symbols",

			"v1",

			"vs/a.ts",

			"abc",

			&["kinds", "enums"]
		),

		Expected
	);

	assert_eq!(
		Key::Of("land.fact-cache/1", "symbols", "v1", "vs/a.ts", "abc", &[]),

		Hosted::Digest::Bytes::Fn(
			b"land.fact-cache/1\0symbols\0v1\0vs/a.ts\0abc"
		)
	);

	assert_ne!(
		Key::Of(
			"land.fact-cache/2",

			"contribution",

			"v1",

			"vs/a.ts",

			"abc",

			&["kinds", "enums"]
		),

		Expected,

		"a schema bump changes every key"
	);
}

#[test]
fn Digest_JSON_And_Pairs_Match_Their_Material() {

	let Values = vec![String::from("a"), String::from("b")];

	assert_eq!(
		Digest::JSON::Fn(&Values),

		Some(Hosted::Digest::Bytes::Fn(br#"["a","b"]"#))
	);

	let mut Table = bbtree::unsync::BBTreeMap::new();

	Table.insert(String::from("B"), String::from("two"));

	Table.insert(String::from("A"), String::from("one"));

	assert_eq!(
		Digest::Pairs::Fn(&Table),

		Hosted::Digest::Bytes::Fn(b"1:A3:one1:B3:two")
	);

	let mut Other = bbtree::unsync::BBTreeMap::new();

	Other.insert(String::from("A"), String::from("one"));

	Other.insert(String::from("B"), String::from("three"));

	assert_ne!(Digest::Pairs::Fn(&Table), Digest::Pairs::Fn(&Other));

	let Many: Vec<String> =
		(0..200).map(|Index| format!("value-{Index}")).collect();

	assert_eq!(
		Digest::JSON::Fn(&Many),

		Some(Hosted::Digest::Bytes::Fn(&serde_json::to_vec(&Many).unwrap()))
	);

	let mut Big = bbtree::unsync::BBTreeMap::new();

	let mut Material = String::new();

	for Index in 0..50 {
		let Key = format!("K{Index:03}");

		let Value = format!("V{}", "x".repeat(Index % 7));

		Material.push_str(&format!("{}:{Key}", Key.len()));

		Material.push_str(&format!("{}:{Value}", Value.len()));

		Big.insert(Key, Value);
	}

	assert_eq!(
		Digest::Pairs::Fn(&Big),

		Hosted::Digest::Bytes::Fn(Material.as_bytes())
	);
}

#[test]
fn Record_Envelope_Roundtrips_And_Rejects_Foreign_Identity() {

	let Record: Record::FactScanRecordRow<Payload> =
		Record::FactScanRecordRow::New(
			"key-1",

			"v1",

			"vs/a.ts",

			"content-sha",

			"kinds-sha",

			"enums-sha",

			Payload::Contribution(vec![String::from("row")]),
		);

	let Text = serde_json::to_string(&Record).expect("record serializes");

	assert!(Text.starts_with(
		"{\"Schema\":\"land.fact-cache/1\",\"Key\":\"key-1\",\"Version\":\"v1\",\
		 \"Relative\":\"vs/a.ts\",\"Content_SHA256\":\"content-sha\",\
		 \"Kinds_SHA256\":\"kinds-sha\",\"Enums_SHA256\":\"enums-sha\",\
		 \"Data\":{\"Kind\":\"Contribution\",\"Value\":[\"row\"]}}"
	));

	let Decoded: Record::FactScanRecordRow<Payload> =
		serde_json::from_str(&Text).expect("record decodes");

	assert!(Decoded.Matches(
		"key-1",

		"v1",

		"vs/a.ts",

		"content-sha",

		"kinds-sha",

		"enums-sha"
	));

	assert!(Decoded.Matches_Content("key-1", "v1", "vs/a.ts", "content-sha"));

	assert!(!Decoded.Matches(
		"key-2",

		"v1",

		"vs/a.ts",

		"content-sha",

		"kinds-sha",

		"enums-sha"
	));

	assert!(!Decoded.Matches(
		"key-1",

		"v2",

		"vs/a.ts",

		"content-sha",

		"kinds-sha",

		"enums-sha"
	));

	assert!(!Decoded.Matches(
		"key-1",

		"v1",

		"vs/b.ts",

		"content-sha",

		"kinds-sha",

		"enums-sha"
	));

	assert!(!Decoded.Matches(
		"key-1",

		"v1",

		"vs/a.ts",

		"other-sha",

		"kinds-sha",

		"enums-sha"
	));

	assert!(!Decoded.Matches(
		"key-1",

		"v1",

		"vs/a.ts",

		"content-sha",

		"other-kinds",

		"enums-sha"
	));

	assert!(!Decoded.Matches(
		"key-1",

		"v1",

		"vs/a.ts",

		"content-sha",

		"kinds-sha",

		"other-enums"
	));

	let Rejected: Record::FactScanRecordRow<Payload> =
		Record::FactScanRecordRow::New(
			"key-1",

			"v1",

			"vs/a.ts",

			"content-sha",

			"kinds-sha",

			"enums-sha",

			Payload::Contribution(vec![String::from("row")]),
		);

	assert!(
		Rejected
			.Into_Data(
				"key-1",

				"v1",

				"vs/a.ts",

				"content-sha",

				"kinds-sha",

				"other-enums"
			)
			.is_none()
	);

	let Accepted = Decoded
		.Into_Data(
			"key-1",

			"v1",

			"vs/a.ts",

			"content-sha",

			"kinds-sha",

			"enums-sha",
		)
		.expect("matching identity is accepted");

	assert_eq!(Accepted, Payload::Contribution(vec![String::from("row")]));

	let mut Foreign = serde_json::to_value(&Record).expect("record to value");

	Foreign["Schema"] = serde_json::json!("land.fact-cache/other");

	let Foreign: Record::FactScanRecordRow<Payload> =
		serde_json::from_value(Foreign).expect("foreign schema still decodes");

	assert!(!Foreign.Matches(
		"key-1",

		"v1",

		"vs/a.ts",

		"content-sha",

		"kinds-sha",

		"enums-sha"
	));
}

#[test]
fn Exclusive_Lock_Is_RAII_Refuses_Live_Stale_And_Cancelled() {

	let Root = Scratch::Dir::Fn("hosted-factscan", "lock");

	let Path = Root.join("cache.lock");

	let Live = Lock::Exclusive::Fn(
		&Path,

		Duration::from_millis(50),

		Duration::from_secs(3600),

		None,

		&System_Clock::New(),
	)
	.expect("first lock");

	assert!(Path.exists());

	let Held = Lock::Exclusive::Fn(
		&Path,

		Duration::from_millis(25),

		Duration::from_secs(3600),

		None,

		&System_Clock::New(),
	);

	assert!(Held.is_err());

	assert!(
		Held.err().expect("held error").contains("held by another run"),

		"refusal names the live holder"
	);

	drop(Live);

	assert!(!Path.exists(), "drop releases the lock");

	let Cancel = AtomicBool::new(true);

	let Cancelled = Lock::Exclusive::Fn(
		&Path,

		Duration::from_millis(25),

		Duration::from_secs(3600),

		Some(&Cancel),

		&System_Clock::New(),
	);

	assert!(Cancelled.is_err());

	assert!(!Path.exists());

	// A lock older than the stale threshold is taken over.
	std::fs::write(&Path, b"stale").expect("seed stale lock");

	let Taken = Lock::Exclusive::Fn(
		&Path,

		Duration::from_millis(25),

		Duration::ZERO,

		None,

		&System_Clock::New(),
	)
	.expect("stale lock is taken over");

	assert!(Path.exists());

	drop(Taken);

	assert!(!Path.exists());

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Exclusive_Lock_Refuses_Live_Holder_And_Foreign_Lock_Until_Age_Fallback() {

	let Root = Scratch::Dir::Fn("hosted-factscan", "lock-live");

	let Path = Root.join("cache.lock");

	// A lock recording a live PID is a live holder even with a fresh mtime, a
	// zero wait and a zero manual wall reading: it must not be taken over.
	let Live = format!("pid={} at=0\n", std::process::id());

	std::fs::write(&Path, &Live).expect("seed live lock");

	let Held = Lock::Exclusive::Fn(
		&Path,

		Duration::ZERO,

		Duration::from_secs(3600),

		None,

		&Manual_Clock::New(0),
	);

	assert!(Held.is_err(), "a live holder is never taken over");

	assert!(Held.err().expect("held error").contains("held by another run"));

	assert_eq!(
		std::fs::read_to_string(&Path).expect("lock text"),

		Live,

		"refusal leaves the live holder's lock untouched"
	);

	// Foreign/unparseable content and a zero PID are not dead holders: the
	// modification-time age stays the fallback.
	for Foreign in ["foreign-holder\n", "pid=0 at=0\n", "pid=abc at=0\n"] {
		std::fs::write(&Path, Foreign).expect("seed foreign lock");

		let Refused = Lock::Exclusive::Fn(
			&Path,

			Duration::ZERO,

			Duration::from_secs(3600),

			None,

			&Manual_Clock::New(0),
		);

		assert!(Refused.is_err(), "a fresh foreign lock is not taken over");

		assert_eq!(std::fs::read_to_string(&Path).expect("lock text"), Foreign);
	}

	std::fs::write(&Path, "foreign-holder\n").expect("seed foreign lock");

	let Taken = Lock::Exclusive::Fn(
		&Path,

		Duration::ZERO,

		Duration::from_secs(3600),

		None,

		&Manual_Clock::New(10_000_000_000_000_000),
	)
	.expect("mtime age fallback takes over an unparseable lock");

	assert!(
		std::fs::read_to_string(&Path)
			.expect("lock text")
			.contains(&format!("pid={}", std::process::id())),

		"the new holder records its PID"
	);

	drop(Taken);

	assert!(!Path.exists());

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Exclusive_Lock_Takes_Over_A_Dead_PID_Despite_Fresh_Mtime() {

	let Root = Scratch::Dir::Fn("hosted-factscan", "lock-dead");

	let Path = Root.join("cache.lock");

	let Dead = Dead_PID();

	std::fs::write(&Path, format!("pid={Dead} at=0\n"))
		.expect("seed dead lock");

	// The manual wall reading is before the fresh file mtime, so the age
	// fallback sees zero age and a zero wait refuses immediately. Only the
	// provably dead recorded PID makes this lock stale.
	let Taken = Lock::Exclusive::Fn(
		&Path,

		Duration::ZERO,

		Duration::from_secs(3600),

		None,

		&Manual_Clock::New(0),
	)
	.expect("dead holder lock is taken over immediately");

	let Text = std::fs::read_to_string(&Path).expect("lock text");

	assert!(
		Text.contains(&format!("pid={}", std::process::id())),

		"new holder records its PID: {Text}"
	);

	assert!(
		!Text.contains(&format!("pid={Dead} ")),

		"dead holder PID is replaced: {Text}"
	);

	drop(Taken);

	assert!(!Path.exists());

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Exclusive_Lock_Cancellation_Leaves_A_Dead_Holder_Lock_Untouched() {

	let Root = Scratch::Dir::Fn("hosted-factscan", "lock-cancel");

	let Path = Root.join("cache.lock");

	let Dead = Dead_PID();

	let Seeded = format!("pid={Dead} at=0\n");

	std::fs::write(&Path, &Seeded).expect("seed dead lock");

	let Cancel = AtomicBool::new(true);

	let Cancelled = Lock::Exclusive::Fn(
		&Path,

		Duration::ZERO,

		Duration::from_secs(3600),

		Some(&Cancel),

		&Manual_Clock::New(0),
	);

	assert!(Cancelled.is_err());

	assert!(Cancelled.err().expect("cancel error").contains("cancelled"));

	assert_eq!(
		std::fs::read_to_string(&Path).expect("lock text"),

		Seeded,

		"cancellation must not remove an existing lock, even a dead-holder one"
	);

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Manual_Clock_Drives_Lock_Wait_And_Stale_Takeover_Without_Sleeping() {

	let Root = Scratch::Dir::Fn("hosted-factscan", "manual-lock");

	let Path = Root.join("cache.lock");

	let Live = Lock::Exclusive::Fn(
		&Path,

		Duration::from_millis(50),

		Duration::from_secs(3600),

		None,

		&Manual_Clock::New(1_700_000_000_000),
	)
	.expect("first lock");

	// A zero wait is already expired on the manual clock, so the live holder is
	// refused immediately without the real 25 ms poll sleep.
	let Refused = Lock::Exclusive::Fn(
		&Path,

		Duration::ZERO,

		Duration::from_secs(3600),

		None,

		&Manual_Clock::New(1_700_000_000_000),
	);

	assert!(Refused.is_err());

	assert!(Refused.err().expect("held error").contains("held by another run"));

	drop(Live);

	// Seed an unowned lock file; its modification time is the host's, while the
	// injected wall reading is far past it.
	std::fs::write(&Path, b"stale").expect("seed stale lock");

	// The manual wall reading is far past the file's modification time, so the
	// same lock is taken over as stale without reading the host clock.
	let Future = Manual_Clock::New(10_000_000_000_000_000);

	let Taken = Lock::Exclusive::Fn(
		&Path,

		Duration::ZERO,

		Duration::from_secs(3600),

		None,

		&Future,
	)
	.expect("stale lock is taken over on manual wall time");

	let Text = std::fs::read_to_string(&Path).expect("lock text");

	assert!(
		Text.contains(&format!("at={}", Future.Wall_Seconds())),

		"lock timestamp comes from the injected clock: {Text}"
	);

	drop(Taken);

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Parallel_Helpers_Preserve_Order_And_Clamp_Workers() {

	assert_eq!(Parallel::Threads(1), 1);

	assert_eq!(Parallel::Threads(4), 4);

	assert_eq!(Parallel::Threads(1000), 64);

	assert!(Parallel::Threads(0) >= 1);

	let Items: Vec<usize> = (0..257).collect();

	let Sequential: Vec<usize> =
		Parallel::Run(1, || Items.iter().map(|Each| Each * 3).collect());

	let Many: Vec<usize> =
		Parallel::Run(4, || Items.iter().map(|Each| Each * 3).collect());

	assert_eq!(Sequential, Many);

	assert_eq!(Sequential.len(), Items.len());
}

#[test]
fn Stats_Render_The_Diagnostic_Line_And_Version_Is_Stamped() {

	let Stats = Stats::FactScanStatsRow {
		Files: 2,

		Scanned: 1,

		Skipped: 1,

		Cached: 1,

		Parsed: 1,

		Symbols_Cached: 0,

		Symbols_Parsed: 0,

		Bytes_Read: 10,

		Bytes_Cached: 5,

		Cache_Writes: 1,

		Cache_Errors: 0,

		Pruned: 0,

		Garbage_Collected: 2,

		Index_Hits: 3,

		Index_Misses: 1,

		Index_Updates: 2,

		Manifest_Writes: 1,

		Removed: 1,

		Renamed: 1,

		Cache_Enabled: true,

		Cache_Read_Only: false,

		Threads: 2,

		Read_Ms: 1,

		Symbols_Ms: 0,

		Collect_Ms: 2,

		Merge_Ms: 0,
	};

	assert_eq!(
		Stats.Line(),

		"files=2 scanned=1 skipped=1 cached=1 parsed=1 symbols_cached=0 \
		 symbols_parsed=0 bytes_read=10 bytes_cached=5 cache_writes=1 \
		 cache_errors=0 pruned=0 cache=on cache_read_only=off threads=2 \
		 read_ms=1 symbols_ms=0 \
		 collect_ms=2 merge_ms=0 index_hits=3 index_misses=1 \
		 index_updates=2 manifest_writes=1 removed=1 renamed=1 \
		 garbage_collected=2"
	);

	let Read_Only =
		Stats::FactScanStatsRow { Cache_Read_Only: true, ..Stats.clone() };

	assert!(Read_Only.Line().contains("cache_read_only=on"));

	// The version is semantic: schema, collector version and codec version.
	// Negative control: no executable size/mtime stamp (which used to contain
	// `:`) and no package version is embedded, so rebuilding a producer with
	// unchanged extraction semantics keeps every key valid.
	let Stamped = Version::Fn("collector/2", "codec/1");

	assert_eq!(Stamped, "land.fact-cache/1|collector/2|codec/1");

	assert_eq!(Stamped, Version::Fn("collector/2", "codec/1"));

	assert_eq!(Stamped.split('|').count(), 3);

	assert!(Stamped.starts_with(&format!("{}|", Hosted::FactScan::Schema)));

	assert!(
		!Stamped.contains(':'),

		"the semantic version must not embed an executable size:mtime stamp: {Stamped}"
	);

	// Positive controls: a collector or codec bump changes the version.
	assert_ne!(Stamped, Version::Fn("collector/3", "codec/1"));

	assert_ne!(Stamped, Version::Fn("collector/2", "codec/2"));
}

#[test]
fn Configuration_Resolve_Reads_Gate_And_Overrides() {

	use Hosted::FactScan::Configuration::{
		Default_Batch_Bytes,
		Default_Batch_Records,
		Default_Max_Bytes,
		Directory_Env,
		Gate_Env,
		Max_Bytes_Env,
		Resolve,
		Threads_Env,
	};

	static Env: std::sync::Mutex<()> = std::sync::Mutex::new(());

	let _Guard = Env.lock().unwrap_or_else(|Each| Each.into_inner());

	let Fallback = PathBuf::from("fallback-fact-cache");

	let Names = [
		Gate_Env,

		Directory_Env,

		Max_Bytes_Env,

		Threads_Env,

		"CARGO_TARGET_DIR",
	];

	let Saved: Vec<Option<std::ffi::OsString>> =
		Names.iter().map(|Name| std::env::var_os(Name)).collect();

	for Name in Names {
		// SAFETY: this test serializes the only access to these variables in
		// this test binary and restores every value before returning.
		unsafe {
			std::env::remove_var(Name);
		}
	}

	let Defaults = Resolve::Fn(&Fallback, "v1");

	assert!(Defaults.Enabled, "the per-file cache is on by default");

	assert_eq!(Defaults.Directory, Fallback);

	assert_eq!(Defaults.Max_Bytes, Default_Max_Bytes);

	assert_eq!(Defaults.Batch_Records, Default_Batch_Records);

	assert_eq!(Defaults.Batch_Bytes, Default_Batch_Bytes);

	assert_eq!(Defaults.Version, "v1");

	assert_eq!(Defaults.Threads, 0);

	let Fallback_Struct =
		Hosted::FactScan::Configuration::FactScanConfigurationRow::default();

	assert_eq!(Fallback_Struct.Batch_Records, Default_Batch_Records);

	assert_eq!(Fallback_Struct.Batch_Bytes, Default_Batch_Bytes);

	// SAFETY: see above.
	unsafe {
		std::env::set_var(Gate_Env, "off");
	}

	assert!(
		!Resolve::Fn(&Fallback, "v1-off").Enabled,

		"an explicit false value disables the cache"
	);

	// SAFETY: see above.
	unsafe {
		std::env::set_var(Gate_Env, " Enabled ");

		std::env::set_var(Directory_Env, "custom");

		std::env::set_var(Max_Bytes_Env, "1234");

		std::env::set_var(Threads_Env, "999");
	}

	let Override = Resolve::Fn(&Fallback, "v2");

	assert!(Override.Enabled);

	assert_eq!(Override.Directory, PathBuf::from("custom"));

	assert_eq!(Override.Max_Bytes, 1234);

	assert_eq!(Override.Batch_Records, Default_Batch_Records);

	assert_eq!(Override.Batch_Bytes, Default_Batch_Bytes);

	assert_eq!(Override.Version, "v2");

	assert_eq!(Override.Threads, 64);

	// SAFETY: see above.
	unsafe {
		std::env::set_var(Threads_Env, "invalid");

		std::env::set_var(Max_Bytes_Env, "invalid");

		std::env::remove_var(Directory_Env);

		std::env::set_var("CARGO_TARGET_DIR", "target-root");
	}

	let Target = Resolve::Fn(&Fallback, "v3");

	assert_eq!(
		Target.Directory,

		PathBuf::from("target-root").join("fact-cache")
	);

	assert_eq!(Target.Max_Bytes, Default_Max_Bytes);

	assert_eq!(Target.Threads, 0);

	for (Name, Value) in Names.iter().zip(Saved) {
		// SAFETY: restore the exact value this test observed.
		unsafe {
			match Value {
				Some(Value) => std::env::set_var(*Name, Value),

				None => std::env::remove_var(*Name),
			}
		}
	}
}

#[test]
fn FactSnapshot_Streams_Large_Table_And_Input_Files() {

	use Hosted::FactSnapshot::Manifest;

	let Dir = Scratch::Dir::Fn("hosted-factsnapshot", "stream");

	let Table_Bytes: Vec<u8> =
		(0..(3 * 64 * 1024 + 123)).map(|Index| (Index % 251) as u8).collect();

	let Input_Bytes: Vec<u8> =
		(0..(2 * 64 * 1024 + 17)).map(|Index| (Index % 241) as u8).collect();

	let Table = Dir.join("table.json");

	let Input = Dir.join("input.bin");

	std::fs::write(&Table, &Table_Bytes).expect("table");

	std::fs::write(&Input, &Input_Bytes).expect("input");

	let mut Manifest = Manifest::New("Test", "1");

	Manifest.Add_Table_File("table.json", 1, &Table).expect("stream table");

	Manifest.Add_Input_File("input.bin", &Input).expect("stream input");

	let Expected_Table = Hosted::Digest::Bytes::Fn(&Table_Bytes);

	let Expected_Input = Hosted::Digest::Bytes::Fn(&Input_Bytes);

	let Table_Row =
		Manifest.Tables.get(&String::from("table.json")).expect("table row");

	assert_eq!(Table_Row.Rows, 1);

	assert_eq!(Table_Row.SHA256, Expected_Table);

	assert_eq!(
		Manifest.Inputs.get(&String::from("input.bin")).map(String::as_str),

		Some(Expected_Input.as_str())
	);

	let mut Memory = Manifest::New("Test", "1");

	Memory.Add_Table("table.json", 1, &Table_Bytes);

	Memory.Add_Input("input.bin", &Input_Bytes);

	assert_eq!(Memory, Manifest);

	let (Problems, Checked) = Manifest.Verify_Tables(&Dir);

	assert!(Problems.is_empty(), "tables current: {Problems:?}");

	assert_eq!(Checked, 1);

	assert!(Manifest.Verify_Inputs(&Dir).is_empty());

	assert!(
		Manifest
			.Add_Table_File("absent.json", 0, &Dir.join("absent.json"))
			.is_err()
	);

	let _ = std::fs::remove_dir_all(&Dir);
}

#[test]
fn FactSnapshot_Parallel_Table_And_Input_Verification_Is_Ordered_And_Repeats() {

	use Hosted::FactSnapshot::Manifest;

	let Dir = Scratch::Dir::Fn("hosted-factsnapshot", "parallel");

	let Root = Dir.join("root");

	std::fs::create_dir_all(&Root).expect("root");

	let Tables = ["alpha.json", "beta.json", "gamma.json"];

	for Name in Tables {
		std::fs::write(Dir.join(Name), format!("[{{\"Name\":\"{Name}\"}}]\n"))
			.expect("table");
	}

	let Inputs = ["first.bin", "second.bin", "third.bin"];

	for Name in Inputs {
		std::fs::write(Root.join(Name), format!("input:{Name}"))
			.expect("input");
	}

	let mut Manifest = Manifest::New("Test", "1");

	for Name in Tables {
		Manifest
			.Add_Table_File(Name, 1, &Dir.join(Name))
			.expect("stream table");
	}

	for Name in Inputs {
		Manifest.Add_Input_File(Name, &Root.join(Name)).expect("stream input");
	}

	let (Problems, Checked) = Manifest.Verify_Tables(&Dir);

	assert!(Problems.is_empty(), "current tables: {Problems:?}");

	assert_eq!(Checked, Tables.len());

	assert!(Manifest.Verify_Inputs(&Root).is_empty());

	// Drift one table digest, remove one table, drift one input and remove one
	// input; the problems must come back in BBTreeMap key order both on
	// repeated calls and under concurrent callers.
	std::fs::write(Dir.join("alpha.json"), b"[{\"Name\":\"drifted\"}]\n")
		.expect("drift table");

	std::fs::remove_file(Dir.join("gamma.json")).expect("remove table");

	std::fs::write(Root.join("first.bin"), b"changed").expect("drift input");

	std::fs::remove_file(Root.join("third.bin")).expect("remove input");

	let Sequential = Manifest.Verify_Tables(&Dir);

	let Input_Problems = Manifest.Verify_Inputs(&Root);

	assert_eq!(Sequential.1, Tables.len());

	let Codes: Vec<&str> =
		Sequential.0.iter().map(|Each| Each.Code.as_str()).collect();

	assert_eq!(Codes, vec!["table-digest", "table-missing"]);

	assert!(
		Sequential.0[0].Detail.starts_with("alpha.json:")
			&& Sequential.0[1].Detail.starts_with("gamma.json:"),

		"table problems keep BBTreeMap key order: {:?}",

		Sequential.0
	);

	let Input_Codes: Vec<&str> =
		Input_Problems.iter().map(|Each| Each.Code.as_str()).collect();

	assert_eq!(Input_Codes, vec!["input-digest", "input-missing"]);

	assert!(
		Input_Problems[0].Detail.starts_with("first.bin:")
			&& Input_Problems[1].Detail.starts_with("third.bin:"),

		"input problems keep BBTreeMap key order: {:?}",

		Input_Problems
	);

	let Handles: Vec<_> = (0..4)
		.map(|_| {
			let Manifest = Manifest.clone();

			let Dir = Dir.clone();

			let Root = Root.clone();

			std::thread::spawn(move || {
				(Manifest.Verify_Tables(&Dir), Manifest.Verify_Inputs(&Root))
			})
		})
		.collect();

	for Handle in Handles {
		let (Tables, Inputs) = Handle.join().expect("verify worker");

		assert_eq!(
			Tables, Sequential,

			"concurrent table verification equals the sequential pass"
		);

		assert_eq!(
			Inputs, Input_Problems,

			"concurrent input verification equals the sequential pass"
		);
	}

	let _ = std::fs::remove_dir_all(&Dir);
}
