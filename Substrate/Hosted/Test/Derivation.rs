//! # Hosted::Test::Derivation: shared derivation engine caching, keys and emission
//!
//! ## Contract
//!
//! - `Memory_Cache_Reuses_Typed_Output_Findings_And_Key`: a second call with
//!   the same input returns the same typed value, findings and canonical key
//!   without running `Derive` again.
//! - `Input_And_Version_Changes_Invalidate`: changing a fingerprinted input or
//!   the machine version changes the key and recomputes.
//! - `Nested_Derivation_Folds_Predecessor_Key`: `Context::Derive` records the
//!   upstream dependency, folds it into the caller's final key and bubbles its
//!   findings; a leaf domain's key equals its input key.
//! - `Persistent_Store_Roundtrips_Typed_Output_Across_Machines`: a second
//!   machine over the same `FileStore` returns the typed value with
//!   `Cache::Persistent` without computing.
//! - `Corrupt_Record_Is_A_Miss`: malformed cache bytes recompute instead of
//!   panicking.
//! - `Emit_Is_Write_If_Changed`: `Machine::Emit` writes once, skips unchanged
//!   bytes on a second emission and reports the change.
//! - `Check_Reports_Stale_Artifacts_Without_Writing`: `Machine::Check` marks a
//!   missing or drifted artifact as changed, leaves the file and the
//!   emitted/changed counters untouched, and reports a fresh artifact clean.
//! - `Cycle_Is_Refused`: a domain that nests itself on the same key returns
//!   `ErrorKind::Cycle` rather than recursing.
//! - `Fingerprint_Path_Folds_Raw_Bytes_And_Refuses_Missing_Files`: `Path`
//!   appends the file's raw bytes as one length-prefixed part and leaves the
//!   fingerprint empty when the file is missing.
//! - `Output_Identity_Digests_Encode_Override_And_None`: `Digest_Output` hashes
//!   the default `Encode` bytes or a domain override, is `None` without a
//!   verifiable identity, and the virtual row location round-trips.
//! - `Verify_Stage_Outputs_Checks_Identity_Row_And_File_Rows_Against_Fresh_Output`:
//!   identity rows match only the freshly derived output digest, poisoned,
//!   foreign, unverifiable and empty rows miss, plain-file rows are checked on
//!   disk and an identity row is refused while the domain declares an artifact.
//! - `Stage_Cache_Zero_Artifact_Marker_Verifies_Output_Identity_And_Detects_Drift`:
//!   a zero-artifact marker hits while the fresh output matches, misses
//!   `Output_Changed` on same-key output drift and on a poisoned identity row,
//!   heals on re-record and still refuses an empty output list.
//! - `Incremental_*`: the opt-in derivation key/digest caches keep raw-byte key
//!   parity, store persistent records as `Hosted::Cache::Manager` entries (no
//!   bespoke `keys`/`digests` JSON files), invalidate on content, binary
//!   metadata or semantic version changes, and treat corrupt/truncated manager
//!   records as misses that recompute and heal.
//! - `Incremental_Large_Streaming_Digest_Matches_Bytes_And_Preserves_Memo_Verify`:
//!   a file larger than one 64 KiB stream chunk hashes identically through
//!   `Hosted::Digest::Stream::Read`, `Digest::Bytes` and
//!   `Incremental::File_Digest_With` in `Off`/`Auto`/`Verify` modes, a
//!   same-size rewrite still invalidates the metadata memo, the persistent
//!   digest record count stays one, and missing files keep the I/O error
//!   contract on both streaming paths.
//!
//! ## Limits
//!
//! - Pure in-memory or scratch-directory cases; no repository artifact is
//!   touched.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::{
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, AtomicUsize, Ordering},
	},
};

use Hosted::Derivation::{
	Artifact,
	Cache,
	Context,
	Domain,
	Error,
	ErrorKind,
	FileStore,
	Fingerprint,
	Machine,
	Prelude,
	Severity,
	Store,
};
use TestSupport::Scratch;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Value {
	Label: String,

	Count: usize,
}

#[derive(Clone)]
struct TextInput {
	Text: String,

	Tag: String,

	Out: PathBuf,

	Counter: Arc<AtomicUsize>,
}

struct TextDomain;

impl Domain for TextDomain {
	type Input = TextInput;

	type Output = Value;

	const ID: &'static str = "Test.Text";

	const VERSION: &'static str = "1";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Fp.Text(&Input.Text);

		Fp.Text(&Input.Tag);

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		Input.Counter.fetch_add(1, Ordering::SeqCst);

		Context.Finding(
			Severity::Warning,
			"Test.Warning",
			format!("derived {}", Input.Tag),
			Some(&Input.Tag),
		);

		Ok(Value { Label: Input.Text.to_uppercase(), Count: Input.Text.len() })
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input: &Self::Input, Output: &Self::Output) -> Vec<Artifact> {
		vec![Artifact::New(Input.Out.clone(), Output.Label.clone())]
	}
}

#[derive(Clone)]
struct UpperInput {
	Upstream: TextInput,
}

struct UpperDomain;

impl Domain for UpperDomain {
	type Input = UpperInput;

	type Output = Value;

	const ID: &'static str = "Test.Upper";

	const VERSION: &'static str = "1";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Fp.Text(&Input.Upstream.Text);

		Fp.Text(&Input.Upstream.Tag);

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Upstream = Context.Derive::<TextDomain>(&Input.Upstream)?;

		Ok(Value {
			Label: format!("{}!", Upstream.Value.Label),
			Count: Upstream.Value.Count,
		})
	}
}

struct LoopDomain;

impl Domain for LoopDomain {
	type Input = String;

	type Output = usize;

	const ID: &'static str = "Test.Loop";

	const VERSION: &'static str = "1";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Input);

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Next = Context.Derive::<LoopDomain>(Input)?;

		Ok(Next.Value + 1)
	}
}

fn input(Name: &str, Text: &str) -> TextInput {
	TextInput {
		Text: Text.to_string(),

		Tag: "one".to_string(),

		Out: Scratch::File::Fn("hosted-derivation", Name, "txt"),

		Counter: Arc::new(AtomicUsize::new(0)),
	}
}

#[test]
fn Fingerprint_Path_Folds_Raw_Bytes_And_Refuses_Missing_Files() {
	let At = Scratch::File::Fn("hosted-derivation", "fingerprint-path", "txt");

	std::fs::write(&At, b"abc").expect("write fingerprinted file");

	let mut Fp = Fingerprint::New();

	Fp.Path(&At).expect("fingerprint existing file");

	let mut Expected = Fingerprint::New();

	Expected.Bytes(b"abc");

	assert_eq!(Fp.As_Bytes(), Expected.As_Bytes());

	let mut Missing = Fingerprint::New();

	assert!(
		Missing
			.Path(&At.with_file_name("absent-hosted-derivation.txt"))
			.is_err()
	);

	assert!(Missing.Is_Empty());

	Scratch::Clean::Fn(&At);
}

