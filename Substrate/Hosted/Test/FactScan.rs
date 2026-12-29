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
//! - The record store writes atomically, reuses identical bytes, heals a
//!   corrupt record, reads a miss for missing/corrupt/foreign data, prunes to
//!   its byte budget and clears every record without touching files outside its
//!   configured directory.
//! - The exclusive lock is RAII, refuses a live holder, takes over a dead-PID
//!   lock immediately, keeps modification-time age as the fallback for
//!   unparseable/foreign locks and honours cancellation without touching an
//!   existing lock.
//! - Bounded parallel helpers preserve order and clamp worker counts.
//! - Scan stats render the exact diagnostic line.
//!
//! ## Limits
//!
//! - Scratch directories live under the OS temp dir, never under the repo.
//! - No environment mutation, clock waits beyond one bounded lock refusal or
//!   repository artifact is used; dead-PID tests spawn one short-lived child.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::{path::PathBuf, sync::atomic::AtomicBool, time::Duration};

use Hosted::{
	FactScan::{
		Configuration,
		Digest,
		Key,
		Lock,
		Parallel,
		Record,
		Stats,
		Store,
		Version,
	},
	Time::{Manual_Clock, System_Clock},
};
use serde::{Deserialize, Serialize};
use TestSupport::Scratch;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "Kind", content = "Value")]
enum Payload {
	Contribution(Vec<String>),

	Symbols { Enums:Vec<(String, String)>, Consts:Vec<(String, String)> },
}

fn configuration(Directory:PathBuf) -> Configuration::Struct {
	Configuration::Struct {
		Enabled:true,

		Directory,

		Max_Bytes:0,

		Version:String::from("hosted-factscan-test/1"),

		Threads:0,
	}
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
}

