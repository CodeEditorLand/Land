//! # Hosted::Test::Cache: shared typed cache manager
//!
//! ## Contract
//!
//! - Keys are namespaced and carry producer/source digests; a changed digest
//!   maps to the same slot and is reported as stale, never as a hit.
//! - `Manager::Write` / `Read` round-trip typed payloads: hit, miss, stale,
//!   corrupt envelope and wrongly typed payload are distinguished.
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
	Policy::{Retention, Struct as Policy},
	Stats::Snapshot,
};

use serde::{Deserialize, Serialize};

use TestSupport::Scratch;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Sample {

	Title:String,

	Count:u32,
}

fn Sample_Of(Title:&str, Count:u32) -> Sample {

	Sample { Title:Title.to_string(), Count }
}

fn Root_Of(Name:&str) -> PathBuf { Scratch::Dir::Fn("hosted-cache", Name) }

fn Key_Of(Name:&str, Producer:&str, Source:&str) -> Key {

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

fn Entry_Path(Root_Dir:&PathBuf, Entry_Key:&Key) -> PathBuf {

	Root_Dir.join(Entry_Key.Relative_Path())
}

fn Collect_Entry_Files(Root:&PathBuf) -> Vec<PathBuf> {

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

	let mut Files:Vec<String> = Vec::new();

	Hosted::Cache::Collect_Sources::Fn(&Root, &Root.join("Source"), &mut Files)
		.expect("collect sources");

	Files.sort();

	assert_eq!(
		Files,

		vec!["Source/Nested/Two.rs".to_string(), "Source/One.rs".to_string(),]
	);

	let mut Missing:Vec<String> = Vec::new();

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

	let After = Manager.Collect();

	assert_eq!(After.Locked_Refused, 1);

	assert_eq!(After.Entries, 1);

	assert_eq!(Manager.Evict(&Key), Evict::Refused_Locked);

	let After = Manager.Clear();

	assert_eq!(After.Locked_Refused, 3);

	assert_eq!(After.Entries, 1);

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