#[test]
fn Memory_Cache_Reuses_Typed_Output_Findings_And_Key() {
	let Machine = Machine::New();

	let Input = input("memory", "abc");

	let First = Machine.Derive::<TextDomain>(&Input).expect("first derive");

	assert_eq!(First.Cache, Cache::Computed);

	assert_eq!(First.Value, Value { Label: "ABC".to_string(), Count: 3 });

	assert!(First.Key.Is_Canonical());

	assert_eq!(First.Key, First.Input);

	assert_eq!(First.Findings.len(), 1);

	assert_eq!(First.Certificate.Findings, First.Findings);

	assert_eq!(First.Certificate.Key, First.Key);

	assert_eq!(Input.Counter.load(Ordering::SeqCst), 1);

	let Second = Machine.Derive::<TextDomain>(&Input).expect("cached derive");

	assert_eq!(Second.Cache, Cache::Memory);

	assert_eq!(Second.Value, First.Value);

	assert_eq!(Second.Key, First.Key);

	assert_eq!(Second.Findings, First.Findings);

	assert_eq!(Input.Counter.load(Ordering::SeqCst), 1);

	assert_eq!(Machine.Stats().Computed, 1);

	assert_eq!(Machine.Stats().MemoryHits, 1);
}

#[test]
fn Input_And_Version_Changes_Invalidate() {
	let Machine = Machine::New();

	let First = input("invalidate-a", "abc");

	let Second = input("invalidate-b", "abcd");

	let A = Machine.Derive::<TextDomain>(&First).expect("a");

	let B = Machine.Derive::<TextDomain>(&Second).expect("b");

	assert_ne!(A.Key, B.Key);

	assert_ne!(A.Value, B.Value);

	assert_eq!(Second.Counter.load(Ordering::SeqCst), 1);

	let Other = Machine::With_Version("test-version/2");

	assert_ne!(
		Other.Key_Of::<TextDomain>(&First).expect("other key"),
		Machine.Key_Of::<TextDomain>(&First).expect("key")
	);

	let Recomputed = Other.Derive::<TextDomain>(&First).expect("recompute");

	assert_eq!(Recomputed.Cache, Cache::Computed);

	assert_eq!(First.Counter.load(Ordering::SeqCst), 2);
}

#[test]
fn Nested_Derivation_Folds_Predecessor_Key() {
	let Machine = Machine::New();

	let Input = input("nested", "abc");

	let Upper = Machine
		.Derive::<UpperDomain>(&UpperInput { Upstream: Input.clone() })
		.expect("upper");

	assert_eq!(Upper.Value.Label, "ABC!");

	assert_eq!(Upper.Dependencies.len(), 1);

	assert_eq!(Upper.Dependencies[0].Domain, TextDomain::ID);

	assert_ne!(Upper.Key, Upper.Input);

	assert_eq!(Upper.Findings.len(), 1);

	assert_eq!(Upper.Certificate.Dependencies, Upper.Dependencies);

	assert_eq!(Input.Counter.load(Ordering::SeqCst), 1);

	let Again = Machine
		.Derive::<UpperDomain>(&UpperInput { Upstream: Input.clone() })
		.expect("upper cached");

	assert_eq!(Again.Cache, Cache::Memory);

	assert_eq!(Again.Key, Upper.Key);

	assert_eq!(Input.Counter.load(Ordering::SeqCst), 1);

	let Changed = input("nested-changed", "abcd");

	let Other = Machine
		.Derive::<UpperDomain>(&UpperInput { Upstream: Changed })
		.expect("upper changed");

	assert_ne!(Other.Key, Upper.Key);

	assert_eq!(Other.Value.Label, "ABCD!");
}

#[test]
fn Persistent_Store_Roundtrips_Typed_Output_Across_Machines() {
	let CacheDir = Scratch::Dir::Fn("hosted-derivation", "cache");

	let Store: Arc<dyn Store> = Arc::new(FileStore::New(CacheDir.clone()));

	let Input = input("persistent", "abc");

	let First = Machine::With_Store(Store.clone())
		.Derive::<TextDomain>(&Input)
		.expect("first");

	assert_eq!(First.Cache, Cache::Computed);

	assert_eq!(Input.Counter.load(Ordering::SeqCst), 1);

	let Second = Machine::With_Store(Store)
		.Derive::<TextDomain>(&Input)
		.expect("second");

	assert_eq!(Second.Cache, Cache::Persistent);

	assert_eq!(Second.Value, First.Value);

	assert_eq!(Second.Key, First.Key);

	assert_eq!(Second.Findings, First.Findings);

	assert_eq!(Second.Dependencies, First.Dependencies);

	assert_eq!(Input.Counter.load(Ordering::SeqCst), 1);

	Scratch::Clean::Fn(&CacheDir);
}

#[test]
fn Corrupt_Record_Is_A_Miss() {
	let CacheDir = Scratch::Dir::Fn("hosted-derivation", "corrupt-cache");

	let Store: Arc<dyn Store> = Arc::new(FileStore::New(CacheDir.clone()));

	let Input = input("corrupt", "abc");

	let Base = Machine::New().Key_Of::<TextDomain>(&Input).expect("base key");

	Store.Put(TextDomain::ID, &Base, b"not-json").expect("seed corrupt record");

	let Outcome = Machine::With_Store(Store)
		.Derive::<TextDomain>(&Input)
		.expect("recomputes");

	assert_eq!(Outcome.Cache, Cache::Computed);

	assert_eq!(Outcome.Value.Label, "ABC");

	assert_eq!(Input.Counter.load(Ordering::SeqCst), 1);

	Scratch::Clean::Fn(&CacheDir);
}

#[test]
fn Emit_Is_Write_If_Changed() {
	let Machine = Machine::New();

	let Input = input("emit", "abc");

	let First = Machine.Emit::<TextDomain>(&Input).expect("first emit");

	assert_eq!(First.Cache, Cache::Computed);

	assert_eq!(First.Emitted.len(), 1);

	assert!(First.Emitted[0].Changed);

	assert_eq!(
		std::fs::read_to_string(&Input.Out).expect("emitted file"),
		"ABC"
	);

	let Second = Machine.Emit::<TextDomain>(&Input).expect("second emit");

	assert_eq!(Second.Cache, Cache::Memory);

	assert_eq!(Second.Emitted.len(), 1);

	assert!(!Second.Emitted[0].Changed);

	assert_eq!(Machine.Stats().Emitted, 2);

	assert_eq!(Machine.Stats().Changed, 1);

	Scratch::Clean::Fn(&Input.Out);
}

#[test]
fn Check_Reports_Stale_Artifacts_Without_Writing() {
	let Machine = Machine::New();

	let Input = input("check", "abc");

	let _ = std::fs::remove_file(&Input.Out);

	let Missing = Machine.Check::<TextDomain>(&Input).expect("check missing");

	assert_eq!(Missing.len(), 1);

	assert!(Missing[0].Changed);

	assert_eq!(Missing[0].Path, Input.Out);

	assert!(!Input.Out.exists());

	assert_eq!(Machine.Stats().Emitted, 0);

	assert_eq!(Machine.Stats().Changed, 0);

	Machine.Emit::<TextDomain>(&Input).expect("emit");

	let Clean = Machine.Check::<TextDomain>(&Input).expect("check clean");

	assert_eq!(Clean.len(), 1);

	assert!(!Clean[0].Changed);

	assert_eq!(Machine.Stats().Emitted, 1);

	assert_eq!(Machine.Stats().Changed, 1);

	std::fs::write(&Input.Out, "stale").expect("write stale bytes");

	let Stale = Machine.Check::<TextDomain>(&Input).expect("check stale");

	assert_eq!(Stale.len(), 1);

	assert!(Stale[0].Changed);

	assert_eq!(
		std::fs::read_to_string(&Input.Out).expect("stale file kept"),
		"stale"
	);

	assert_eq!(Machine.Stats().Emitted, 1);

	assert_eq!(Machine.Stats().Changed, 1);

	Scratch::Clean::Fn(&Input.Out);
}

