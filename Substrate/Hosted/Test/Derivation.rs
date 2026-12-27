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
		atomic::{AtomicUsize, Ordering},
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
	Label:String,

	Count:usize,
}

#[derive(Clone)]
struct TextInput {
	Text:String,

	Tag:String,

	Out:PathBuf,

	Counter:Arc<AtomicUsize>,
}

struct TextDomain;

impl Domain for TextDomain {
	type Input = TextInput;

	type Output = Value;

	const ID:&'static str = "Test.Text";

	const VERSION:&'static str = "1";

	fn Fingerprint(Input:&Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);
		Fp.Text(Self::VERSION);
		Fp.Text(&Input.Text);
		Fp.Text(&Input.Tag);

		Ok(Fp)
	}

	fn Derive(
		Input:&Self::Input,
		Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		Input.Counter.fetch_add(1, Ordering::SeqCst);

		Context.Finding(
			Severity::Warning,
			"Test.Warning",
			format!("derived {}", Input.Tag),
			Some(&Input.Tag),
		);

		Ok(Value { Label:Input.Text.to_uppercase(), Count:Input.Text.len() })
	}

	fn Encode(Output:&Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes:&[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input:&Self::Input, Output:&Self::Output) -> Vec<Artifact> {
		vec![Artifact::New(Input.Out.clone(), Output.Label.clone())]
	}
}

#[derive(Clone)]
struct UpperInput {
	Upstream:TextInput,
}

struct UpperDomain;

impl Domain for UpperDomain {
	type Input = UpperInput;

	type Output = Value;

	const ID:&'static str = "Test.Upper";

	const VERSION:&'static str = "1";

	fn Fingerprint(Input:&Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);
		Fp.Text(Self::VERSION);
		Fp.Text(&Input.Upstream.Text);
		Fp.Text(&Input.Upstream.Tag);

		Ok(Fp)
	}

	fn Derive(
		Input:&Self::Input,
		Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		let Upstream = Context.Derive::<TextDomain>(&Input.Upstream)?;

		Ok(Value {
			Label:format!("{}!", Upstream.Value.Label),
			Count:Upstream.Value.Count,
		})
	}
}

struct LoopDomain;

impl Domain for LoopDomain {
	type Input = String;

	type Output = usize;

	const ID:&'static str = "Test.Loop";

	const VERSION:&'static str = "1";

	fn Fingerprint(Input:&Self::Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Input);

		Ok(Fp)
	}

	fn Derive(
		Input:&Self::Input,
		Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		let Next = Context.Derive::<LoopDomain>(Input)?;

		Ok(Next.Value + 1)
	}
}

fn input(Name:&str, Text:&str) -> TextInput {
	TextInput {
		Text:Text.to_string(),
		Tag:"one".to_string(),
		Out:Scratch::File::Fn("hosted-derivation", Name, "txt"),
		Counter:Arc::new(AtomicUsize::new(0)),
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
	assert_eq!(First.Value, Value { Label:"ABC".to_string(), Count:3 });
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
		.Derive::<UpperDomain>(&UpperInput { Upstream:Input.clone() })
		.expect("upper");

	assert_eq!(Upper.Value.Label, "ABC!");
	assert_eq!(Upper.Dependencies.len(), 1);
	assert_eq!(Upper.Dependencies[0].Domain, TextDomain::ID);
	assert_ne!(Upper.Key, Upper.Input);
	assert_eq!(Upper.Findings.len(), 1);
	assert_eq!(Upper.Certificate.Dependencies, Upper.Dependencies);
	assert_eq!(Input.Counter.load(Ordering::SeqCst), 1);

	let Again = Machine
		.Derive::<UpperDomain>(&UpperInput { Upstream:Input.clone() })
		.expect("upper cached");

	assert_eq!(Again.Cache, Cache::Memory);
	assert_eq!(Again.Key, Upper.Key);
	assert_eq!(Input.Counter.load(Ordering::SeqCst), 1);

	let Changed = input("nested-changed", "abcd");

	let Other = Machine
		.Derive::<UpperDomain>(&UpperInput { Upstream:Changed })
		.expect("upper changed");

	assert_ne!(Other.Key, Upper.Key);
	assert_eq!(Other.Value.Label, "ABCD!");
}

#[test]
fn Persistent_Store_Roundtrips_Typed_Output_Across_Machines() {
	let CacheDir = Scratch::Dir::Fn("hosted-derivation", "cache");
	let Store:Arc<dyn Store> = Arc::new(FileStore::New(CacheDir.clone()));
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
	let Store:Arc<dyn Store> = Arc::new(FileStore::New(CacheDir.clone()));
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
	Calls:Arc<std::sync::Mutex<Vec<String>>>,
}

impl Prelude for Recorder {
	fn Prepare(&self, Domain:&str) -> Result<(), Error> {
		self.Calls
			.lock()
			.unwrap_or_else(std::sync::PoisonError::into_inner)
			.push(Domain.to_string());

		Ok(())
	}
}

struct Refusing;

impl Prelude for Refusing {
	fn Prepare(&self, _Domain:&str) -> Result<(), Error> {
		Err(Error::Fn("Test.RefusingPrelude", "facts are stale"))
	}
}

#[test]
fn Prelude_Runs_Before_Every_Derivation_Attempt() {
	let Calls:Arc<std::sync::Mutex<Vec<String>>> =
		Arc::new(std::sync::Mutex::new(Vec::new()));

	let Machine =
		Machine::With_Prelude(Arc::new(Recorder { Calls:Calls.clone() }));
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
