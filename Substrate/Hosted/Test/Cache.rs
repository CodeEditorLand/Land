//! # Hosted::Test::Cache: shared typed cache manager
//!
//! ## Contract
//!
//! - Keys are namespaced and carry producer/source digests; a changed digest
//!   maps to the same slot and is reported as stale, never as a hit.
//! - `Manager::Write` / `Read` round-trip typed payloads: hit, miss, stale,
//!   corrupt envelope and wrongly typed payload are distinguished; `Write`
//!   streams the envelope into the manager temporary and skips an identical
//!   rewrite, and `Entry::Decode_From` validates a reader without a raw-byte
//!   copy.
//! - `Evict`, `Collect` and `Clear` are the one guarded mutation API: caps
//!   evict oldest entries first, age/session expiry removes entries, corrupt
//!   entries and stale temp files are collected, and an active lease refuses
//!   every removal while the lease lives.
//! - Session retention keeps entries while the marker exists and expires
//!   unleased entries once the session closes.
//! - Lock contention is reported as `Locked_Refused` / `Refused_Locked` and
//!   changes nothing; stats snapshot counters and on-disk counts.
//! - `Collect_Sources` collects `.rs` relative paths, skips `Test`/`Tests`
//!   trees and refuses an unreadable directory instead of returning a partial
//!   list.
//! - `Layout` names every shared cache family under the shared root; `Object`
//!   verifies, heals and sweeps content-addressed objects; `Collect::Run`
//!   enforces referenced-byte eviction, keeps leases/`Keep`, sweeps orphans and
//!   writes the shared `Metadata` summary; `Usage` measures on-disk sizes and
//!   `Metrics::Counters` aggregates the shared process counters.
//!
//! ## Limits
//!
//! - Scratch roots live under the OS temp directory, never under the repo.
//! - Clock-dependent ordering uses short bounded sleeps; expiry uses
//!   `Collect_At` so age tests do not wait.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::{fs, path::PathBuf, thread, time::Duration};

use Hosted::Cache::{
	Entry::Entry as Envelope,
	Key::{Key, Valid_Identifier},
	Lease,
	Lock,
	Manager::{Evict, Lock_File, Manager, Read, Temp_Prefix},
	Policy::CachePolicyRow as Policy,
};

use serde::{Deserialize, Serialize};

use TestSupport::Scratch;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Sample {

	Title: String,

	Count: u32,
}

fn Sample_Of(Title: &str, Count: u32) -> Sample {

	Sample { Title: Title.to_string(), Count }
}

fn Root_Of(Name: &str) -> PathBuf { Scratch::Dir::Fn("hosted-cache", Name) }

fn Key_Of(Name: &str, Producer: &str, Source: &str) -> Key {

	Key::Of("rest-test", Name, Producer, Source).expect("valid key")
}

fn Unbounded_Limits() -> Hosted::Cache::Limits {

	let mut Limits = Hosted::Cache::Limits::default();

	Limits.Max_Entries = 0;

	Limits.Max_Age = None;

	Limits.Max_Bytes = None;

	Limits
}

fn Unbounded() -> Policy {

	Policy::Persistent().With_Limits(Unbounded_Limits())
}

fn Entry_Path(Root_Dir: &PathBuf, Entry_Key: &Key) -> PathBuf {

	Root_Dir.join(Entry_Key.Relative_Path())
}

fn Collect_Entry_Files(Root: &PathBuf) -> Vec<PathBuf> {

	let mut Out = Vec::new();

	let mut Pending = vec![Root.join("entries")];

	while let Some(Directory) = Pending.pop() {
		let Ok(Entries) = fs::read_dir(&Directory) else {
			continue;
		};

		for Each in Entries.flatten() {
			let Path = Each.path();

			if Path.is_dir() {
				Pending.push(Path);
			} else if Path.extension().and_then(|Value| Value.to_str())

				== Some("entry")

			{
				Out.push(Path);
			}
		}
	}

	Out
}

#[test]
fn Key_Namespace_And_Digest_Identity() {

	assert!(Valid_Identifier("rest-test"));

	assert!(!Valid_Identifier(".."));

	assert!(!Valid_Identifier("Rest"));

	assert!(!Valid_Identifier("a/b"));

	assert!(Key::Of("bad/namespace", "name", "p", "s").is_err());

	assert!(Key::Of("rest-test", "", "p", "s").is_err());

	assert!(Key::Of("rest-test", "name", "", "s").is_err());

	let First = Key_Of("module.js", "producer-1", "source-1");

	let Other_Namespace =
		Key::Of("extension-tree", "module.js", "producer-1", "source-1")
			.expect("namespace key");

	let Newer = Key_Of("module.js", "producer-2", "source-1");

	let New_Source = Key_Of("module.js", "producer-1", "source-2");

	assert_ne!(First.Relative_Path(), Other_Namespace.Relative_Path());

	// Same namespace and name share one slot; a changed digest is stale there.
	assert_eq!(First.Relative_Path(), Newer.Relative_Path());

	assert_eq!(First.Relative_Path(), New_Source.Relative_Path());

	assert_ne!(First.Digest_Of(), Newer.Digest_Of());

	assert_ne!(First.Digest_Of(), New_Source.Digest_Of());

	assert_ne!(First.Digest_Of(), First.Digest_Of() + "x");
}