#[test]
fn Cycle_Is_Refused() {
	let Outcome = Machine::New().Derive::<LoopDomain>(&"x".to_string());

	match Outcome {
		Err(Error { Kind: ErrorKind::Cycle, .. }) => {},

		Other => panic!("expected a cycle error, got {Other:?}"),
	}
}

struct Recorder {
	Calls: Arc<std::sync::Mutex<Vec<String>>>,
}

impl Prelude for Recorder {
	fn Prepare(&self, Domain: &str) -> Result<(), Error> {
		self.Calls
			.lock()
			.unwrap_or_else(std::sync::PoisonError::into_inner)
			.push(Domain.to_string());

		Ok(())
	}
}

struct Refusing;

impl Prelude for Refusing {
	fn Prepare(&self, _Domain: &str) -> Result<(), Error> {
		Err(Error::Fn("Test.RefusingPrelude", "facts are stale"))
	}
}

#[test]
fn Prelude_Runs_Before_Every_Derivation_Attempt() {
	let Calls: Arc<std::sync::Mutex<Vec<String>>> =
		Arc::new(std::sync::Mutex::new(Vec::new()));

	let Machine =
		Machine::With_Prelude(Arc::new(Recorder { Calls: Calls.clone() }));

	let Input = input("prelude", "abc");

	let First = Machine.Derive::<TextDomain>(&Input).expect("first");

	let Second = Machine.Derive::<TextDomain>(&Input).expect("cached");

	assert_eq!(First.Cache, Cache::Computed);

	assert_eq!(Second.Cache, Cache::Memory);

	let Seen =
		Calls.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();

	assert_eq!(
		Seen,
		vec![TextDomain::ID.to_string(), TextDomain::ID.to_string()]
	);
}

#[test]
fn Prelude_Error_Aborts_Before_Compute() {
	let Input = input("prelude-refuses", "abc");

	let Outcome =
		Machine::With_Prelude(Arc::new(Refusing)).Derive::<TextDomain>(&Input);

	assert!(Outcome.is_err());

	assert_eq!(Input.Counter.load(Ordering::SeqCst), 0);
}

// --- Hosted::Derivation::Incremental: opt-in fingerprint/digest acceleration
// ---

#[derive(Clone)]
struct CachedInput {
	Cache: PathBuf,

	Mode: Hosted::Derivation::Incremental::Mode,

	Files: Vec<(String, PathBuf)>,

	Descriptor: String,

	Counter: Arc<AtomicUsize>,
}

struct CachedDomain;

fn parts_of(Input: &CachedInput) -> Vec<Hosted::Derivation::Incremental::Part> {
	use Hosted::Derivation::Incremental::Part;

	let mut Parts = vec![
		Part::Text(CachedDomain::ID),
		Part::Text(CachedDomain::VERSION),
		Part::Text(&Input.Descriptor),
	];

	for (Label, Path) in &Input.Files {
		Parts.push(Part::Labeled(Label.clone(), Path.clone()));
	}

	Parts
}

impl Domain for CachedDomain {
	type Input = CachedInput;

	type Output = usize;

	const ID: &'static str = "Test.Incremental";

	const VERSION: &'static str = "1";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		use Hosted::Derivation::Incremental::Policy;

		let Parts = parts_of(Input);

		let Policy = Policy {
			Mode: Input.Mode,

			Root: Some(Input.Cache.clone()),

			Workers: 4,
		};

		Hosted::Derivation::Incremental::Fingerprint_With(
			&Policy,
			Self::ID,
			Self::VERSION,
			&Input.Descriptor,
			&Parts,
		)
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		Input.Counter.fetch_add(1, Ordering::SeqCst);

		Ok(Input.Files.len())
	}
}

fn raw_fingerprint(Input: &CachedInput) -> Fingerprint {
	let mut Fp = Fingerprint::New();

	Fp.Text(CachedDomain::ID);

	Fp.Text(CachedDomain::VERSION);

	Fp.Text(&Input.Descriptor);

	for (Label, Path) in &Input.Files {
		Fp.Text(Label);

		Fp.Path(Path).expect("raw path");
	}

	Fp
}

fn manual_key(Machine: &str, Input: &CachedInput) -> Hosted::Derivation::Key {
	let Fp = raw_fingerprint(Input);

	Hosted::Derivation::Key::Of(&[
		Machine.as_bytes(),
		CachedDomain::ID.as_bytes(),
		CachedDomain::VERSION.as_bytes(),
		Fp.As_Bytes(),
	])
}

fn manager_entries(
	Cache: &std::path::Path,

	Namespace: &str,
) -> Vec<Hosted::Cache::Entry::Entry> {
	Hosted::Cache::Manager::Manager::New(
		Cache,
		Hosted::Cache::Policy::CachePolicyRow::Persistent(),
	)
	.Entries()
	.into_iter()
	.filter(|Each| Each.Namespace == Namespace)
	.collect()
}

fn json_files(Root: &std::path::Path) -> Vec<PathBuf> {
	let mut Out = Vec::new();

	let mut Pending = vec![Root.to_path_buf()];

	while let Some(Directory) = Pending.pop() {
		let Ok(Entries) = std::fs::read_dir(&Directory) else {
			continue;
		};

		for Each in Entries.flatten() {
			let Path = Each.path();

			if Path.is_dir() {
				Pending.push(Path);
			} else if Path.extension().and_then(|Each| Each.to_str())
				== Some("json")
			{
				Out.push(Path);
			}
		}
	}

	Out
}