#[test]
fn Record_Envelope_Roundtrips_And_Rejects_Foreign_Identity() {
	let Record:Record::Struct<Payload> = Record::Struct::New(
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

	let Decoded:Record::Struct<Payload> =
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

	let Rejected:Record::Struct<Payload> = Record::Struct::New(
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

	let Foreign:Record::Struct<Payload> =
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
fn Store_Writes_Reads_Heals_Prunes_And_Clears() {
	let Root = Scratch::Dir::Fn("hosted-factscan", "store");

	let Cache = Root.join("cache");

	let Configuration = configuration(Cache.clone());

	let Key = String::from("abcdef0123456789");

	let Path = Store::Path::Fn(&Configuration, &Key);

	assert_eq!(
		Path,
		Cache.join("records").join("ab").join(format!("{Key}.json"))
	);

	let Record:Record::Struct<Payload> = Record::Struct::New(
		&Key,
		&Configuration.Version,
		"vs/a.ts",
		"content-sha",
		"kinds-sha",
		"enums-sha",
		Payload::Symbols {
			Enums:vec![(String::from("A"), String::from("a"))],
			Consts:vec![(String::from("B"), String::from("b"))],
		},
	);

	assert_eq!(Store::Write::Fn(&Configuration, &Record), Ok(true));

	assert_eq!(Store::Write::Fn(&Configuration, &Record), Ok(false));

	let Loaded:Record::Struct<Payload> =
		Store::Read::Fn(&Configuration, &Key).expect("record reads back");

	assert_eq!(Loaded.Data, Record.Data);

	assert!(Loaded.Matches(
		&Key,
		&Configuration.Version,
		"vs/a.ts",
		"content-sha",
		"kinds-sha",
		"enums-sha"
	));

	// A corrupt record is a miss and is healed by the next write.
	std::fs::write(&Path, b"{\"Schema\":").expect("corrupt record");

	assert!(Store::Read::Fn::<Payload>(&Configuration, &Key).is_none());

	assert_eq!(Store::Write::Fn(&Configuration, &Record), Ok(true));

	assert!(Store::Read::Fn::<Payload>(&Configuration, &Key).is_some());

	// A foreign schema is a miss even when the JSON decodes.
	let mut Foreign = serde_json::to_value(&Record).expect("record to value");

	Foreign["Schema"] = serde_json::json!("land.fact-cache/foreign");

	std::fs::write(&Path, serde_json::to_vec(&Foreign).expect("foreign bytes"))
		.expect("write foreign record");

	assert!(Store::Read::Fn::<Payload>(&Configuration, &Key).is_none());

	assert_eq!(Store::Write::Fn(&Configuration, &Record), Ok(true));

	// No temporary sibling remains after writes.
	let Records = Cache.join("records");

	let Temps:Vec<PathBuf> = std::fs::read_dir(&Records)
		.expect("records directory")
		.flatten()
		.flat_map(|Entry| -> Vec<PathBuf> {
			std::fs::read_dir(Entry.path())
				.map(|Each| Each.flatten().map(|One| One.path()).collect())
				.unwrap_or_default()
		})
		.filter(|Each| {
			Each.extension().and_then(|Each| Each.to_str()) == Some("tmp")
		})
		.collect();

	assert!(Temps.is_empty(), "no temporary record is left behind");

	// A fresh temporary file is kept by prune; records over budget are removed.
	let Fresh_Temp = Records.join("zz").join("fresh.tmp");

	std::fs::create_dir_all(Fresh_Temp.parent().expect("temp parent"))
		.expect("temp shard");

	std::fs::write(&Fresh_Temp, b"partial").expect("fresh temp");

	let Second:Record::Struct<Payload> = Record::Struct::New(
		"fedcba9876543210",
		&Configuration.Version,
		"vs/b.ts",
		"content-sha-b",
		"kinds-sha",
		"enums-sha",
		Payload::Contribution(vec![String::from("row")]),
	);

	assert_eq!(Store::Write::Fn(&Configuration, &Second), Ok(true));

	let mut Budget = Configuration.clone();

	Budget.Max_Bytes = 1;

	let Clock = Manual_Clock::New(1_700_000_000_000);

	assert_eq!(Store::Prune::Fn(&Budget, &Clock), Ok(2));

	assert!(Store::Read::Fn::<Payload>(&Configuration, &Key).is_none());

	assert!(Store::Read::Fn::<Payload>(&Configuration, &Second.Key).is_none());

	assert!(Fresh_Temp.exists(), "a fresh temporary file is not pruned");

	assert!(
		!Cache.join(Hosted::FactScan::Lock_File).exists(),
		"prune releases its lock"
	);

	// Clear removes records and temporaries alike under its lock.
	assert_eq!(Store::Write::Fn(&Configuration, &Record), Ok(true));

	assert_eq!(Store::Clear::Fn(&Configuration, &Clock), Ok(2));

	assert!(Store::Read::Fn::<Payload>(&Configuration, &Key).is_none());

	assert!(!Fresh_Temp.exists());

	assert!(
		!Cache.join(Hosted::FactScan::Lock_File).exists(),
		"clear releases its lock"
	);

	// A missing records directory creates nothing and removes nothing.
	let Missing = configuration(Root.join("missing"));

	assert_eq!(Store::Prune::Fn(&Missing, &Clock), Ok(0));

	assert_eq!(Store::Clear::Fn(&Missing, &Clock), Ok(0));

	assert!(!Missing.Directory.exists());

	Scratch::Clean::Fn(&Root);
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

		assert_eq!(
			std::fs::read_to_string(&Path).expect("lock text"),
			Foreign
		);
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

	std::fs::write(&Path, format!("pid={Dead} at=0\n")).expect("seed dead lock");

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

	let Items:Vec<usize> = (0..257).collect();

	let Sequential:Vec<usize> =
		Parallel::Run(1, || Items.iter().map(|Each| Each * 3).collect());

	let Many:Vec<usize> =
		Parallel::Run(4, || Items.iter().map(|Each| Each * 3).collect());

	assert_eq!(Sequential, Many);

	assert_eq!(Sequential.len(), Items.len());
}

#[test]
fn Stats_Render_The_Diagnostic_Line_And_Version_Is_Stamped() {
	let Stats = Stats::Struct {
		Files:2,

		Scanned:1,

		Skipped:1,

		Cached:1,

		Parsed:1,

		Symbols_Cached:0,

		Symbols_Parsed:0,

		Bytes_Read:10,

		Bytes_Cached:5,

		Cache_Writes:1,

		Cache_Errors:0,

		Pruned:0,

		Cache_Enabled:true,

		Threads:2,

		Read_Ms:1,

		Symbols_Ms:0,

		Collect_Ms:2,

		Merge_Ms:0,
	};

	assert_eq!(
		Stats.Line(),
		"files=2 scanned=1 skipped=1 cached=1 parsed=1 symbols_cached=0 \
		 symbols_parsed=0 bytes_read=10 bytes_cached=5 cache_writes=1 \
		 cache_errors=0 pruned=0 cache=on threads=2 read_ms=1 symbols_ms=0 \
		 collect_ms=2 merge_ms=0"
	);

	let Stamped = Version::Fn("collector/2", "pkg/1.2.3");

	assert!(Stamped.starts_with("collector/2|pkg/1.2.3|"));

	assert_eq!(Stamped, Version::Fn("collector/2", "pkg/1.2.3"));

	assert_eq!(Stamped.split('|').count(), 3);
}

#[test]
fn Configuration_Resolve_Reads_Gate_And_Overrides() {
	use Hosted::FactScan::Configuration::{
		Default_Max_Bytes,
		Directory_Env,
		Gate_Env,
		Max_Bytes_Env,
		Resolve,
		Threads_Env,
	};

	static Env:std::sync::Mutex<()> = std::sync::Mutex::new(());

	let _Guard = Env.lock().unwrap_or_else(|Each| Each.into_inner());

	let Fallback = PathBuf::from("fallback-fact-cache");

	let Names = [
		Gate_Env,
		Directory_Env,
		Max_Bytes_Env,
		Threads_Env,
		"CARGO_TARGET_DIR",
	];

	let Saved:Vec<Option<std::ffi::OsString>> =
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

	assert_eq!(Defaults.Version, "v1");

	assert_eq!(Defaults.Threads, 0);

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