#[test]
fn Write_Read_Hit_Miss_Stale_And_Corruption() {

	let Root = Root_Of("hit-miss-stale");

	let Manager = Manager::New(&Root, Unbounded());

	let Key = Key_Of("module.js", "producer-1", "source-1");

	assert_eq!(Manager.Read::<Sample>(&Key), Read::Miss);

	assert_eq!(Manager.Stats().Misses, 1);

	let Value = Sample_Of("compiled", 7);

	Manager.Write(&Key, &Value).expect("write");

	assert_eq!(Manager.Read::<Sample>(&Key), Read::Hit(Value.clone()));

	assert_eq!(Manager.Stats().Hits, 1);

	assert_eq!(Manager.Stats().Writes, 1);

	assert_eq!(Manager.Stats().Entries, 1);

	// A payload of the wrong type is corruption, not a hit.
	assert_eq!(Manager.Read::<u32>(&Key), Read::Corrupt);

	assert_eq!(Manager.Stats().Corrupt, 1);

	// A changed producer or source digest in the same slot is stale.
	let Newer = Key_Of("module.js", "producer-2", "source-1");

	assert_eq!(Manager.Read::<Sample>(&Newer), Read::Stale);

	let New_Source = Key_Of("module.js", "producer-1", "source-2");

	assert_eq!(Manager.Read::<Sample>(&New_Source), Read::Stale);

	assert_eq!(Manager.Stats().Stale, 2);

	// Overwriting the slot with the newer producer poisons the old identity.
	Manager.Write(&Newer, &Sample_Of("new", 8)).expect("rewrite");

	assert_eq!(Manager.Read::<Sample>(&Key), Read::Stale);

	assert_eq!(Manager.Read::<Sample>(&Newer), Read::Hit(Sample_Of("new", 8)));

	// A malformed envelope is corrupt on read and removed by collection.
	let Path = Entry_Path(&Root, &Key);

	fs::write(&Path, b"{not json").expect("corrupt");

	assert_eq!(Manager.Read::<Sample>(&Newer), Read::Corrupt);

	let After = Manager.Collect();

	assert_eq!(After.Corrupt_Removed, 1);

	assert_eq!(After.Entries, 0);

	// A foreign schema is also corrupt, never trusted.
	fs::write(
		&Path,

		serde_json::to_vec(&serde_json::json!({
			"Name":"module.js",
			"Namespace":"rest-test",
			"Payload":{"Count":1,"Title":"x"},
			"Producer":"producer-2",
			"Schema":"land.cache-entry/foreign",
			"Session":null,
			"Source":"source-1",
			"Updated":0
		}))
		.expect("json"),
	)
	.expect("foreign");

	assert_eq!(Manager.Read::<Sample>(&Newer), Read::Corrupt);

	let After = Manager.Collect();

	assert_eq!(After.Corrupt_Removed, 2);

	assert_eq!(After.Entries, 0);

	let Stats = Manager.Stats();

	assert!(Stats.Line().contains("hits=2"));

	assert!(Stats.Line().contains("entries=0"));

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Collect_Sources_Skips_Tests_And_Refuses_An_Absent_Directory() {

	let Root = Root_Of("collect-sources");

	fs::create_dir_all(Root.join("Source/Test")).expect("create test dir");

	fs::create_dir_all(Root.join("Source/Nested")).expect("create nested dir");

	fs::write(Root.join("Source/One.rs"), "pub fn One() {}\n")
		.expect("write source");

	fs::write(Root.join("Source/Nested/Two.rs"), "pub fn Two() {}\n")
		.expect("write source");

	fs::write(Root.join("Source/Test/Ignored.rs"), "pub fn Ignored() {}\n")
		.expect("write test source");

	let mut Files: Vec<String> = Vec::new();

	Hosted::Cache::Collect_Sources::Fn(&Root, &Root.join("Source"), &mut Files)
		.expect("collect sources");

	Files.sort();

	assert_eq!(
		Files,

		vec!["Source/Nested/Two.rs".to_string(), "Source/One.rs".to_string(),]
	);

	let mut Missing: Vec<String> = Vec::new();

	assert!(
		Hosted::Cache::Collect_Sources::Fn(
			&Root,

			&Root.join("Absent"),

			&mut Missing
		)
		.is_err()
	);

	assert!(Missing.is_empty());

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Interrupted_Write_Keeps_Old_Entry_And_Corrupt_Target_Never_Hits() {

	let Root = Root_Of("interrupted-write");

	let mut Limits = Unbounded_Limits();

	Limits.Temp_Grace = Duration::ZERO;

	let Manager = Manager::New(&Root, Policy::Persistent().With_Limits(Limits));

	let Key = Key_Of("entry", "producer", "source");

	let Value = Sample_Of("old", 1);

	Manager.Write(&Key, &Value).expect("write old");

	let Path = Entry_Path(&Root, &Key);

	let Parent = Path.parent().expect("parent").to_path_buf();

	let Temp = Parent.join(format!("{Temp_Prefix}interrupted.tmp"));

	fs::write(&Temp, b"{\"partial\":").expect("write temp sibling");

	// A temp sibling from an interrupted write never replaces or hides the old
	// published entry.
	assert_eq!(Manager.Read::<Sample>(&Key), Read::Hit(Value));

	// An interrupted overwrite that left truncated bytes at the target is
	// corrupt, never a hit.
	fs::write(&Path, b"{\"Schema\":\"land.cache-entry/1\"")
		.expect("truncate entry");

	assert_eq!(Manager.Read::<Sample>(&Key), Read::Corrupt);

	// A fresh write replaces the corrupt target atomically; collection sweeps
	// the stale temp sibling and keeps the healed entry.
	Manager.Write(&Key, &Sample_Of("new", 2)).expect("write new");

	assert_eq!(Manager.Read::<Sample>(&Key), Read::Hit(Sample_Of("new", 2)));

	let After = Manager.Collect();

	assert_eq!(After.Temps_Removed, 1);

	assert_eq!(After.Corrupt_Removed, 0);

	assert!(!Temp.exists());

	assert_eq!(Manager.Read::<Sample>(&Key), Read::Hit(Sample_Of("new", 2)));

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Eviction_Respects_Count_Bytes_And_Age() {

	let Root = Root_Of("eviction");

	let mut Limits = Hosted::Cache::Limits::default();

	Limits.Max_Entries = 2;

	Limits.Max_Age = None;

	Limits.Max_Bytes = None;

	let Manager = Manager::New(&Root, Policy::Persistent().With_Limits(Limits));

	let First = Key_Of("first", "producer", "source");

	let Second = Key_Of("second", "producer", "source");

	let Third = Key_Of("third", "producer", "source");

	Manager.Write(&First, &Sample_Of("first", 1)).expect("first");

	thread::sleep(Duration::from_millis(20));

	Manager.Write(&Second, &Sample_Of("second", 2)).expect("second");

	thread::sleep(Duration::from_millis(20));

	Manager.Write(&Third, &Sample_Of("third", 3)).expect("third");

	assert_eq!(Manager.Stats().Entries, 3);

	let After = Manager.Collect();

	assert_eq!(After.Entries, 2);

	assert_eq!(After.Evicted, 1);

	// Oldest entry was evicted first; the two newest survive.
	assert_eq!(Manager.Read::<Sample>(&First), Read::Miss);

	assert!(matches!(Manager.Read::<Sample>(&Second), Read::Hit(_)));

	assert!(matches!(Manager.Read::<Sample>(&Third), Read::Hit(_)));

	// Byte cap evicts oldest entries until the total fits.
	let Root_Bytes = Root_Of("eviction-bytes");

	let mut Limits = Hosted::Cache::Limits::default();

	Limits.Max_Entries = 0;

	Limits.Max_Age = None;

	Limits.Max_Bytes = None;

	let Writer =
		Manager::New(&Root_Bytes, Policy::Persistent().With_Limits(Limits));

	for Index in 0..4 {
		let Key = Key_Of(&format!("byte-{Index}"), "producer", "source");

		Writer
			.Write(&Key, &Sample_Of("payload-payload-payload", Index))
			.expect("write");

		thread::sleep(Duration::from_millis(20));
	}

	let Total = Writer.Stats().Bytes;

	let mut Limits = Hosted::Cache::Limits::default();

	Limits.Max_Entries = 0;

	Limits.Max_Age = None;

	Limits.Max_Bytes = Some(Total / 2);

	let Collector =
		Manager::New(&Root_Bytes, Policy::Persistent().With_Limits(Limits));

	let After = Collector.Collect();

	assert!(After.Evicted >= 1);

	assert!(After.Bytes <= Total / 2);

	// Age expiry uses the supplied collection clock.
	let Root_Age = Root_Of("eviction-age");

	let mut Limits = Hosted::Cache::Limits::default();

	Limits.Max_Entries = 0;

	Limits.Max_Bytes = None;

	Limits.Max_Age = Some(Duration::from_millis(100));

	let Aged =
		Manager::New(&Root_Age, Policy::Persistent().With_Limits(Limits));

	let Old = Key_Of("old", "producer", "source");

	Aged.Write(&Old, &Sample_Of("old", 1)).expect("old");

	let After = Aged.Collect_At(u64::MAX);

	assert_eq!(After.Entries, 0);

	assert_eq!(After.Expired, 1);

	assert_eq!(Aged.Read::<Sample>(&Old), Read::Miss);

	Scratch::Clean::Fn(&Root);

	Scratch::Clean::Fn(&Root_Bytes);

	Scratch::Clean::Fn(&Root_Age);
}

#[test]
fn Active_Lease_Refuses_Evict_Collect_And_Clear() {

	let Root = Root_Of("lease-refusal");

	let mut Limits = Hosted::Cache::Limits::default();

	Limits.Max_Entries = 1;

	Limits.Max_Age = None;

	Limits.Max_Bytes = None;

	let Manager = Manager::New(&Root, Policy::Persistent().With_Limits(Limits));

	let Leased = Key_Of("leased", "producer", "source");

	let Other = Key_Of("other", "producer", "source");

	Manager.Write(&Leased, &Sample_Of("leased", 1)).expect("leased");

	thread::sleep(Duration::from_millis(20));

	Manager.Write(&Other, &Sample_Of("other", 2)).expect("other");

	let Guard = Manager.Lease(&Leased).expect("lease");

	assert_eq!(Manager.Stats().Leases, 1);

	assert_eq!(Manager.Evict(&Leased), Evict::Refused_Leased);

	assert_eq!(Manager.Stats().Leased_Refused, 1);

	assert!(matches!(Manager.Read::<Sample>(&Leased), Read::Hit(_)));

	// Capacity collection evicts the unleased entry, never the leased one.
	let After = Manager.Collect();

	assert_eq!(After.Entries, 1);

	assert_eq!(After.Evicted, 1);

	assert!(matches!(Manager.Read::<Sample>(&Leased), Read::Hit(_)));

	assert_eq!(Manager.Read::<Sample>(&Other), Read::Miss);

	// Clear also refuses the actively leased entry.
	let After = Manager.Clear();

	assert_eq!(After.Cleared, 0);

	assert_eq!(After.Leased_Refused, 1);

	assert_eq!(After.Entries, 1);

	assert!(matches!(Manager.Read::<Sample>(&Leased), Read::Hit(_)));

	drop(Guard);

	assert_eq!(Manager.Stats().Leases, 0);

	assert_eq!(Manager.Evict(&Leased), Evict::Removed);

	assert_eq!(Manager.Read::<Sample>(&Leased), Read::Miss);

	assert_eq!(Manager.Evict(&Leased), Evict::Absent);

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Session_Retention_Expires_On_Close_And_Unleased_Only() {

	let Root = Root_Of("session");

	let mut Limits = Hosted::Cache::Limits::default();

	Limits.Max_Entries = 0;

	Limits.Max_Age = None;

	Limits.Max_Bytes = None;

	let Session = Policy::Session("build-1")
		.expect("session policy")
		.With_Limits(Unbounded_Limits());

	let Persistent = Policy::Persistent().With_Limits(Limits);

	let Writer = Manager::New(&Root, Session);

	let Reader = Manager::New(&Root, Persistent);

	let First = Key_Of("first", "producer", "source");

	let Second = Key_Of("second", "producer", "source");

	Writer.Write(&First, &Sample_Of("first", 1)).expect("first");

	// A persistent manager on the same root shares the entry while the
	// session marker exists.
	assert!(matches!(Reader.Read::<Sample>(&First), Read::Hit(_)));

	let Guard = Writer.Lease(&First).expect("lease");

	// Closing the session expires unleased entries; the leased one is refused.
	let After = Writer.Close_Session();

	assert_eq!(After.Entries, 1);

	assert_eq!(After.Expired, 0);

	assert_eq!(After.Leased_Refused, 1);

	assert!(matches!(Reader.Read::<Sample>(&First), Read::Hit(_)));

	drop(Guard);

	let After = Reader.Collect();

	assert_eq!(After.Entries, 0);

	assert_eq!(After.Expired, 1);

	// A session manager that is dropped removes its marker; entries it wrote
	// are expired by the next persistent collection.
	{
		let Scoped = Manager::New(
			&Root,

			Policy::Session("build-2")
				.expect("session")
				.With_Limits(Unbounded_Limits()),
		);

		Scoped.Write(&Second, &Sample_Of("second", 2)).expect("second");

		assert!(matches!(Reader.Read::<Sample>(&Second), Read::Hit(_)));
	}

	let After = Reader.Collect();

	assert_eq!(After.Entries, 0);

	assert_eq!(After.Expired, 2);

	assert_eq!(Reader.Read::<Sample>(&Second), Read::Miss);

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Clear_Removes_Unleased_Entries_And_Stale_Temps() {

	let Root = Root_Of("clear-temps");

	let mut Limits = Hosted::Cache::Limits::default();

	Limits.Max_Entries = 0;

	Limits.Max_Age = None;

	Limits.Max_Bytes = None;

	Limits.Temp_Grace = Duration::ZERO;

	let Manager = Manager::New(&Root, Policy::Persistent().With_Limits(Limits));

	let Key = Key_Of("entry", "producer", "source");

	Manager.Write(&Key, &Sample_Of("entry", 1)).expect("write");

	let Parent =
		Entry_Path(&Root, &Key).parent().expect("parent").to_path_buf();

	let Stale_Temp = Parent.join(format!("{Temp_Prefix}dead.tmp"));

	fs::write(&Stale_Temp, b"partial").expect("temp");

	let After = Manager.Clear();

	assert_eq!(After.Cleared, 1);

	assert_eq!(After.Temps_Removed, 1);

	assert_eq!(After.Entries, 0);

	assert!(!Stale_Temp.exists());

	assert_eq!(Manager.Read::<Sample>(&Key), Read::Miss);

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Lock_Contention_Refuses_Mutation_Without_Changes() {

	let Root = Root_Of("lock-refusal");

	let mut Limits = Hosted::Cache::Limits::default();

	Limits.Lock_Wait = Duration::ZERO;

	Limits.Max_Entries = 0;

	Limits.Max_Age = None;

	Limits.Max_Bytes = None;

	let Manager = Manager::New(&Root, Policy::Persistent().With_Limits(Limits));

	let Key = Key_Of("entry", "producer", "source");

	Manager.Write(&Key, &Sample_Of("entry", 1)).expect("write");

	let Held = Lock::Acquire(
		&Root,

		Lock_File,

		Duration::ZERO,

		Duration::from_secs(60),
	)
	.expect("hold lock");

	let Shared_Before = Hosted::Cache::Metrics::Shared().Snapshot();

	let After = Manager.Collect();

	assert_eq!(After.Locked_Refused, 1);

	assert_eq!(After.Entries, 1);

	assert_eq!(Manager.Evict(&Key), Evict::Refused_Locked);

	let After = Manager.Clear();

	assert_eq!(After.Locked_Refused, 3);

	assert_eq!(After.Entries, 1);

	let Shared_After = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(Shared_After.Locked_Refused >= Shared_Before.Locked_Refused + 3);

	assert!(matches!(Manager.Read::<Sample>(&Key), Read::Hit(_)));

	drop(Held);

	assert_eq!(Manager.Evict(&Key), Evict::Removed);

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Entry_Envelope_Validation_And_Lease_Helpers() {

	let Key = Key_Of("envelope", "producer", "source");

	let Entry = Envelope::New(
		&Key,

		Some("build-1".to_string()),

		serde_json::json!({"Count":1,"Title":"x"}),

		42,
	);

	let Bytes = Entry.Encode().expect("encode");

	let Decoded = Envelope::Decode(&Bytes).expect("decode");

	assert!(Decoded.Matches(&Key));

	assert_eq!(Decoded.Updated, 42);

	assert_eq!(Decoded.Session.as_deref(), Some("build-1"));

	let Other = Key_Of("envelope", "producer", "other-source");

	assert!(!Decoded.Matches(&Other));

	assert!(Envelope::Decode(b"{}").is_err());

	let Streamed =
		Envelope::Decode_From(std::io::Cursor::new(Bytes.as_slice()))
			.expect("streamed decode");

	assert_eq!(Streamed, Decoded);

	assert!(
		Envelope::Decode_From(std::io::Cursor::new(b"{}".as_slice())).is_err()
	);

	let Large = Envelope::New(
		&Key,

		None,

		serde_json::json!({"Blob":"x".repeat(200_000)}),

		7,
	);

	let Large_Bytes = Large.Encode().expect("encode large");

	let Large_Streamed =
		Envelope::Decode_From(std::io::Cursor::new(Large_Bytes.as_slice()))
			.expect("streamed decode large");

	assert_eq!(Large_Streamed, Large);

	assert_eq!(
		Large_Streamed.Payload["Blob"].as_str().map(str::len),

		Some(200_000)
	);

	let Root = Root_Of("lease-helpers");

	let Guard = Lease::Acquire(&Root, "slot-a", Duration::from_secs(60))
		.expect("lease");

	assert!(Lease::Active(&Root, "slot-a", Duration::from_secs(60)));

	assert!(!Lease::Active(&Root, "slot-b", Duration::from_secs(60)));

	assert_eq!(Lease::Count(&Root), 1);

	drop(Guard);

	assert!(!Lease::Active(&Root, "slot-a", Duration::from_secs(60)));

	assert_eq!(Lease::Count(&Root), 0);

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Protected_Key_Refresh_And_Entry_Listing() {

	let Root = Root_Of("protected-refresh");

	let mut Limits = Unbounded_Limits();

	Limits.Max_Entries = 1;

	let Manager = Manager::New(&Root, Policy::Persistent().With_Limits(Limits));

	let Old = Key_Of("old", "producer", "source");

	let Keep = Key_Of("keep", "producer", "source");

	Manager.Write(&Old, &Sample_Of("old", 1)).expect("old");

	thread::sleep(Duration::from_millis(5));

	Manager.Write(&Keep, &Sample_Of("keep", 2)).expect("keep");

	let Before = match Manager.Read_Entry(&Keep) {
		Read::Hit(Entry) => Entry,

		Other => panic!("expected entry hit, got {Other:?}"),
	};

	assert_eq!(Before.Payload["Title"].as_str(), Some("keep"));

	let After = Manager.Collect_Keeping(&Keep);

	assert_eq!(After.Entries, 1);

	assert_eq!(After.Evicted, 1);

	assert!(matches!(Manager.Read::<Sample>(&Keep), Read::Hit(_)));

	assert!(matches!(Manager.Read::<Sample>(&Old), Read::Miss));

	let Listed = Manager.Entries();

	assert_eq!(Listed.len(), 1);

	assert_eq!(Listed[0].Name, "keep");

	thread::sleep(Duration::from_millis(5));

	assert!(Manager.Refresh(&Keep));

	match Manager.Read_Entry(&Keep) {
		Read::Hit(Entry) => {
			assert!(Entry.Updated >= Before.Updated);

			assert_eq!(Entry.Payload, Before.Payload);
		},

		Other => panic!("expected refreshed entry, got {Other:?}"),
	}

	let Stale = Key::Of("rest-test", "keep", "producer", "other-source")
		.expect("valid key");

	assert!(!Manager.Refresh(&Stale));

	assert!(!Manager.Refresh(&Key_Of("missing", "producer", "source")));

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Layout_Names_Every_Shared_Family_Under_The_Shared_Root() {

	let Root = Root_Of("layout");

	std::fs::create_dir_all(&Root).expect("scratch root");

	let Shared = Hosted::Cache::Shared::Root(&Root);

	assert_eq!(Hosted::Cache::Layout::Root(&Root), Shared);

	for Kind in Hosted::Cache::Layout::All() {
		assert_eq!(
			Hosted::Cache::Layout::Directory(&Root, *Kind),

			Shared.join(Kind.Directory())
		);
	}

	assert_eq!(
		Hosted::Cache::Layout::Resolve(
			&Root,

			Hosted::Cache::Layout::Kind::Stage
		),

		Hosted::Cache::Layout::Directory(
			&Root,

			Hosted::Cache::Layout::Kind::Stage
		)
	);

	assert_eq!(Hosted::Cache::Layout::Kind::Stage.Directory(), "stage-cache");

	assert_eq!(Hosted::Cache::Layout::Kind::Fact.Directory(), "fact-cache");

	assert_eq!(
		Hosted::Cache::Layout::Kind::Rest_Build.Directory(),

		"rest-build-cache"
	);

	assert_eq!(
		Hosted::Cache::Layout::Kind::Registry.Directory(),

		"registry-cache"
	);

	assert_eq!(
		Hosted::Cache::Layout::Kind::Emit.Namespace(),

		Some("eliminate-emit")
	);

	assert_eq!(Hosted::Cache::Layout::Kind::Registry.Limits_Prefix(), None);

	assert!(Hosted::Cache::Layout::All().len() >= 8);

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Layout_Maps_Every_Family_And_Resolves_Through_Shared_Root() {

	let Root = Root_Of("layout-map");

	std::fs::create_dir_all(&Root).expect("scratch root");

	let Shared = Hosted::Cache::Shared::Root(&Root);

	let Expected = [
		(
			Hosted::Cache::Layout::Kind::Stage,

			"stage-cache",

			None,

			Some("LAND_STAGE_CACHE"),

			None,
		),

		(
			Hosted::Cache::Layout::Kind::Emit,

			"emit-cache",

			Some("eliminate-emit"),

			Some("LAND_REACTOR_EMIT_CACHE"),

			Some("LAND_REACTOR_BUILD_CACHE"),
		),

		(Hosted::Cache::Layout::Kind::Fact, "fact-cache", None, None, None),

		(
			Hosted::Cache::Layout::Kind::Rest_Build,

			"rest-build-cache",

			None,

			Some("LAND_REACTOR_REST_CACHE"),

			Some("LAND_REACTOR_REST_CACHE"),
		),

		(
			Hosted::Cache::Layout::Kind::Rest_Test_Compile,

			"rest-test-compile",

			Some("rest-test-compile"),

			Some("LAND_REACTOR_REST_CACHE"),

			None,
		),

		(
			Hosted::Cache::Layout::Kind::Frontend,

			"frontend-cache",

			Some("maintain-frontend"),

			Some("LAND_REACTOR_FRONTEND_CACHE"),

			Some("LAND_REACTOR_FRONTEND_CACHE"),
		),

		(
			Hosted::Cache::Layout::Kind::Bundle,

			"bundle-cache",

			Some("maintain-bundle"),

			Some("LAND_REACTOR_BUNDLE_CACHE"),

			Some("LAND_REACTOR_BUNDLE_CACHE"),
		),

		(
			Hosted::Cache::Layout::Kind::Registry,

			"registry-cache",

			Some("maintain-registry"),

			None,

			Some("LAND_REACTOR_REGISTRY_CACHE"),
		),

		(
			Hosted::Cache::Layout::Kind::Scan,

			"scan-cache",

			Some("collector-scan"),

			Some("LAND_SCAN_CACHE"),

			None,
		),

		(
			Hosted::Cache::Layout::Kind::Mountain_Script,

			"land-build-reactor",

			Some("mountain-script"),

			Some("LAND_MOUNTAIN_SCRIPT_CACHE"),

			None,
		),
	];

	assert_eq!(Hosted::Cache::Layout::All().len(), Expected.len());

	let mut Directories = bbtree::unsync::BBTreeSet::new();

	let mut Namespaces = bbtree::unsync::BBTreeSet::new();

	for (Kind, Directory, Namespace, Prefix, Override) in Expected {
		assert!(Hosted::Cache::Layout::All().contains(&Kind));

		assert_eq!(Kind.Directory(), Directory);

		assert_eq!(Kind.Namespace(), Namespace);

		assert_eq!(Kind.Limits_Prefix(), Prefix);

		assert_eq!(Kind.Override_Env(), Override);

		assert_eq!(
			Hosted::Cache::Layout::Directory(&Root, Kind),

			Shared.join(Directory)
		);

		assert!(Directories.insert(Directory));

		if let Some(Namespace) = Namespace {
			assert!(Namespaces.insert(Namespace));
		}

		if Override.is_none() {
			assert_eq!(
				Hosted::Cache::Layout::Resolve(&Root, Kind),

				Hosted::Cache::Layout::Directory(&Root, Kind)
			);
		}

		if let Some(Prefix) = Prefix {
			assert_eq!(
				Hosted::Cache::Layout::Limits(Kind),

				Hosted::Cache::Limits::From_Env(Prefix)
			);
		} else {
			assert_eq!(
				Hosted::Cache::Layout::Limits(Kind),

				Hosted::Cache::Limits::default()
			);
		}
	}

	assert_eq!(
		Hosted::Cache::Layout::Knob(
			Hosted::Cache::Layout::Kind::Fact,

			"MAX_BYTES"
		),

		None
	);

	assert_eq!(
		Hosted::Cache::Layout::Knob(
			Hosted::Cache::Layout::Kind::Registry,

			"MAX_RECORDS"
		),

		None
	);

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Object_Stores_Reads_Heals_Corrupt_And_Sweeps_Unreferenced() {

	use bbtree::unsync::BBTreeSet;

	let Root = Root_Of("object");

	let Alpha = Hosted::Digest::Bytes::Fn(b"alpha");

	assert!(Hosted::Cache::Object::Path(&Root, "not-a-digest").is_none());

	assert!(Hosted::Cache::Object::Store(&Root, &Alpha, b"alpha"));

	assert_eq!(
		Hosted::Cache::Object::Read(&Root, &Alpha).as_deref(),

		Some(b"alpha".as_slice())
	);

	assert!(Hosted::Cache::Object::Matches(&Root, &Alpha));

	assert!(!Hosted::Cache::Object::Store(&Root, &Alpha, b"other"));

	let At = Hosted::Cache::Object::Path(&Root, &Alpha).expect("object path");

	std::fs::write(&At, b"corrupt").expect("corrupt object");

	assert_eq!(Hosted::Cache::Object::Read(&Root, &Alpha), None);

	assert!(!Hosted::Cache::Object::Matches(&Root, &Alpha));

	assert!(Hosted::Cache::Object::Store(&Root, &Alpha, b"alpha"));

	assert_eq!(
		Hosted::Cache::Object::Read(&Root, &Alpha).as_deref(),

		Some(b"alpha".as_slice())
	);

	let Tree = Hosted::Digest::Bytes::Fn(b"tree manifest");

	assert!(Hosted::Cache::Object::Store_Tree(&Root, &Tree, b"tree manifest"));

	assert_eq!(
		Hosted::Cache::Object::Read_Tree(&Root, &Tree).as_deref(),

		Some(b"tree manifest".as_slice())
	);

	let Orphan = Hosted::Digest::Bytes::Fn(b"orphan");

	let Young = Hosted::Digest::Bytes::Fn(b"young");

	assert!(Hosted::Cache::Object::Store(&Root, &Orphan, b"orphan"));

	assert!(Hosted::Cache::Object::Store(&Root, &Young, b"young"));

	let Objects = Root.join(Hosted::Cache::Object::Directory);

	let Old = std::time::SystemTime::now() - Duration::from_secs(600);

	let Orphan_At = Objects.join(&Orphan);

	std::fs::OpenOptions::new()
		.write(true)
		.open(&Orphan_At)
		.expect("open orphan")
		.set_modified(Old)
		.expect("age orphan");

	let Stale_Temp = Objects.join(".stale.123.456.tmp");

	std::fs::write(&Stale_Temp, b"stale").expect("stale temp");

	std::fs::OpenOptions::new()
		.write(true)
		.open(&Stale_Temp)
		.expect("open stale temp")
		.set_modified(Old)
		.expect("age stale temp");

	let Non_Canonical = Objects.join("not-a-digest");

	std::fs::write(&Non_Canonical, b"other").expect("non-canonical");

	let mut Referenced = BBTreeSet::new();

	Referenced.insert(Alpha.clone());

	let Swept = Hosted::Cache::Object::Sweep(
		&Root,

		&Referenced,

		Duration::from_secs(300),
	);

	assert_eq!(Swept.Objects, 1);

	assert_eq!(Swept.Temps, 1);

	assert_eq!(Swept.Total(), 2);

	assert!(Objects.join(&Alpha).is_file());

	assert!(Objects.join(&Young).is_file());

	assert!(!Orphan_At.exists());

	assert!(!Stale_Temp.exists());

	assert!(Non_Canonical.is_file());

	Scratch::Clean::Fn(&Root);
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Held {

	Digest: String,
}

#[test]
fn Collect_Evicts_Over_Referenced_Bytes_Keeps_Leases_And_Records_Metadata() {

	let Root = Root_Of("collect-policy");

	let Limits = Hosted::Cache::Limits {
		Max_Entries: 0,

		Max_Age: None,

		Max_Bytes: Some(1),

		Temp_Grace: Duration::ZERO,
		..Hosted::Cache::Limits::default()
	};

	let Manager = Manager::New(&Root, Policy::Persistent().With_Limits(Limits));

	let One = Hosted::Digest::Bytes::Fn(b"one");

	let Two = Hosted::Digest::Bytes::Fn(b"two");

	assert!(Hosted::Cache::Object::Store(&Root, &One, b"one"));

	assert!(Hosted::Cache::Object::Store(&Root, &Two, b"two"));

	let First =
		Key::Of("collect-test", "first", "producer", "source").expect("first");

	let Second = Key::Of("collect-test", "second", "producer", "source")
		.expect("second");

	Manager.Write(&First, &Held { Digest: One.clone() }).expect("first");

	thread::sleep(Duration::from_millis(10));

	Manager.Write(&Second, &Held { Digest: Two.clone() }).expect("second");

	let Content = |Entries: &[Envelope]| {
		let mut Objects = bbtree::unsync::BBTreeSet::new();

		let mut Bytes = 0u64;

		for Entry in Entries {
			let Ok(Held { Digest }) =
				serde_json::from_value::<Held>(Entry.Payload.clone())

			else {
				continue;
			};

			if Objects.insert(Digest.clone()) {
				Bytes = Bytes.saturating_add(
					Hosted::Cache::Object::Path(&Root, &Digest)
						.and_then(|At| std::fs::metadata(At).ok())
						.map(|Meta| Meta.len())
						.unwrap_or(0),
				);
			}
		}

		Hosted::Cache::Collect::Content { Objects, Bytes, ..Default::default() }
	};

	let Content_Ref: &dyn Fn(&[Envelope]) -> Hosted::Cache::Collect::Content =
		&Content;

	let Lease = Manager.Lease(&Second).expect("slot lease");

	let Report = Hosted::Cache::Collect::Run(
		&Manager,

		Hosted::Cache::Collect::Options {
			Label: "collect-test",

			Keep: Some(&Second),

			Dead: None,

			Content: Content_Ref,

			Sweep_Objects: true,

			Sweep_Trees: false,
		},
	);

	assert_eq!(Report.Evicted, 1);

	assert_eq!(Report.Objects_Removed, 1);

	assert_eq!(Report.Bytes, 3);

	assert_eq!(Report.Pruned, 2);

	assert_eq!(Report.Snapshot.Entries, 1);

	assert!(matches!(Manager.Read::<Held>(&First), Read::Miss));

	assert!(matches!(Manager.Read::<Held>(&Second), Read::Hit(_)));

	assert!(!Hosted::Cache::Object::Path(&Root, &One).expect("one").exists());

	assert!(Hosted::Cache::Object::Path(&Root, &Two).expect("two").is_file());

	drop(Lease);

	let Metadata = Hosted::Cache::Metadata::Read(&Root).expect("metadata");

	assert_eq!(Metadata.Label, "collect-test");

	assert_eq!(Metadata.Collects, 1);

	assert_eq!(Metadata.Entries, 1);

	assert_eq!(Metadata.Objects, 1);

	assert_eq!(Metadata.Last_Evicted, 1);

	assert_eq!(Metadata.Last_Objects_Removed, 1);

	assert!(Metadata.Total_Bytes > 0);

	let Usage = Hosted::Cache::Usage::Scan(&Root);

	assert_eq!(Usage.Entries, 1);

	assert_eq!(Usage.Objects, 1);

	assert!(Usage.Total_Bytes >= Usage.Entry_Bytes + Usage.Object_Bytes);

	assert!(Usage.Line().contains("total_bytes="));

	// A corrupt summary is ignored and repaired by the next record.
	std::fs::write(Hosted::Cache::Metadata::Path(&Root), b"not metadata")
		.expect("corrupt metadata");

	assert!(Hosted::Cache::Metadata::Read(&Root).is_none());

	assert!(Hosted::Cache::Metadata::Record(
		&Root,

		"collect-test",

		&Hosted::Cache::Metadata::Last::default(),
	));

	assert_eq!(
		Hosted::Cache::Metadata::Read(&Root).expect("repaired").Collects,

		1
	);

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Metrics_Counters_Aggregate_And_Render_Line() {

	let Counters = Hosted::Cache::Metrics::Counters::default();

	Counters.Hit();

	Counters.Miss();

	Counters.Repair();

	Counters.Skip();

	Counters.Write();

	Counters.Pruned(2, 3, 4);

	let Snapshot = Counters.Snapshot();

	assert_eq!(Snapshot.Hits, 1);

	assert_eq!(Snapshot.Misses, 1);

	assert_eq!(Snapshot.Repairs, 1);

	assert_eq!(Snapshot.Skips, 1);

	assert_eq!(Snapshot.Writes, 1);

	assert_eq!(Snapshot.Evicted, 2);

	assert_eq!(Snapshot.Temps, 3);

	assert_eq!(Snapshot.Objects, 4);

	assert_eq!(Snapshot.Pruned, 9);

	assert_eq!(Counters.Load(), Snapshot);

	assert!(Snapshot.Line().contains("pruned=9"));
}

#[test]
fn Write_Streams_Large_Envelope_And_Skips_Identical_Rewrite() {

	let Root = Root_Of("stream-write");

	let Manager = Manager::New(Root.clone(), Policy::Persistent());

	let Key = Key_Of("large", "producer", "source");

	let Value = serde_json::json!({"Blob":"x".repeat(200_000)});

	Manager.Write_At(&Key, &Value, 42).expect("streamed write");

	match Manager.Read::<serde_json::Value>(&Key) {
		Read::Hit(Back) => assert_eq!(Back, Value),

		_ => panic!("expected a hit after the streamed write"),
	}

	let At = Root.join(Key.Relative_Path());

	let Aged = std::time::SystemTime::UNIX_EPOCH
		+ std::time::Duration::from_secs(1_600_000_000);

	std::fs::File::options()
		.write(true)
		.open(&At)
		.expect("open entry")
		.set_modified(Aged)
		.expect("age entry");

	let Before = std::fs::metadata(&At).unwrap().modified().unwrap();

	Manager.Write_At(&Key, &Value, 42).expect("identical streamed write");

	let After = std::fs::metadata(&At).unwrap().modified().unwrap();

	assert_eq!(After, Before, "an identical entry is not rewritten");

	let Leftovers: Vec<_> = std::fs::read_dir(At.parent().expect("parent"))
		.expect("list")
		.filter_map(|Each| Each.ok())
		.filter(|Each| Each.file_name().to_string_lossy().ends_with(".tmp"))
		.collect();

	assert!(Leftovers.is_empty(), "temporary files left behind: {Leftovers:?}");

	Manager
		.Write_At(&Key, &serde_json::json!({"Blob":"changed"}), 43)
		.expect("changed streamed write");

	match Manager.Read::<serde_json::Value>(&Key) {
		Read::Hit(Back) => assert_eq!(Back["Blob"], "changed"),

		_ => panic!("expected a hit after the changed write"),
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Layout_Names_Mountain_Script_And_Shared_Limits() {

	assert_eq!(
		Hosted::Cache::Layout::Kind::Mountain_Script.Directory(),

		"land-build-reactor"
	);

	assert_eq!(
		Hosted::Cache::Layout::Kind::Mountain_Script.Namespace(),

		Some("mountain-script")
	);

	assert_eq!(
		Hosted::Cache::Layout::Kind::Mountain_Script.Limits_Prefix(),

		Some("LAND_MOUNTAIN_SCRIPT_CACHE")
	);

	assert!(
		Hosted::Cache::Layout::All()
			.contains(&Hosted::Cache::Layout::Kind::Mountain_Script)
	);

	let Default = Hosted::Cache::Limits::default();

	let Fact = Hosted::Cache::Layout::Limits(Hosted::Cache::Layout::Kind::Fact);

	assert_eq!(Fact.Max_Entries, Default.Max_Entries);

	let Script = Hosted::Cache::Layout::Limits(
		Hosted::Cache::Layout::Kind::Mountain_Script,
	);

	assert_eq!(Script.Max_Entries, Default.Max_Entries);

	let Root = Root_Of("layout-mountain-script");

	std::fs::create_dir_all(&Root).expect("scratch root");

	assert_eq!(
		Hosted::Cache::Layout::Directory(
			&Root,

			Hosted::Cache::Layout::Kind::Mountain_Script,
		),

		Hosted::Cache::Shared::Root(&Root).join("land-build-reactor")
	);

	Scratch::Clean::Fn(&Root);
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Script_Row {

	Unit: String,

	Output: String,
}

#[test]
fn Collect_Evicts_Stale_Manifest_Rows_And_Writes_Shared_Metadata() {

	let Root = Root_Of("mountain-script-manifest");

	let Limits = Hosted::Cache::Layout::Limits(
		Hosted::Cache::Layout::Kind::Mountain_Script,
	);

	let Manager = Manager::New(&Root, Policy::Persistent().With_Limits(Limits));

	let Unit = Hosted::Digest::Bytes::Fn(b"unit");

	let Output = Hosted::Digest::Bytes::Fn(b"output");

	let Keep_Key =
		Key::Of("mountain-script", "a.ts", "land-script-reactor/2", &Unit)
			.expect("keep key");

	let Stale_Key =
		Key::Of("mountain-script", "b.ts", "land-script-reactor/2", &Unit)
			.expect("stale key");

	Manager
		.Write(
			&Keep_Key,

			&Script_Row { Unit: Unit.clone(), Output: Output.clone() },
		)
		.expect("keep");

	Manager.Write(&Stale_Key, &Script_Row { Unit, Output }).expect("stale");

	let Dead = |Envelope: &Envelope| {
		Envelope.Namespace == "mountain-script" && Envelope.Name != "a.ts"
	};

	let Content =
		|_Entries: &[Envelope]| Hosted::Cache::Collect::Content::default();

	let Dead_Ref: &dyn Fn(&Envelope) -> bool = &Dead;

	let Content_Ref: &dyn Fn(&[Envelope]) -> Hosted::Cache::Collect::Content =
		&Content;

	let Report = Hosted::Cache::Collect::Run(
		&Manager,

		Hosted::Cache::Collect::Options {
			Label: Hosted::Cache::Layout::Kind::Mountain_Script.Directory(),

			Keep: None,

			Dead: Some(Dead_Ref),

			Content: Content_Ref,

			Sweep_Objects: false,

			Sweep_Trees: false,
		},
	);

	assert_eq!(Report.Evicted, 1);

	assert_eq!(Report.Snapshot.Entries, 1);

	assert!(matches!(Manager.Read::<Script_Row>(&Keep_Key), Read::Hit(_)));

	assert!(matches!(Manager.Read::<Script_Row>(&Stale_Key), Read::Miss));

	let Metadata = Hosted::Cache::Metadata::Read(&Root).expect("metadata");

	assert_eq!(Metadata.Label, "land-build-reactor");

	assert_eq!(Metadata.Collects, 1);

	assert_eq!(Metadata.Entries, 1);

	assert_eq!(Metadata.Last_Evicted, 1);

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Metrics_Shared_Arc_And_Corrupt_Observation() {

	let Shared = Hosted::Cache::Metrics::Shared_Arc();

	assert_eq!(
		Shared.as_ref() as *const Hosted::Cache::Metrics::Counters,

		Hosted::Cache::Metrics::Shared()
			as *const Hosted::Cache::Metrics::Counters
	);

	let Before = Shared.Snapshot();

	Shared.Hit();

	Shared.Repair();

	Shared.Miss();

	Shared.Write();

	Shared.Observe_Corrupt();

	Shared.Observe_Corrupt_Removed(1);

	Shared.Observe_Expired(1);

	Shared.Refused_Lease();

	Shared.Refused_Lock();

	let After = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After.Hits >= Before.Hits + 1);

	assert!(After.Repairs >= Before.Repairs + 1);

	assert!(After.Misses >= Before.Misses + 1);

	assert!(After.Writes >= Before.Writes + 1);

	assert!(After.Corrupt >= Before.Corrupt + 1);

	assert!(After.Corrupt_Removed >= Before.Corrupt_Removed + 1);

	assert!(After.Expired >= Before.Expired + 1);

	assert!(After.Leased_Refused >= Before.Leased_Refused + 1);

	assert!(After.Locked_Refused >= Before.Locked_Refused + 1);
}

#[test]
fn Manager_Refusals_Reach_Shared_Metrics() {

	let Root = Root_Of("manager-refusals");

	let Manager = Manager::New(&Root, Policy::Persistent());

	let Key = Key_Of("refusal-test", "producer", "source");

	Manager.Write(&Key, &Sample_Of("leased", 1)).expect("write");

	let Lease = Manager.Lease(&Key).expect("lease");

	let Before = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(matches!(Manager.Evict(&Key), Evict::Refused_Leased));

	let After = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After.Leased_Refused >= Before.Leased_Refused + 1);

	drop(Lease);

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Corruption_Healing_Works_Across_Every_Shared_Cache_Family() {

	let Root = Root_Of("corruption-families");

	std::fs::create_dir_all(&Root).expect("scratch root");

	for Kind in Hosted::Cache::Layout::All() {
		let Directory = Hosted::Cache::Layout::Directory(&Root, *Kind);

		let Limits = Hosted::Cache::Limits {
			Max_Entries: 0,

			Max_Age: None,

			Max_Bytes: None,

			Temp_Grace: Duration::ZERO,
			..Hosted::Cache::Limits::default()
		};

		let Manager =
			Manager::New(&Directory, Policy::Persistent().With_Limits(Limits));

		let Key =
			Key::Of("corruption-test", Kind.Directory(), "producer", "source")
				.expect("key");

		Manager
			.Write(&Key, &Sample_Of(Kind.Directory(), 1))
			.expect("write entry");

		let Entry_At = Directory.join(Key.Relative_Path());

		std::fs::write(&Entry_At, b"corrupt entry").expect("corrupt entry");

		assert!(matches!(Manager.Read::<Sample>(&Key), Read::Corrupt));

		Manager
			.Write(&Key, &Sample_Of(Kind.Directory(), 2))
			.expect("heal entry");

		assert!(matches!(Manager.Read::<Sample>(&Key), Read::Hit(_)));

		let Bytes = b"healed object bytes";

		let Digest = Hosted::Digest::Bytes::Fn(Bytes);

		assert!(Hosted::Cache::Object::Store(&Directory, &Digest, Bytes));

		let Object_At = Hosted::Cache::Object::Path(&Directory, &Digest)
			.expect("object path");

		std::fs::write(&Object_At, b"corrupt object").expect("corrupt object");

		assert_eq!(Hosted::Cache::Object::Read(&Directory, &Digest), None);

		assert!(Hosted::Cache::Object::Store(&Directory, &Digest, Bytes));

		assert_eq!(
			Hosted::Cache::Object::Read(&Directory, &Digest).as_deref(),

			Some(Bytes.as_slice())
		);

		std::fs::write(
			Hosted::Cache::Metadata::Path(&Directory),

			b"not metadata",
		)
		.expect("corrupt metadata");

		assert!(Hosted::Cache::Metadata::Read(&Directory).is_none());

		assert!(Hosted::Cache::Metadata::Record(
			&Directory,

			Kind.Directory(),

			&Hosted::Cache::Metadata::Last::default(),
		));

		assert_eq!(
			Hosted::Cache::Metadata::Read(&Directory)
				.expect("repaired metadata")
				.Label,

			Kind.Directory()
		);
	}

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Collect_Gc_Reports_Usage_Metadata_Across_Every_Family() {

	let Root = Root_Of("collect-families");

	std::fs::create_dir_all(&Root).expect("scratch root");

	for Kind in Hosted::Cache::Layout::All() {
		let Directory = Hosted::Cache::Layout::Directory(&Root, *Kind);

		let Limits = Hosted::Cache::Limits {
			Max_Entries: 1,

			Max_Age: None,

			Max_Bytes: None,

			Temp_Grace: Duration::ZERO,
			..Hosted::Cache::Limits::default()
		};

		let Manager =
			Manager::New(&Directory, Policy::Persistent().With_Limits(Limits));

		let One = Hosted::Digest::Bytes::Fn(b"one");

		let Two = Hosted::Digest::Bytes::Fn(b"two");

		assert!(Hosted::Cache::Object::Store(&Directory, &One, b"one"));

		assert!(Hosted::Cache::Object::Store(&Directory, &Two, b"two"));

		let First =
			Key::Of("collect-test", "first", "producer", Kind.Directory())
				.expect("first");

		let Second =
			Key::Of("collect-test", "second", "producer", Kind.Directory())
				.expect("second");

		Manager.Write(&First, &Held { Digest: One.clone() }).expect("first");

		thread::sleep(Duration::from_millis(10));

		Manager.Write(&Second, &Held { Digest: Two.clone() }).expect("second");

		let Content = |Entries: &[Envelope]| {
			let mut Objects = bbtree::unsync::BBTreeSet::new();

			let mut Bytes = 0u64;

			for Entry in Entries {
				let Ok(Held { Digest }) =
					serde_json::from_value::<Held>(Entry.Payload.clone())

				else {
					continue;
				};

				if Objects.insert(Digest.clone()) {
					Bytes = Bytes.saturating_add(
						Hosted::Cache::Object::Path(&Directory, &Digest)
							.and_then(|At| std::fs::metadata(At).ok())
							.map(|Meta| Meta.len())
							.unwrap_or(0),
					);
				}
			}

			Hosted::Cache::Collect::Content {
				Objects,

				Bytes,
				..Default::default()
			}
		};

		let Content_Ref: &dyn Fn(
			&[Envelope],
		) -> Hosted::Cache::Collect::Content = &Content;

		let Report = Hosted::Cache::Collect::Run(
			&Manager,

			Hosted::Cache::Collect::Options {
				Label: Kind.Directory(),

				Keep: Some(&Second),

				Dead: None,

				Content: Content_Ref,

				Sweep_Objects: true,

				Sweep_Trees: false,
			},
		);

		assert_eq!(Report.Evicted, 1);

		assert_eq!(Report.Objects_Removed, 1);

		assert_eq!(Report.Pruned, 2);

		assert_eq!(Report.Snapshot.Entries, 1);

		let Metadata =
			Hosted::Cache::Metadata::Read(&Directory).expect("metadata");

		assert_eq!(Metadata.Label, Kind.Directory());

		assert_eq!(Metadata.Collects, 1);

		assert_eq!(Metadata.Entries, 1);

		assert_eq!(Metadata.Objects, 1);

		assert_eq!(Metadata.Last_Evicted, 1);

		assert_eq!(Metadata.Last_Objects_Removed, 1);

		assert!(Metadata.Total_Bytes > 0);

		let Usage = Hosted::Cache::Usage::Scan(&Directory);

		assert_eq!(Usage.Entries, 1);

		assert_eq!(Usage.Objects, 1);

		assert!(Usage.Total_Bytes >= Usage.Entry_Bytes + Usage.Object_Bytes);
	}

	Scratch::Clean::Fn(&Root);
}