#[test]
fn Incremental_Fingerprint_Matches_Raw_Key_And_Machine_Version() {
	use Hosted::Derivation::Incremental::{self, Mode, Policy};

	let Dir = Scratch::Dir::Fn("hosted-incremental", "parity");

	let Cache = Scratch::Dir::Fn("hosted-incremental", "parity-cache");

	let A = Dir.join("a.txt");

	let B = Dir.join("b.bin");

	std::fs::write(&A, b"alpha").expect("write a");

	std::fs::write(&B, [0u8, 1, 2, 255]).expect("write b");

	let Input = CachedInput {
		Cache: Cache.clone(),

		Mode: Mode::Auto,

		Files: vec![
			("a.txt".to_string(), A.clone()),
			("b.bin".to_string(), B.clone()),
		],

		Descriptor: "parity".to_string(),

		Counter: Arc::new(AtomicUsize::new(0)),
	};

	let Expected = raw_fingerprint(&Input);

	let Parts = parts_of(&Input);

	// Off and a direct helper call outside a machine scope both return the
	// exact raw bytes of Text/Path.
	let Off = Incremental::Fingerprint_With(
		&Policy::Off(),
		CachedDomain::ID,
		CachedDomain::VERSION,
		&Input.Descriptor,
		&Parts,
	)
	.expect("off fingerprint");

	assert_eq!(Off.As_Bytes(), Expected.As_Bytes());

	let Outside = Incremental::Fingerprint_With(
		&Policy::With_Root(Cache.clone()),
		CachedDomain::ID,
		CachedDomain::VERSION,
		&Input.Descriptor,
		&Parts,
	)
	.expect("outside fingerprint");

	assert_eq!(Outside.As_Bytes(), Expected.As_Bytes());

	assert!(Outside.Precomputed_Key().is_none());

	let Machine = Machine::New();

	let First = Machine.Key_Of::<CachedDomain>(&Input).expect("first key");

	assert_eq!(First, manual_key(Hosted::Derivation::MachineVersion, &Input));

	let Derived = Machine.Derive::<CachedDomain>(&Input).expect("derive");

	assert_eq!(Derived.Key, First);

	assert_eq!(Input.Counter.load(Ordering::SeqCst), 1);

	// A persistent base-key record was written into the shared cache manager;
	// no bespoke keys/digests JSON file or directory exists.
	assert!(
		!manager_entries(
			&Cache,
			Hosted::Derivation::Incremental::KEY_CACHE_NAMESPACE
		)
		.is_empty(),
		"key record expected in the shared cache manager"
	);

	assert!(!Cache.join("keys").exists());

	assert!(!Cache.join("digests").exists());

	assert!(json_files(&Cache).is_empty());

	// A fresh machine with the same cache returns the same key.
	let Second = Machine::New();

	assert_eq!(
		Second.Key_Of::<CachedDomain>(&Input).expect("second key"),
		First
	);

	// Audit mode recomputes the raw bytes and agrees.
	let Verify = CachedInput { Mode: Mode::Verify, ..Input.clone() };

	assert_eq!(
		Machine::New().Key_Of::<CachedDomain>(&Verify).expect("verify key"),
		First
	);

	// A custom machine version is folded into the key and into the cache
	// addressing, never served from the default-version record.
	let Other = Machine::With_Version("test-version/2");

	let Other_Key = Other.Key_Of::<CachedDomain>(&Input).expect("other key");

	assert_eq!(Other_Key, manual_key("test-version/2", &Input));

	assert_ne!(Other_Key, First);

	// A semantic machine-version change writes a distinct manager record; the
	// default-version record is not reused.
	assert_eq!(
		manager_entries(
			&Cache,
			Hosted::Derivation::Incremental::KEY_CACHE_NAMESPACE
		)
		.len(),
		2,
		"semantic machine-version change invalidates the key record"
	);

	Incremental::Clear(&Cache);

	Scratch::Clean::Fn(&Dir);

	Scratch::Clean::Fn(&Cache);
}

#[test]
fn Incremental_Fingerprint_Invalidates_On_Content_Mtime_And_Size() {
	use Hosted::Derivation::Incremental::{self, Mode};

	let Dir = Scratch::Dir::Fn("hosted-incremental", "invalidate");

	let Cache = Scratch::Dir::Fn("hosted-incremental", "invalidate-cache");

	let File = Dir.join("f.txt");

	std::fs::write(&File, b"aaaa").expect("write");

	let Input = CachedInput {
		Cache: Cache.clone(),

		Mode: Mode::Auto,

		Files: vec![("f.txt".to_string(), File.clone())],

		Descriptor: "invalidate".to_string(),

		Counter: Arc::new(AtomicUsize::new(0)),
	};

	let Machine = Machine::New();

	let K0 = Machine.Key_Of::<CachedDomain>(&Input).expect("k0");

	assert_eq!(K0, manual_key(Hosted::Derivation::MachineVersion, &Input));

	let Old =
		std::fs::metadata(&File).expect("metadata").modified().expect("mtime");

	// Binary metadata change only (same bytes, new modification time): the
	// persistent key record signature changes, so the record is replaced and
	// the raw path runs again; the key stays the same because content is same.
	let Key_Before = manager_entries(
		&Cache,
		Hosted::Derivation::Incremental::KEY_CACHE_NAMESPACE,
	)
	.into_iter()
	.next()
	.map(|Each| Each.Source)
	.expect("key record before metadata change");

	std::fs::OpenOptions::new()
		.write(true)
		.open(&File)
		.expect("open")
		.set_modified(Old + std::time::Duration::from_secs(10))
		.expect("touch mtime");

	let K0_Touched =
		Machine::New().Key_Of::<CachedDomain>(&Input).expect("k0 touched");

	assert_eq!(K0_Touched, K0);

	let Key_After = manager_entries(
		&Cache,
		Hosted::Derivation::Incremental::KEY_CACHE_NAMESPACE,
	)
	.into_iter()
	.next()
	.map(|Each| Each.Source)
	.expect("key record after metadata change");

	assert_ne!(
		Key_After, Key_Before,
		"a metadata stamp change must invalidate the key record signature"
	);

	// Same size, different content, restored mtime: a spoofed timestamp must
	// not reuse the previous key (ctime on Unix, change time on Windows).
	std::fs::write(&File, b"bbbb").expect("rewrite");

	std::fs::OpenOptions::new()
		.write(true)
		.open(&File)
		.expect("open")
		.set_modified(Old)
		.expect("restore mtime");

	let K1 = Machine.Key_Of::<CachedDomain>(&Input).expect("k1");

	assert_ne!(K1, K0, "same-size rewrite with restored mtime must invalidate");

	assert_eq!(K1, manual_key(Hosted::Derivation::MachineVersion, &Input));

	// Size change invalidates.
	std::fs::write(&File, b"bbbbb").expect("grow");

	let K2 = Machine.Key_Of::<CachedDomain>(&Input).expect("k2");

	assert_ne!(K2, K1);

	assert_eq!(K2, manual_key(Hosted::Derivation::MachineVersion, &Input));

	// Restoring the original bytes restores the original key.
	std::fs::write(&File, b"aaaa").expect("restore");

	let K3 = Machine.Key_Of::<CachedDomain>(&Input).expect("k3");

	assert_eq!(K3, K0);

	Incremental::Clear(&Cache);

	Scratch::Clean::Fn(&Dir);

	Scratch::Clean::Fn(&Cache);
}

#[test]
fn Incremental_Digest_Cache_Parity_And_Invalidation() {
	use Hosted::Derivation::Incremental::{self, Policy};

	let Dir = Scratch::Dir::Fn("hosted-incremental", "digest");

	let Cache = Scratch::Dir::Fn("hosted-incremental", "digest-cache");

	let File = Dir.join("d.bin");

	std::fs::write(&File, b"hello").expect("write");

	let Policy = Policy::With_Root(Cache.clone());

	let Expected = (Hosted::Digest::Bytes::Fn(b"hello"), 5u64);

	assert_eq!(
		Incremental::File_Digest_With(&Policy, &File).expect("digest"),
		Expected
	);

	assert_eq!(
		Incremental::File_Digest_With(&Policy::Off(), &File).expect("raw"),
		Expected
	);

	assert_eq!(Incremental::File_Digest(&File).expect("env digest"), Expected);

	Incremental::Flush();

	let Digests = manager_entries(
		&Cache,
		Hosted::Derivation::Incremental::DIGEST_CACHE_NAMESPACE,
	);

	assert!(
		!Digests.is_empty(),
		"digest record expected in the shared cache manager"
	);

	assert!(!Cache.join("keys").exists());

	assert!(!Cache.join("digests").exists());

	assert!(json_files(&Cache).is_empty());

	let Old =
		std::fs::metadata(&File).expect("metadata").modified().expect("mtime");

	// Same size, restored mtime: digest must still change.
	std::fs::write(&File, b"world").expect("rewrite");

	std::fs::OpenOptions::new()
		.write(true)
		.open(&File)
		.expect("open")
		.set_modified(Old)
		.expect("restore mtime");

	let Changed =
		Incremental::File_Digest_With(&Policy, &File).expect("changed");

	assert_eq!(Changed, (Hosted::Digest::Bytes::Fn(b"world"), 5));

	assert_ne!(Changed.0, Expected.0);

	let Verified = Incremental::File_Digest_With(
		&Policy::Verify_With_Root(Cache.clone()),
		&File,
	)
	.expect("verify");

	assert_eq!(Verified, Changed);

	std::fs::write(&File, b"world!").expect("grow");

	let Grown = Incremental::File_Digest_With(&Policy, &File).expect("grown");

	assert_eq!(Grown, (Hosted::Digest::Bytes::Fn(b"world!"), 6));

	assert_eq!(
		Hosted::Digest::File::Fn(&File).expect("hosted digest"),
		Hosted::Digest::Bytes::Fn(b"world!")
	);

	Incremental::Clear(&Cache);

	Scratch::Clean::Fn(&Dir);

	Scratch::Clean::Fn(&Cache);
}

#[test]
fn Incremental_Large_Streaming_Digest_Matches_Bytes_And_Preserves_Memo_Verify()
{
	use Hosted::Derivation::Incremental::{self, Policy};

	let Dir = Scratch::Dir::Fn("hosted-incremental", "stream");

	let Cache = Scratch::Dir::Fn("hosted-incremental", "stream-cache");

	let File = Dir.join("large.bin");

	// Larger than one 64 KiB stream chunk and not a chunk multiple.
	let Size = 3 * 64 * 1024 + 123;

	let Bytes: Vec<u8> = (0..Size).map(|Index| (Index % 251) as u8).collect();

	std::fs::write(&File, &Bytes).expect("write large");

	let Expected = (Hosted::Digest::Bytes::Fn(&Bytes), Size as u64);

	assert_eq!(
		Hosted::Digest::Stream::Read(&File).expect("stream read"),
		Expected
	);

	assert_eq!(
		Hosted::Digest::File::Fn(&File).expect("hosted file digest"),
		Expected.0
	);

	let Auto = Policy::With_Root(Cache.clone());

	let Off = Policy::Off();

	let Verify = Policy::Verify_With_Root(Cache.clone());

	assert_eq!(
		Incremental::File_Digest_With(&Off, &File).expect("off"),
		Expected
	);

	assert_eq!(
		Incremental::File_Digest_With(&Auto, &File).expect("auto cold"),
		Expected
	);

	assert_eq!(
		Incremental::File_Digest_With(&Auto, &File).expect("auto warm"),
		Expected
	);

	let Digests = manager_entries(
		&Cache,
		Hosted::Derivation::Incremental::DIGEST_CACHE_NAMESPACE,
	);

	assert!(
		!Digests.is_empty(),
		"digest record expected in the shared cache manager"
	);

	assert_eq!(
		Incremental::File_Digest_With(&Verify, &File).expect("verify"),
		Expected
	);

	assert_eq!(
		manager_entries(
			&Cache,
			Hosted::Derivation::Incremental::DIGEST_CACHE_NAMESPACE,
		)
		.len(),
		Digests.len()
	);

	assert_eq!(Incremental::File_Digest(&File).expect("env digest"), Expected);

	// A same-size rewrite still invalidates the metadata memo and Verify
	// recomputes the new streamed digest.
	let mut Rewritten = Bytes.clone();

	Rewritten[Size - 1] ^= 0xFF;

	std::fs::write(&File, &Rewritten).expect("rewrite same size");

	let Changed = (Hosted::Digest::Bytes::Fn(&Rewritten), Size as u64);

	assert_ne!(Changed.0, Expected.0);

	assert_eq!(
		Incremental::File_Digest_With(&Auto, &File).expect("auto changed"),
		Changed
	);

	assert_eq!(
		Incremental::File_Digest_With(&Verify, &File).expect("verify changed"),
		Changed
	);

	// Missing files keep the I/O error contract on both streaming paths.
	let Missing = Dir.join("missing.bin");

	assert!(Hosted::Digest::Stream::Read(&Missing).is_err());

	assert!(Incremental::File_Digest_With(&Off, &Missing).is_err());

	Incremental::Clear(&Cache);

	Scratch::Clean::Fn(&Dir);

	Scratch::Clean::Fn(&Cache);
}

#[test]
fn Incremental_Corrupt_And_Truncated_Records_Are_Misses() {
	use Hosted::Derivation::Incremental::{self, Mode, Policy};

	let Dir = Scratch::Dir::Fn("hosted-incremental", "corrupt");

	let Cache = Scratch::Dir::Fn("hosted-incremental", "corrupt-cache");

	let Clear_Root = Scratch::Dir::Fn("hosted-incremental", "corrupt-clear");

	let File = Dir.join("c.bin");

	std::fs::write(&File, b"corrupt-check").expect("write");

	let Input = CachedInput {
		Cache: Cache.clone(),

		Mode: Mode::Auto,

		Files: vec![("c.bin".to_string(), File.clone())],

		Descriptor: "corrupt".to_string(),

		Counter: Arc::new(AtomicUsize::new(0)),
	};

	let Key = Machine::New().Key_Of::<CachedDomain>(&Input).expect("key");

	let Digest =
		Incremental::File_Digest_With(&Policy::With_Root(Cache.clone()), &File)
			.expect("digest");

	assert_eq!(Digest, (Hosted::Digest::Bytes::Fn(b"corrupt-check"), 13));

	let Key_Entry = manager_entries(
		&Cache,
		Hosted::Derivation::Incremental::KEY_CACHE_NAMESPACE,
	)
	.into_iter()
	.next()
	.expect("key entry");

	let Digest_Entry = manager_entries(
		&Cache,
		Hosted::Derivation::Incremental::DIGEST_CACHE_NAMESPACE,
	)
	.into_iter()
	.next()
	.expect("digest entry");

	let Key_At = Cache.join(
		Hosted::Cache::Key::Key::Of(
			&Key_Entry.Namespace,
			&Key_Entry.Name,
			&Key_Entry.Producer,
			&Key_Entry.Source,
		)
		.expect("key cache key")
		.Relative_Path(),
	);

	let Digest_At = Cache.join(
		Hosted::Cache::Key::Key::Of(
			&Digest_Entry.Namespace,
			&Digest_Entry.Name,
			&Digest_Entry.Producer,
			&Digest_Entry.Source,
		)
		.expect("digest cache key")
		.Relative_Path(),
	);

	// Truncate the key record envelope; corrupt the digest record payload while
	// keeping its envelope identity valid.
	let Key_Bytes = std::fs::read(&Key_At).expect("read key entry");

	std::fs::write(&Key_At, &Key_Bytes[..Key_Bytes.len() / 2])
		.expect("truncate key entry");

	let mut Digest_Value: serde_json::Value = serde_json::from_slice(
		&std::fs::read(&Digest_At).expect("read digest entry"),
	)
	.expect("digest entry JSON");

	Digest_Value["Payload"] = serde_json::json!("corrupt");

	std::fs::write(
		&Digest_At,
		serde_json::to_vec(&Digest_Value).expect("encode corrupt digest"),
	)
	.expect("write corrupt digest");

	// Drop process memos without touching the persistent cache root.
	Incremental::Clear(&Clear_Root);

	assert_eq!(
		Machine::New().Key_Of::<CachedDomain>(&Input).expect("recomputed key"),
		Key
	);

	assert_eq!(
		Incremental::File_Digest_With(&Policy::With_Root(Cache.clone()), &File)
			.expect("recomputed digest"),
		Digest
	);

	// Both records are healed in the shared cache manager.
	assert_eq!(
		manager_entries(
			&Cache,
			Hosted::Derivation::Incremental::KEY_CACHE_NAMESPACE
		)
		.len(),
		1
	);

	assert_eq!(
		manager_entries(
			&Cache,
			Hosted::Derivation::Incremental::DIGEST_CACHE_NAMESPACE
		)
		.len(),
		1
	);

	Incremental::Clear(&Cache);

	Scratch::Clean::Fn(&Dir);

	Scratch::Clean::Fn(&Cache);

	Scratch::Clean::Fn(&Clear_Root);
}

#[test]
fn Incremental_Parallel_Map_Is_Ordered_Bounded_And_Cancellable() {
	use Hosted::Derivation::Incremental::{
		Map_Outcome,
		Parallel_Map,
		Parallel_Try_Map,
	};

	let Items: Vec<usize> = (0..257).collect();

	let One: Vec<(usize, usize)> =
		Parallel_Map(&Items, 1, |Index, Value| (Index, *Value * 3));

	let Many: Vec<(usize, usize)> =
		Parallel_Map(&Items, 8, |Index, Value| (Index, *Value * 3));

	assert_eq!(One, Many);

	assert_eq!(Many.len(), Items.len());

	let Active = AtomicUsize::new(0);

	let Peak = AtomicUsize::new(0);

	let _ = Parallel_Map(&Items, 4, |_, _| {
		let Now = Active.fetch_add(1, Ordering::SeqCst) + 1;

		Peak.fetch_max(Now, Ordering::SeqCst);

		std::thread::yield_now();

		Active.fetch_sub(1, Ordering::SeqCst);
	});

	assert!(Peak.load(Ordering::SeqCst) <= 4, "worker pool must stay bounded");

	let Outcome: Map_Outcome<usize, usize> = Parallel_Try_Map(
		&Items,
		4,
		|Index, _| {
			if Index == 7 || Index == 3 { Err(Index) } else { Ok(Index) }
		},
		None,
	);

	match Outcome {
		Map_Outcome::Failed(Why) => assert_eq!(Why, 3),

		_ => panic!("expected the lowest-index failure"),
	}

	let Cancel = AtomicBool::new(true);

	let Calls = AtomicUsize::new(0);

	let Cancelled_Result: Map_Outcome<usize, usize> = Parallel_Try_Map(
		&Items,
		4,
		|_, _| {
			Calls.fetch_add(1, Ordering::SeqCst);

			Ok(0)
		},
		Some(&Cancel),
	);

	assert!(matches!(Cancelled_Result, Map_Outcome::Cancelled));

	assert_eq!(Calls.load(Ordering::SeqCst), 0);
}

#[test]
fn Incremental_Walk_Files_Is_Deterministic() {
	use Hosted::Derivation::Incremental::Walk_Files;

	let Dir = Scratch::Dir::Fn("hosted-incremental", "walk");

	std::fs::create_dir_all(Dir.join("nested/deep")).expect("dirs");

	for (Relative, Text) in [
		("one.txt", "1"),
		("nested/two.txt", "2"),
		("nested/deep/three.rs", "3"),
	] {
		std::fs::write(Dir.join(Relative), Text).expect("write");
	}

	let One = Walk_Files(&[Dir.clone()], true, 1);

	let Many = Walk_Files(&[Dir.clone()], true, 8);

	assert_eq!(One, Many);

	assert_eq!(One.len(), 3);

	let mut Expected = vec![
		Dir.join("one.txt"),
		Dir.join("nested/two.txt"),
		Dir.join("nested/deep/three.rs"),
	];

	Expected.sort();

	assert_eq!(One, Expected);

	// Symlink-skipping mode matches walkdir's default listing.
	assert_eq!(
		Walk_Files(&[Dir.clone()], false, 4),
		Hosted::Walk::FilesAny::Fn(&Dir, &[])
	);

	Scratch::Clean::Fn(&Dir);
}

struct ZeroIdentityDomain;

impl Domain for ZeroIdentityDomain {
	type Input = String;

	type Output = String;

	const ID: &'static str = "Test.ZeroIdentity";

	const VERSION: &'static str = "1";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Fp.Text(Input);

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		Ok(format!("value:{Input}"))
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		Some(Output.as_bytes().to_vec())
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		String::from_utf8(Bytes.to_vec()).ok()
	}
}

struct OverrideIdentityDomain;

impl Domain for OverrideIdentityDomain {
	type Input = String;

	type Output = String;

	const ID: &'static str = "Test.OverrideIdentity";

	const VERSION: &'static str = "1";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Input);

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		Ok(Input.clone())
	}

	fn Output_Identity(Output: &Self::Output) -> Option<Vec<u8>> {
		Some(format!("override:{Output}").into_bytes())
	}
}

struct OpaqueDomain;

impl Domain for OpaqueDomain {
	type Input = usize;

	type Output = usize;

	const ID: &'static str = "Test.OpaqueZero";

	const VERSION: &'static str = "1";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Usize(*Input);

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		Ok(*Input)
	}
}

#[derive(Clone)]
struct ConditionalInput {
	Root: PathBuf,

	Emit: bool,
}

struct ConditionalDomain;

impl Domain for ConditionalDomain {
	type Input = ConditionalInput;

	type Output = String;

	const ID: &'static str = "Test.ConditionalZero";

	const VERSION: &'static str = "1";

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Bool(Input.Emit);

		Ok(Fp)
	}

	fn Derive(
		_Input: &Self::Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		Ok(String::from("conditional"))
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		Some(Output.as_bytes().to_vec())
	}

	fn Artifacts(Input: &Self::Input, Output: &Self::Output) -> Vec<Artifact> {
		match Input.Emit {
			true => {
				vec![Artifact::New(
					Input.Root.join("conditional.txt"),
					Output.clone(),
				)]
			},

			false => Vec::new(),
		}
	}
}

#[test]
fn Output_Identity_Digests_Encode_Override_And_None() {
	let Encoded = Hosted::Digest::Bytes::Fn(b"alpha");

	assert_eq!(
		Hosted::Derivation::Digest_Output::<ZeroIdentityDomain>(
			&"alpha".to_string()
		),
		Some(Encoded.clone())
	);

	assert_eq!(
		Hosted::Derivation::Digest_Output::<OverrideIdentityDomain>(
			&"alpha".to_string()
		),
		Some(Hosted::Digest::Bytes::Fn(b"override:alpha"))
	);

	assert_eq!(Hosted::Derivation::Digest_Output::<OpaqueDomain>(&7), None);

	let At = Hosted::Derivation::Output_Identity_At("Maintain.RestFacts");

	assert_eq!(At, "derivation:Maintain.RestFacts#Output");

	assert_eq!(
		Hosted::Derivation::Output_Identity_Domain(&At),
		Some("Maintain.RestFacts")
	);

	assert_eq!(
		Hosted::Derivation::Output_Identity_Domain(
			"Target/Knowledge.redb#DerivedStateAuthority"
		),
		None
	);

	assert_eq!(
		Hosted::Derivation::Output_Identity_Domain("out/file.txt"),
		None
	);

	assert_eq!(
		Hosted::Derivation::Output_Identity_Row::<OpaqueDomain>(&7),
		None
	);

	let Row = Hosted::Derivation::Output_Identity_Row::<ZeroIdentityDomain>(
		&"alpha".to_string(),
	)
	.expect("verifiable row");

	assert_eq!(
		Row,
		Hosted::Stage::Cache::Output {
			At: Hosted::Derivation::Output_Identity_At(ZeroIdentityDomain::ID),

			Digest: Encoded,
		}
	);
}

#[test]
fn Verify_Stage_Outputs_Checks_Identity_Row_And_File_Rows_Against_Fresh_Output()
{
	let Root = Scratch::Dir::Fn("hosted-derivation", "verify-outputs");

	let Alpha = String::from("alpha");

	let Beta = String::from("beta");

	let Row =
		Hosted::Derivation::Output_Identity_Row::<ZeroIdentityDomain>(&Alpha)
			.expect("identity row");

	let State = |Output: &String, Outputs: &[Hosted::Stage::Cache::Output]| {
		Hosted::Derivation::Verify_Stage_Outputs::<ZeroIdentityDomain>(
			&Root, &Alpha, Output, Outputs,
		)
	};

	assert_eq!(
		State(&Alpha, &[Row.clone()]),
		Hosted::Stage::Cache::Output_State::Current
	);

	assert_eq!(
		State(&Beta, &[Row.clone()]),
		Hosted::Stage::Cache::Output_State::Changed
	);

	assert_eq!(State(&Alpha, &[]), Hosted::Stage::Cache::Output_State::Missing);

	let Tampered = Hosted::Stage::Cache::Output {
		At: Row.At.clone(),

		Digest: Hosted::Digest::Bytes::Fn(b"poisoned"),
	};

	assert_eq!(
		State(&Alpha, &[Tampered]),
		Hosted::Stage::Cache::Output_State::Changed
	);

	let Foreign = Hosted::Stage::Cache::Output {
		At: Hosted::Derivation::Output_Identity_At("Test.Other"),

		Digest: Row.Digest.clone(),
	};

	assert_eq!(
		State(&Alpha, &[Foreign]),
		Hosted::Stage::Cache::Output_State::Changed
	);

	let Opaque = Hosted::Stage::Cache::Output {
		At: Hosted::Derivation::Output_Identity_At(OpaqueDomain::ID),

		Digest: Hosted::Digest::Bytes::Fn(b"opaque"),
	};

	assert_eq!(
		Hosted::Derivation::Verify_Stage_Outputs::<OpaqueDomain>(
			&Root,
			&7,
			&7,
			&[Opaque]
		),
		Hosted::Stage::Cache::Output_State::Missing
	);

	let File = Root.join("conditional.txt");

	std::fs::write(&File, b"conditional").expect("write artifact");

	let File_Row = Hosted::Stage::Cache::Output {
		At: String::from("conditional.txt"),

		Digest: Hosted::Digest::File::Fn(&File).expect("file digest"),
	};

	let Input = ConditionalInput { Root: Root.clone(), Emit: true };

	assert_eq!(
		Hosted::Derivation::Verify_Stage_Outputs::<ConditionalDomain>(
			&Root,
			&Input,
			&String::from("conditional"),
			&[File_Row.clone()],
		),
		Hosted::Stage::Cache::Output_State::Current
	);

	let Identity =
		Hosted::Derivation::Output_Identity_Row::<ConditionalDomain>(
			&String::from("conditional"),
		)
		.expect("conditional identity");

	assert_eq!(
		Hosted::Derivation::Verify_Stage_Outputs::<ConditionalDomain>(
			&Root,
			&Input,
			&String::from("conditional"),
			&[Identity],
		),
		Hosted::Stage::Cache::Output_State::Changed
	);

	std::fs::write(&File, b"drifted").expect("drift artifact");

	assert_eq!(
		Hosted::Derivation::Verify_Stage_Outputs::<ConditionalDomain>(
			&Root,
			&Input,
			&String::from("conditional"),
			&[File_Row],
		),
		Hosted::Stage::Cache::Output_State::Changed
	);

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Stage_Cache_Zero_Artifact_Marker_Verifies_Output_Identity_And_Detects_Drift()
{
	let Root = Scratch::Dir::Fn("hosted-derivation", "zero-identity-cache");

	let Input = String::from("alpha");

	let Alpha = String::from("value:alpha");

	let Beta = String::from("value:beta");

	let Row =
		Hosted::Derivation::Output_Identity_Row::<ZeroIdentityDomain>(&Alpha)
			.expect("identity row");

	let Identity = Hosted::Stage::Cache::Identity::New(
		"test-derivation",
		ZeroIdentityDomain::ID,
		"Test.ZeroIdentity@1",
	)
	.With_Input("input-digest")
	.With_Configuration("configuration-digest");

	let Manager = Hosted::Stage::Cache::Manager_Of(&Root);

	let Digest = Hosted::Stage::Cache::Digest_Outputs(&[Row.clone()]);

	let Marker = Hosted::Stage::Cache::Marker::New(
		ZeroIdentityDomain::ID,
		&Identity,
		&Digest,
		vec![Row.clone()],
	);

	assert!(Hosted::Stage::Cache::Record(&Manager, &Root, &Identity, &Marker));

	let Probe = Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
		Hosted::Derivation::Verify_Stage_Outputs::<ZeroIdentityDomain>(
			&Root, &Input, &Alpha, Outputs,
		)
	});

	assert!(Probe.Is_Hit());

	assert_eq!(Probe.Why(), Hosted::Stage::Why_Rebuilt::Current);

	// Drift with the same content address and marker: the freshly derived
	// output digest differs from the recorded identity row, so the marker
	// cannot hit.
	let Drifted = Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
		Hosted::Derivation::Verify_Stage_Outputs::<ZeroIdentityDomain>(
			&Root, &Input, &Beta, Outputs,
		)
	});

	assert!(!Drifted.Is_Hit());

	assert_eq!(Drifted.Why(), Hosted::Stage::Why_Rebuilt::Output_Changed);

	// Re-recording the fresh identity heals the marker.
	let Healed =
		Hosted::Derivation::Output_Identity_Row::<ZeroIdentityDomain>(&Beta)
			.expect("healed identity row");

	let Healed_Digest = Hosted::Stage::Cache::Digest_Outputs(&[Healed.clone()]);

	let Healed_Marker = Hosted::Stage::Cache::Marker::New(
		ZeroIdentityDomain::ID,
		&Identity,
		&Healed_Digest,
		vec![Healed],
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		&Root,
		&Identity,
		&Healed_Marker
	));

	let Healed_Probe =
		Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
			Hosted::Derivation::Verify_Stage_Outputs::<ZeroIdentityDomain>(
				&Root, &Input, &Beta, Outputs,
			)
		});

	assert!(Healed_Probe.Is_Hit());

	// A poisoned identity row with a self-consistent output digest is still a
	// miss: the marker consistency check passes, the fresh output digest does
	// not.
	let Poisoned = Hosted::Stage::Cache::Output {
		At: Row.At.clone(),

		Digest: Hosted::Digest::Bytes::Fn(b"poisoned"),
	};

	let Poisoned_Digest =
		Hosted::Stage::Cache::Digest_Outputs(&[Poisoned.clone()]);

	let Poisoned_Marker = Hosted::Stage::Cache::Marker::New(
		ZeroIdentityDomain::ID,
		&Identity,
		&Poisoned_Digest,
		vec![Poisoned],
	);

	assert!(Hosted::Stage::Cache::Record(
		&Manager,
		&Root,
		&Identity,
		&Poisoned_Marker
	));

	let Poisoned_Probe =
		Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
			Hosted::Derivation::Verify_Stage_Outputs::<ZeroIdentityDomain>(
				&Root, &Input, &Beta, Outputs,
			)
		});

	assert!(!Poisoned_Probe.Is_Hit());

	assert_eq!(
		Poisoned_Probe.Why(),
		Hosted::Stage::Why_Rebuilt::Output_Changed
	);

	// An empty output list is still refused.
	let Empty = Hosted::Stage::Cache::Marker::New(
		ZeroIdentityDomain::ID,
		&Identity,
		&Hosted::Stage::Cache::Digest_Outputs(&[]),
		Vec::new(),
	);

	assert!(!Hosted::Stage::Cache::Record(&Manager, &Root, &Identity, &Empty));

	Scratch::Clean::Fn(&Root);
}

#[test]
fn Drift_Parallel_Compare_And_Input_Verification_Are_Deterministic() {
	let Root = TestSupport::Scratch::Dir::Fn("land-drift-parallel", "root");

	let Fresh_Path = Root.join("Fresh.txt");

	let Stale_Path = Root.join("Stale.txt");

	let Missing_Path = Root.join("Missing.txt");

	std::fs::write(&Fresh_Path, "fresh\n").expect("write fresh");

	std::fs::write(&Stale_Path, "old\n").expect("write stale");

	let Artifacts = vec![
		Artifact::New(&Fresh_Path, "fresh\n"),
		Artifact::New(&Stale_Path, "new\n"),
		Artifact::New(&Missing_Path, "absent\n"),
	];

	let Sequential = Hosted::Derivation::Drift::Artifact::Compare_Outputs::Fn(&Artifacts);

	assert_eq!(Sequential.len(), 3);

	assert_eq!(Sequential[0].State, Hosted::Derivation::Drift::Artifact::State::Enum::Fresh);

	assert!(matches!(
		Sequential[1].State,
		Hosted::Derivation::Drift::Artifact::State::Enum::Stale { .. }
	));

	assert!(matches!(
		Sequential[2].State,
		Hosted::Derivation::Drift::Artifact::State::Enum::Missing { .. }
	));

	let Concurrent: Vec<Vec<Hosted::Derivation::Drift::Artifact::ArtifactState::Struct>> =
		std::thread::scope(|Scope| {
			let Handles: Vec<_> = (0..4)
				.map(|_| {
					Scope.spawn(|| {
						Hosted::Derivation::Drift::Artifact::Compare_Outputs::Fn(&Artifacts)
					})
				})
				.collect();

			Handles
				.into_iter()
				.map(|Handle| Handle.join().expect("compare worker"))
				.collect()
		});

	for Each in Concurrent {
		assert_eq!(
			Each, Sequential,
			"concurrent output comparison equals the sequential pass"
		);
	}

	let Inputs = vec![
		Hosted::Certificate::DigestRow {
			Path: String::from("Fresh.txt"),

			Kind: String::from("File"),

			SHA256: Hosted::Digest::Bytes::Fn(b"fresh\n"),

			Bytes: 6,

			Policy: String::new(),
		},
		Hosted::Certificate::DigestRow {
			Path: String::from("Stale.txt"),

			Kind: String::from("File"),

			SHA256: Hosted::Digest::Bytes::Fn(b"old\n"),

			Bytes: 4,

			Policy: String::new(),
		},
		Hosted::Certificate::DigestRow {
			Path: String::from("Missing.txt"),

			Kind: String::from("File"),

			SHA256: Hosted::Digest::Bytes::Fn(b"absent\n"),

			Bytes: 7,

			Policy: String::new(),
		},
	];

	let Sequential_Findings =
		Hosted::Derivation::Drift::Input::Verify_Inputs::Fn(&Root, &Inputs, "regenerate");

	assert_eq!(
		Sequential_Findings.len(),
		2,
		"stale and missing inputs are reported: {Sequential_Findings:?}"
	);

	let Concurrent_Findings: Vec<_> = std::thread::scope(|Scope| {
		let Handles: Vec<_> = (0..4)
			.map(|_| {
				Scope.spawn(|| {
					Hosted::Derivation::Drift::Input::Verify_Inputs::Fn(
						&Root,
						&Inputs,
						"regenerate",
					)
				})
			})
			.collect();

		Handles
			.into_iter()
			.map(|Handle| Handle.join().expect("verify worker"))
			.collect()
	});

	for Each in Concurrent_Findings {
		assert_eq!(
			Each, Sequential_Findings,
			"concurrent input verification equals the sequential pass"
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Drift_Parallel_Row_Verification_Matches_Sequential_And_Repeats() {
	use bbtree::unsync::BBTreeMap;
	use Hosted::Derivation::Drift::Finding::Kind::Enum as Kind;
	use Hosted::Derivation::Drift::RowSet::{
		Struct as RowSet,
		Verify_Rows::Fn as Verify_Rows,
	};

	let mut Expected = BBTreeMap::new();

	Expected.insert(String::from("a"), String::from("alpha"));

	Expected.insert(String::from("b"), String::from("beta"));

	Expected.insert(String::from("c"), String::from("gamma"));

	let mut Actual = BBTreeMap::new();

	Actual.insert(String::from("a"), String::from("alpha"));

	Actual.insert(String::from("b"), String::from("stale"));

	Actual.insert(String::from("d"), String::from("extra"));

	let mut Same = BBTreeMap::new();

	Same.insert(String::from("x"), String::from("one"));

	let Rows = vec![
		RowSet { Table: String::from("Table.One"), Expected, Actual },
		RowSet {
			Table: String::from("Table.Two"),

			Expected: Same.clone(),

			Actual: Same,
		},
	];

	let Sequential = Verify_Rows(&Rows, "regenerate");

	assert_eq!(
		Sequential.len(),
		3,
		"stale, missing and extra rows: {Sequential:?}"
	);

	assert!(Sequential.iter().any(|Each| Each.Kind == Kind::StaleRows));

	assert!(Sequential.iter().any(|Each| Each.Kind == Kind::MissingRows));

	assert!(Sequential.iter().any(|Each| Each.Kind == Kind::ExtraRows));

	assert_eq!(Sequential, Verify_Rows(&Rows, "regenerate"));

	let Concurrent: Vec<_> = std::thread::scope(|Scope| {
		let Handles: Vec<_> = (0..4)
			.map(|_| Scope.spawn(|| Verify_Rows(&Rows, "regenerate")))
			.collect();

		Handles
			.into_iter()
			.map(|Handle| Handle.join().expect("row verify worker"))
			.collect()
	});

	for Each in Concurrent {
		assert_eq!(
			Each, Sequential,
			"concurrent row-set verification equals the sequential pass"
		);
	}
}
