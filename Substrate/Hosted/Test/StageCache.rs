//! # StageCache: focused checks for `Hosted::Stage::Cache`
//!
//! ## Contract
//!
//! - `Identity_Key_Changes_With_Generator_Input_And_Configuration`: the key
//!   identity changes with generator/owner version, input digest and
//!   configuration digest; an incomplete identity is refused.
//! - `Probe_Reports_Cold_Then_Hit_Then_Output_Reasons`: cold miss, recorded
//!   hit, changed output and missing output are distinguished.
//! - `Probe_Explains_Stale_Identity_From_Previous_Marker`: stale input,
//!   configuration and generator identities are explained from the previous
//!   marker, and a rewritten slot never lets the old identity hit.
//! - `Record_Refuses_A_Marker_From_Another_Identity`: a marker built for
//!   another identity is refused and never becomes a hit.
//! - `Probe_Rejects_CorruptAndPoisonedMarkers`: corrupt entry bytes, a
//!   wrongly typed payload, a foreign schema, a payload with another identity,
//!   a tampered output digest, rewritten output rows with a consistent digest,
//!   an empty output list and a marker with a mismatched output digest are
//!   misses; `Record` refuses empty or inconsistent markers and heals the slot.
//! - `Probe_Reports_MissingCorruptOutputsAndPartialRegeneration`: removing,
//!   corrupting or replacing a declared output with a directory misses; a
//!   partial regeneration recorded with an empty digest for a missing output
//!   misses; `Files_Current(&[])` and an empty recorded list are `Missing`.
//! - `Probe_Reports_InterruptedWriteAndIgnoresTempSiblings`: a stale manager
//!   temp sibling is ignored by a hit and swept by collection; an absent or
//!   truncated entry is a miss that `Record` heals; a partial sibling output
//!   never hides a missing recorded output.
//! - `Probe_Reports_EvictedEntriesAsMissAndRebuilds`: explicit eviction,
//!   clear and capacity collection make the stage miss; a re-record hits again.
//! - `Probe_Reports_UncacheableIdentity`: an incomplete or unsafe identity is
//!   uncacheable and never recorded.
//! - `Probe_Reports_DisabledCacheAndRecordRefuses`: with
//!   `LAND_REACTOR_BUILD=0` the probe is `Uncached`/`Cache_Disabled`,
//!   `Record` writes nothing and the slot stays absent.
//! - `Digest_Outputs_IsOrderSensitiveAndMatchesRecordedMarker`: the canonical
//!   output digest is deterministic, order-sensitive and matches
//!   `Hosted::Stage::Digest_Parts` over the recorded `At` and `Digest` rows.
//! - `SharedRootResolvesWorktreesAndOverride`: a linked git worktree
//!   (`.git` pointer + `commondir`) resolves the same shared cache base as the
//!   main workspace, a plain checkout resolves its own workspace, and
//!   `LAND_SHARED_CACHE` overrides the base absolutely or relative to the
//!   shared workspace.
//! - `RecordStoresObjectsAndProbeRestoreRepairsAnotherWorktreeRoot`: `Record`
//!   stores verified content-addressed objects; a second worktree root with a
//!   missing output misses on `Probe` and is repaired to a `Hit` by
//!   `Probe_Restore`; a corrupt object never restores, and re-recording heals
//!   it; `Store_Object` refuses non-canonical digests and mismatched bytes.
//! - `CollectRemovesOrphanObjectsAndRespectsLeases`: a leased entry refuses
//!   eviction and keeps its object referenced through `Collect`; after the
//!   lease drops, over-cap collection evicts the entry and its orphan object.
//! - `SweepObjectsRemovesOnlyOldUnreferencedCanonicalAndTempFiles`:
//!   `Sweep_Objects` keeps referenced and young objects, removes old
//!   unreferenced objects and stale atomic-write temp files, and leaves
//!   non-canonical names untouched.
//! - `MUST` use temporary directories only; tests serialize environment
//!   mutation through one guard and restore every value.

static SERIAL:Mutex<()> = Mutex::new(());

fn Serial_Guard() -> std::sync::MutexGuard<'static, ()> {
	SERIAL.lock().unwrap_or_else(|Each| Each.into_inner())
}

fn Temporary(Name:&str) -> PathBuf {
	static NEXT:AtomicUsize = AtomicUsize::new(0);

	let Base = std::env::temp_dir().join(format!(
		"land-stage-cache-{Name}-{}-{}",
		std::process::id(),
		NEXT.fetch_add(1, Ordering::Relaxed)
	));

	let _ = std::fs::remove_dir_all(&Base);

	std::fs::create_dir_all(&Base).expect("create temporary root");

	Base
}

fn Identity_Of(Generator:&str, Input:&str, Configuration:&str) -> Identity {
	Identity::New("test-stage", "slot", Generator)
		.With_Input(Input)
		.With_Configuration(Configuration)
}

fn Marker_Of(Identity:&Identity, Outputs:Vec<Output>) -> Marker {
	let Digest = Digest_Outputs(&Outputs);

	Marker::New("Test.Stage", Identity, &Digest, Outputs)
}

fn Output_At(At:&Path, Digest:&str) -> Output {
	Output { At:At.to_string_lossy().into_owned(), Digest:Digest.to_string() }
}

fn Manager_Of(Root:&Path) -> Manager {
	Manager::New(Root.join("cache"), Policy::Persistent())
}

fn Zero_Grace_Limits() -> Hosted::Cache::Limits {
	let mut Limits = Hosted::Cache::Limits::default();

	Limits.Max_Entries = 0;

	Limits.Max_Age = None;

	Limits.Max_Bytes = None;

	Limits.Temp_Grace = Duration::ZERO;

	Limits
}

#[test]
fn Identity_Key_Changes_With_Generator_Input_And_Configuration() {
	let _Serial = Serial_Guard();

	let Base = Identity_Of("generator/1", "input-a", "configuration-a");

	assert!(Base.Valid());

	assert!(Base.Key().is_ok());

	assert_ne!(
		Base.Key().expect("base key"),
		Identity_Of("generator/2", "input-a", "configuration-a")
			.Key()
			.expect("generator key")
	);

	assert_ne!(
		Base.Key().expect("base key"),
		Identity_Of("generator/1", "input-b", "configuration-a")
			.Key()
			.expect("input key")
	);

	assert_ne!(
		Base.Key().expect("base key"),
		Identity_Of("generator/1", "input-a", "configuration-b")
			.Key()
			.expect("configuration key")
	);

	assert!(
		Identity::New("test-stage", "slot", "generator/1")
			.With_Input("input-a")
			.Key()
			.is_err()
	);
}

#[test]
fn Probe_Reports_Cold_Then_Hit_Then_Output_Reasons() {
	let _Serial = Serial_Guard();

	let Root = Temporary("probe");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"first").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Manager = Manager_Of(&Root);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let First = Probe(&Manager, &Identity, Files_Current);

	assert!(!First.Is_Hit());

	assert_eq!(First.Cache(), Cache_Status::Miss);

	assert_eq!(First.Why(), Why_Rebuilt::Cold);

	let Marker = Marker_Of(&Identity, vec![Output_At(&At, &Digest)]);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	let Second = Probe(&Manager, &Identity, Files_Current);

	assert!(Second.Is_Hit());

	assert_eq!(Second.Cache(), Cache_Status::Hit);

	assert_eq!(Second.Why(), Why_Rebuilt::Current);

	std::fs::write(&At, b"second").expect("change output");

	let Third = Probe(&Manager, &Identity, Files_Current);

	assert_eq!(Third.Cache(), Cache_Status::Miss);

	assert_eq!(Third.Why(), Why_Rebuilt::Output_Changed);

	std::fs::remove_file(&At).expect("remove output");

	let Fourth = Probe(&Manager, &Identity, Files_Current);

	assert_eq!(Fourth.Why(), Why_Rebuilt::Output_Missing);

	// A directory at a recorded output path is never a current file output.
	std::fs::create_dir(&At).expect("directory output");

	assert_eq!(
		Probe(&Manager, &Identity, Files_Current).Why(),
		Why_Rebuilt::Output_Missing
	);

	std::fs::remove_dir(&At).expect("remove directory output");

	std::fs::write(&At, b"first").expect("restore output");

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Probe_Explains_Stale_Identity_From_Previous_Marker() {
	let _Serial = Serial_Guard();

	let Root = Temporary("stale");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"first").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Manager = Manager_Of(&Root);

	let Base = Identity_Of("generator/1", "input-a", "configuration-a");

	let Marker = Marker_Of(&Base, vec![Output_At(&At, &Digest)]);

	assert!(Record(&Manager, &Root, &Base, &Marker));

	let Input_Changed = Probe(
		&Manager,
		&Identity_Of("generator/1", "input-b", "configuration-a"),
		Files_Current,
	);

	assert_eq!(Input_Changed.Why(), Why_Rebuilt::Input_Changed);

	let Configuration_Changed = Probe(
		&Manager,
		&Identity_Of("generator/1", "input-a", "configuration-b"),
		Files_Current,
	);

	assert_eq!(
		Configuration_Changed.Why(),
		Why_Rebuilt::Configuration_Changed
	);

	let Generator_Changed = Probe(
		&Manager,
		&Identity_Of("generator/2", "input-a", "configuration-a"),
		Files_Current,
	);

	assert_eq!(Generator_Changed.Why(), Why_Rebuilt::Generator_Changed);

	// Rewriting the slot with the newer generator never lets the old identity
	// hit: it stays stale and is explained from the new marker.
	let Newer = Identity_Of("generator/2", "input-a", "configuration-a");

	let Newer_Marker = Marker_Of(&Newer, vec![Output_At(&At, &Digest)]);

	assert!(Record(&Manager, &Root, &Newer, &Newer_Marker));

	assert!(Probe(&Manager, &Newer, Files_Current).Is_Hit());

	let Stale_Base = Probe(&Manager, &Base, Files_Current);

	assert!(!Stale_Base.Is_Hit());

	assert_eq!(Stale_Base.Why(), Why_Rebuilt::Generator_Changed);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Record_Refuses_A_Marker_From_Another_Identity() {
	let _Serial = Serial_Guard();

	let Root = Temporary("mismatch");

	let Manager = Manager_Of(&Root);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let Other = Identity_Of("generator/1", "input-b", "configuration-a");

	let Marker = Marker_Of(
		&Other,
		vec![Output { At:String::from("output.txt"), Digest:String::from("digest") }],
	);

	assert!(!Record(&Manager, &Root, &Identity, &Marker));

	assert!(!Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Probe_Rejects_CorruptAndPoisonedMarkers() {
	let _Serial = Serial_Guard();

	let Root = Temporary("poison");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"current").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Manager = Manager_Of(&Root);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let Outputs = vec![Output_At(&At, &Digest)];

	let Marker = Marker_Of(&Identity, Outputs.clone());

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let Key = Identity.Key().expect("identity key");

	let Entry = Root.join("cache").join(Key.Relative_Path());

	// 1. Truncated/corrupt entry bytes are a miss, never a hit.
	std::fs::write(&Entry, b"{\"Schema\":\"land.stage-cache/1\"").expect("corrupt entry");

	let Corrupt = Probe(&Manager, &Identity, Files_Current);

	assert!(!Corrupt.Is_Hit());

	assert_eq!(Corrupt.Cache(), Cache_Status::Miss);

	assert_eq!(Corrupt.Why(), Why_Rebuilt::Cold);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	// 2. A valid envelope with a wrongly typed payload is corrupt.
	Manager
		.Write(&Key, &serde_json::json!({"not":"a marker"}))
		.expect("write wrong type");

	let Wrong_Type = Probe(&Manager, &Identity, Files_Current);

	assert!(!Wrong_Type.Is_Hit());

	assert_eq!(Wrong_Type.Why(), Why_Rebuilt::Cold);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	// 3. A marker carrying a foreign schema is refused.
	let mut Foreign = Marker.clone();

	Foreign.Schema = String::from("land.stage-cache/foreign");

	Manager.Write(&Key, &Foreign).expect("write foreign schema");

	let Foreign_Decision = Probe(&Manager, &Identity, Files_Current);

	assert!(!Foreign_Decision.Is_Hit());

	assert_eq!(Foreign_Decision.Cache(), Cache_Status::Miss);

	assert_eq!(Foreign_Decision.Why(), Why_Rebuilt::Unknown);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	// 4. A payload built for another identity written under this key is poison.
	let Other = Identity_Of("generator/2", "input-a", "configuration-a");

	let Poison = Marker_Of(&Other, Outputs.clone());

	Manager.Write(&Key, &Poison).expect("write poisoned identity");

	let Poisoned = Probe(&Manager, &Identity, Files_Current);

	assert!(!Poisoned.Is_Hit());

	assert_eq!(Poisoned.Cache(), Cache_Status::Miss);

	assert_eq!(Poisoned.Why(), Why_Rebuilt::Unknown);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	// 5. A tampered recorded output digest is refused.
	let mut Tampered_Digest = Marker.clone();

	Tampered_Digest.Output_Digest = String::from("tampered");

	Manager
		.Write(&Key, &Tampered_Digest)
		.expect("write tampered digest");

	let Tampered = Probe(&Manager, &Identity, Files_Current);

	assert!(!Tampered.Is_Hit());

	assert_eq!(Tampered.Why(), Why_Rebuilt::Unknown);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	// 6. Rewritten output rows with a self-consistent digest still miss when
	// the recorded digest does not match the current output bytes.
	let mut Rewritten = Marker.clone();

	Rewritten.Outputs[0].Digest = String::from("another-digest");

	Rewritten.Output_Digest = Digest_Outputs(&Rewritten.Outputs);

	Manager.Write(&Key, &Rewritten).expect("write rewritten rows");

	let Rewritten_Decision = Probe(&Manager, &Identity, Files_Current);

	assert!(!Rewritten_Decision.Is_Hit());

	assert_eq!(Rewritten_Decision.Cache(), Cache_Status::Miss);

	assert_eq!(Rewritten_Decision.Why(), Why_Rebuilt::Output_Changed);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	// 7. An empty output list written directly (legacy or poisoned) never hits.
	let Empty = Marker::New("Test.Stage", &Identity, &Digest_Outputs(&[]), Vec::new());

	Manager.Write(&Key, &Empty).expect("write empty marker");

	let Empty_Decision = Probe(&Manager, &Identity, Files_Current);

	assert!(!Empty_Decision.Is_Hit());

	assert_eq!(Empty_Decision.Cache(), Cache_Status::Miss);

	assert_eq!(Empty_Decision.Why(), Why_Rebuilt::Output_Missing);

	// 8. Record refuses empty outputs and a mismatched output digest.
	assert!(!Record(&Manager, &Root, &Identity, &Empty));

	let Mismatched = Marker::New(
		"Test.Stage",
		&Identity,
		"not-the-output-digest",
		Outputs.clone(),
	);

	assert!(!Record(&Manager, &Root, &Identity, &Mismatched));

	// 9. A valid record heals the slot.
	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Probe_Reports_MissingCorruptOutputsAndPartialRegeneration() {
	let _Serial = Serial_Guard();

	let Root = Temporary("partial");

	let First = Root.join("first.txt");

	let Second = Root.join("second.txt");

	std::fs::write(&First, b"alpha").expect("write first output");

	std::fs::write(&Second, b"beta").expect("write second output");

	let First_Digest = Hosted::Digest::File::Fn(&First).expect("digest first");

	let Second_Digest = Hosted::Digest::File::Fn(&Second).expect("digest second");

	let Manager = Manager_Of(&Root);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let Outputs = vec![
		Output_At(&First, &First_Digest),
		Output_At(&Second, &Second_Digest),
	];

	let Marker = Marker_Of(&Identity, Outputs);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	// Missing one declared output is a miss, never a hit on the surviving one.
	std::fs::remove_file(&Second).expect("remove second output");

	let Missing = Probe(&Manager, &Identity, Files_Current);

	assert!(!Missing.Is_Hit());

	assert_eq!(Missing.Cache(), Cache_Status::Miss);

	assert_eq!(Missing.Why(), Why_Rebuilt::Output_Missing);

	std::fs::write(&Second, b"beta").expect("restore second output");

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	// Corrupt bytes in a declared output are a changed output.
	std::fs::write(&Second, b"BETA").expect("corrupt second output");

	let Changed = Probe(&Manager, &Identity, Files_Current);

	assert!(!Changed.Is_Hit());

	assert_eq!(Changed.Why(), Why_Rebuilt::Output_Changed);

	// A directory at a declared output path is missing, not current.
	std::fs::remove_file(&First).expect("remove first output");

	std::fs::create_dir(&First).expect("directory at first output");

	let Directory = Probe(&Manager, &Identity, Files_Current);

	assert!(!Directory.Is_Hit());

	assert_eq!(Directory.Why(), Why_Rebuilt::Output_Missing);

	std::fs::remove_dir(&First).expect("remove output directory");

	std::fs::write(&First, b"alpha").expect("restore first output");

	// A partial regeneration recorded with an empty digest for the missing
	// output must miss instead of omitting the declaration.
	std::fs::remove_file(&Second).expect("remove second output again");

	let Sentinel = vec![
		Output_At(&First, &First_Digest),
		Output { At:Second.to_string_lossy().into_owned(), Digest:String::new() },
	];

	let Sentinel_Marker = Marker_Of(&Identity, Sentinel);

	assert!(Record(&Manager, &Root, &Identity, &Sentinel_Marker));

	let Sentinel_Decision = Probe(&Manager, &Identity, Files_Current);

	assert!(!Sentinel_Decision.Is_Hit());

	assert_eq!(Sentinel_Decision.Why(), Why_Rebuilt::Output_Missing);

	// An empty recorded output list proves nothing and is missing for both
	// the plain-file checker and the probe.
	assert_eq!(Files_Current(&[]), Output_State::Missing);

	// Recording the original two-output marker while the second output is
	// absent still misses, and recreating the output restores the hit.
	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert_eq!(
		Probe(&Manager, &Identity, Files_Current).Why(),
		Why_Rebuilt::Output_Missing
	);

	std::fs::write(&Second, b"beta").expect("recreate second output");

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Probe_Reports_InterruptedWriteAndIgnoresTempSiblings() {
	let _Serial = Serial_Guard();

	let Root = Temporary("interrupted");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"first").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Manager = Manager::New(
		Root.join("cache"),
		Policy::Persistent().With_Limits(Zero_Grace_Limits()),
	);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let Marker = Marker_Of(&Identity, vec![Output_At(&At, &Digest)]);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	let Key = Identity.Key().expect("identity key");

	let Entry = Root.join("cache").join(Key.Relative_Path());

	let Parent = Entry.parent().expect("entry parent").to_path_buf();

	let Temp_Entry = Parent.join(format!(
		"{}interrupted.tmp",
		Hosted::Cache::Manager::Temp_Prefix
	));

	// A stale temp sibling from an interrupted write is ignored by the hit and
	// removed by guarded collection while the published entry survives.
	std::fs::write(&Temp_Entry, b"{\"partial\":").expect("write temp sibling");

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let Collected = Manager.Collect();

	assert_eq!(Collected.Temps_Removed, 1);

	assert!(!Temp_Entry.exists());

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	// An interrupted publish that never renamed the temp leaves no entry: the
	// stage is cold and the stale temp is collected.
	std::fs::remove_file(&Entry).expect("remove published entry");

	std::fs::write(&Temp_Entry, b"partial").expect("write temp sibling");

	let Absent = Probe(&Manager, &Identity, Files_Current);

	assert!(!Absent.Is_Hit());

	assert_eq!(Absent.Cache(), Cache_Status::Miss);

	assert_eq!(Absent.Why(), Why_Rebuilt::Cold);

	let _ = Manager.Collect();

	assert!(!Temp_Entry.exists());

	// A truncated target entry is corrupt and misses; recording heals it.
	assert!(Record(&Manager, &Root, &Identity, &Marker));

	std::fs::write(&Entry, b"{\"Schema\":\"land.stage-cache/1\"").expect("truncate entry");

	let Truncated = Probe(&Manager, &Identity, Files_Current);

	assert!(!Truncated.Is_Hit());

	assert_eq!(Truncated.Why(), Why_Rebuilt::Cold);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	// A partial sibling output write never hides a missing recorded output.
	let Output_Temp = Root.join("output.txt.tmp");

	std::fs::write(&Output_Temp, b"partial").expect("write partial output");

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	std::fs::remove_file(&At).expect("remove recorded output");

	let Missing = Probe(&Manager, &Identity, Files_Current);

	assert!(!Missing.Is_Hit());

	assert_eq!(Missing.Why(), Why_Rebuilt::Output_Missing);

	std::fs::remove_file(&Output_Temp).expect("remove partial output");

	std::fs::write(&At, b"first").expect("restore output");

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Probe_Reports_EvictedEntriesAsMissAndRebuilds() {
	let _Serial = Serial_Guard();

	let Root = Temporary("evict");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"first").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Manager = Manager_Of(&Root);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let Marker = Marker_Of(&Identity, vec![Output_At(&At, &Digest)]);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let Key = Identity.Key().expect("identity key");

	assert_eq!(Manager.Evict(&Key), Evict::Removed);

	let Evicted = Probe(&Manager, &Identity, Files_Current);

	assert!(!Evicted.Is_Hit());

	assert_eq!(Evicted.Why(), Why_Rebuilt::Cold);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let Cleared = Manager.Clear();

	assert_eq!(Cleared.Cleared, 1);

	assert_eq!(Cleared.Entries, 0);

	let Cleared_Decision = Probe(&Manager, &Identity, Files_Current);

	assert!(!Cleared_Decision.Is_Hit());

	assert_eq!(Cleared_Decision.Why(), Why_Rebuilt::Cold);

	// Capacity collection evicts the oldest stage slot; the newest stays hit.
	let mut Limits = Hosted::Cache::Limits::default();

	Limits.Max_Entries = 1;

	Limits.Max_Age = None;

	Limits.Max_Bytes = None;

	let Capacity = Manager::New(
		Root.join("capacity"),
		Policy::Persistent().With_Limits(Limits),
	);

	let First = Identity::New("test-stage", "first", "generator/1")
		.With_Input("input-a")
		.With_Configuration("configuration-a");

	let Second = Identity::New("test-stage", "second", "generator/1")
		.With_Input("input-a")
		.With_Configuration("configuration-a");

	let First_Marker = Marker_Of(&First, vec![Output_At(&At, &Digest)]);

	let Second_Marker = Marker_Of(&Second, vec![Output_At(&At, &Digest)]);

	Capacity
		.Write_At(&First.Key().expect("first key"), &First_Marker, 1_000)
		.expect("write first stage");

	Capacity
		.Write_At(&Second.Key().expect("second key"), &Second_Marker, 2_000)
		.expect("write second stage");

	let After = Capacity.Collect_At(3_000);

	assert_eq!(After.Entries, 1);

	assert_eq!(After.Evicted, 1);

	let Evicted_First = Probe(&Capacity, &First, Files_Current);

	assert!(!Evicted_First.Is_Hit());

	assert_eq!(Evicted_First.Why(), Why_Rebuilt::Cold);

	assert!(Probe(&Capacity, &Second, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Probe_Reports_UncacheableIdentity() {
	let _Serial = Serial_Guard();

	let Root = Temporary("uncacheable");

	let Manager = Manager_Of(&Root);

	let Incomplete = Identity::New("test-stage", "slot", "generator/1")
		.With_Input("input-a");

	assert!(!Incomplete.Valid());

	let Decision = Probe(&Manager, &Incomplete, Files_Current);

	assert!(!Decision.Is_Hit());

	assert_eq!(Decision.Cache(), Cache_Status::Miss);

	assert_eq!(Decision.Why(), Why_Rebuilt::Uncacheable);

	assert!(!Record(
		&Manager,
		&Root,
		&Incomplete,
		&Marker::New("Test.Stage", &Incomplete, "digest", Vec::new()),
	));

	let Bad_Namespace = Identity::New("Bad/Namespace", "slot", "generator/1")
		.With_Input("input-a")
		.With_Configuration("configuration-a");

	assert_eq!(
		Probe(&Manager, &Bad_Namespace, Files_Current).Why(),
		Why_Rebuilt::Uncacheable
	);

	let Bad_Name = Identity::New("test-stage", "slot\0bad", "generator/1")
		.With_Input("input-a")
		.With_Configuration("configuration-a");

	assert_eq!(
		Probe(&Manager, &Bad_Name, Files_Current).Why(),
		Why_Rebuilt::Uncacheable
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Probe_Reports_DisabledCacheAndRecordRefuses() {
	let _Serial = Serial_Guard();

	let Root = Temporary("disabled");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"first").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Manager = Manager_Of(&Root);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let Marker = Marker_Of(&Identity, vec![Output_At(&At, &Digest)]);

	let Saved = std::env::var_os("LAND_REACTOR_BUILD");

	let _Restore = Environment_Restore {
		Name:"LAND_REACTOR_BUILD",

		Saved:Saved.clone(),
	};

	// SAFETY: every test in this binary holds Serial_Guard and the RAII guard
	// restores the exact previous value before the next test can run.
	unsafe {
		std::env::set_var("LAND_REACTOR_BUILD", "0");
	}

	let Disabled = Probe(&Manager, &Identity, Files_Current);

	assert!(!Disabled.Is_Hit());

	assert_eq!(Disabled.Cache(), Cache_Status::Uncached);

	assert_eq!(Disabled.Why(), Why_Rebuilt::Cache_Disabled);

	assert!(!Record(&Manager, &Root, &Identity, &Marker));

	let Key = Identity.Key().expect("identity key");

	assert_eq!(Manager.Read::<Marker>(&Key), Read::Miss);

	drop(_Restore);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Digest_Outputs_IsOrderSensitiveAndMatchesRecordedMarker() {
	let _Serial = Serial_Guard();

	let First = Output { At:String::from("a"), Digest:String::from("1") };

	let Second = Output { At:String::from("b"), Digest:String::from("2") };

	let Forward = vec![First.clone(), Second.clone()];

	let Reverse = vec![Second, First];

	assert_eq!(Digest_Outputs(&Forward), Digest_Outputs(&Forward));

	assert_ne!(Digest_Outputs(&Forward), Digest_Outputs(&Reverse));

	assert_eq!(Digest_Outputs(&[]), Digest_Outputs(&[]));

	assert_eq!(
		Digest_Outputs(&Forward),
		Hosted::Stage::Digest_Parts(&["a\t1", "b\t2"])
	);
}

#[test]
fn SharedRootResolvesWorktreesAndOverride() {
	let _Serial = Serial_Guard();

	let Base = Temporary("shared-root");

	let Main = Base.join("Main");

	let Linked = Base.join("Linked");

	std::fs::create_dir_all(Main.join(".git").join("worktrees").join("wt"))
		.expect("main git directory");

	std::fs::create_dir_all(&Linked).expect("linked worktree directory");

	std::fs::write(
		Main.join("Cargo.toml"),
		"[workspace]\nmembers = []\n",
	)
	.expect("main manifest");

	std::fs::write(
		Linked.join("Cargo.toml"),
		"[workspace]\nmembers = []\n",
	)
	.expect("linked manifest");

	std::fs::write(Main.join(".git/worktrees/wt/commondir"), "../..\n")
		.expect("commondir");

	std::fs::write(
		Linked.join(".git"),
		format!("gitdir: {}\n", Main.join(".git/worktrees/wt").display()),
	)
	.expect("gitdir pointer");

	let Main = Hosted::File::Canonical::Fn(&Main);

	let Expected = Main.join("Target").join("build-reactor");

	assert_eq!(Hosted::Cache::Shared::Root(&Linked), Expected);

	assert_eq!(Hosted::Cache::Shared::Root(&Main), Expected);

	assert_eq!(
		Hosted::Stage::Cache::Manager_Of(&Main).Root(),
		Hosted::Stage::Cache::Manager_Of(&Linked).Root()
	);

	let Saved = std::env::var_os("LAND_SHARED_CACHE");

	let _Restore = Environment_Restore { Name:"LAND_SHARED_CACHE", Saved };

	let Override = Base.join("shared-override");

	// SAFETY: every test in this binary holds Serial_Guard and the RAII guard
	// restores the exact previous value before the next test can run.
	unsafe {
		std::env::set_var("LAND_SHARED_CACHE", &Override);
	}

	assert_eq!(Hosted::Cache::Shared::Root(&Linked), Override);

	unsafe {
		std::env::set_var("LAND_SHARED_CACHE", "relative-cache");
	}

	assert_eq!(Hosted::Cache::Shared::Root(&Linked), Main.join("relative-cache"));

	drop(_Restore);

	let _ = std::fs::remove_dir_all(&Base);
}

#[test]
fn RecordStoresObjectsAndProbeRestoreRepairsAnotherWorktreeRoot() {
	let _Serial = Serial_Guard();

	let Base = Temporary("restore");

	let Workspace = Base.join("Workspace");

	let First_Root = Workspace.join("First");

	let Second_Root = Workspace.join("Second");

	std::fs::create_dir_all(&First_Root).expect("first root");

	std::fs::create_dir_all(&Second_Root).expect("second root");

	std::fs::write(
		Workspace.join("Cargo.toml"),
		"[workspace]\nmembers = []\n",
	)
	.expect("workspace manifest");

	let At = "Element/Common/Generated.ts";

	let Content = b"export const Generated: number = 1;\n";

	let First_Output = First_Root.join(At);

	std::fs::create_dir_all(First_Output.parent().expect("output parent"))
		.expect("output directory");

	std::fs::write(&First_Output, Content).expect("write output");

	let Digest = Hosted::Digest::Bytes::Fn(Content);

	let Manager = Hosted::Stage::Cache::Manager_Of(&First_Root);

	let Other = Hosted::Stage::Cache::Manager_Of(&Second_Root);

	assert_eq!(Manager.Root(), Other.Root());

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let Outputs = vec![Output { At:At.to_string(), Digest:Digest.clone() }];

	let Marker = Marker_Of(&Identity, Outputs);

	assert!(Record(&Manager, &First_Root, &Identity, &Marker));

	assert_eq!(Read_Object(&Manager, &Digest).as_deref(), Some(Content.as_slice()));

	assert!(Manager.Root().join(Objects_Directory).join(&Digest).is_file());

	let Second_Output = Second_Root.join(At);

	assert_eq!(Files_Current_At(&Second_Root, &Marker.Outputs), Output_State::Missing);

	let Missing = Probe(&Other, &Identity, |Outputs| {
		Files_Current_At(&Second_Root, Outputs)
	});

	assert_eq!(Missing.Why(), Why_Rebuilt::Output_Missing);

	let Restored = Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
		Files_Current_At(&Second_Root, Outputs)
	});

	assert!(Restored.Is_Hit());

	assert_eq!(std::fs::read(&Second_Output).expect("restored output"), Content);

	// A corrupt object never restores and never hits.
	std::fs::write(Manager.Root().join(Objects_Directory).join(&Digest), b"poisoned")
		.expect("corrupt object");

	std::fs::remove_file(&Second_Output).expect("remove restored output");

	assert_eq!(Read_Object(&Other, &Digest), None);

	let Corrupt = Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
		Files_Current_At(&Second_Root, Outputs)
	});

	assert!(!Corrupt.Is_Hit());

	assert_eq!(Corrupt.Why(), Why_Rebuilt::Output_Missing);

	assert!(!Second_Output.exists());

	// Re-recording heals the corrupt object; restore hits again.
	assert!(Record(&Manager, &First_Root, &Identity, &Marker));

	assert!(Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
		Files_Current_At(&Second_Root, Outputs)
	})
	.Is_Hit());

	assert_eq!(std::fs::read(&Second_Output).expect("healed output"), Content);

	// The object store refuses a non-canonical digest or mismatched bytes.
	assert!(!Store_Object(&Manager, "not-a-digest", Content));

	assert!(!Store_Object(&Manager, &Digest, b"other"));

	let _ = std::fs::remove_dir_all(&Base);
}

#[test]
fn CollectRemovesOrphanObjectsAndRespectsLeases() {
	let _Serial = Serial_Guard();

	let Root = Temporary("collect");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"content").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Limits = Hosted::Cache::Limits {
		Max_Entries:0,
		Max_Age:None,
		Max_Bytes:Some(1),
		Temp_Grace:Duration::ZERO,
		..Hosted::Cache::Limits::default()
	};

	let Manager = Manager::New(
		Root.join("cache"),
		Policy::Persistent().With_Limits(Limits),
	);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let Marker = Marker_Of(&Identity, vec![Output_At(&At, &Digest)]);

	// Record writes the marker and object, then collects; the just-recorded
	// slot is protected from the 1-byte object cap.
	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Manager.Root().join(Objects_Directory).join(&Digest).is_file());

	let Key = Identity.Key().expect("identity key");

	// A leased entry refuses eviction and keeps its object referenced.
	let Lease = Manager.Lease(&Key).expect("slot lease");

	assert_eq!(Manager.Evict(&Key), Evict::Refused_Leased);

	let Collected = Collect(&Manager, None);

	assert_eq!(Collected.Entries, 1);

	assert!(Manager.Root().join(Objects_Directory).join(&Digest).is_file());

	drop(Lease);

	// Unleased over-cap collection evicts the entry and its orphan object.
	let Collected = Collect(&Manager, None);

	assert_eq!(Collected.Entries, 0);

	assert!(!Manager.Root().join(Objects_Directory).join(&Digest).exists());

	assert!(!Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SweepObjectsRemovesOnlyOldUnreferencedCanonicalAndTempFiles() {
	let _Serial = Serial_Guard();

	let Root = Temporary("sweep-objects");

	let Manager = Manager_Of(&Root);

	let Objects = Manager.Root().join(Objects_Directory);

	std::fs::create_dir_all(&Objects).expect("objects directory");

	let Referenced_Bytes = b"referenced";

	let Referenced = Hosted::Digest::Bytes::Fn(Referenced_Bytes);

	let Orphan_Bytes = b"orphan";

	let Orphan = Hosted::Digest::Bytes::Fn(Orphan_Bytes);

	let Young_Bytes = b"young";

	let Young = Hosted::Digest::Bytes::Fn(Young_Bytes);

	assert!(Store_Object(&Manager, &Referenced, Referenced_Bytes));

	assert!(Store_Object(&Manager, &Orphan, Orphan_Bytes));

	assert!(Store_Object(&Manager, &Young, Young_Bytes));

	let Old = std::time::SystemTime::now() - Duration::from_secs(600);

	std::fs::OpenOptions::new()
		.write(true)
		.open(Objects.join(&Orphan))
		.expect("open orphan")
		.set_modified(Old)
		.expect("age orphan");

	let Stale_Temp = Objects.join(".stale.123.456.tmp");

	std::fs::write(&Stale_Temp, b"stale").expect("write stale temp");

	std::fs::OpenOptions::new()
		.write(true)
		.open(&Stale_Temp)
		.expect("open stale temp")
		.set_modified(Old)
		.expect("age stale temp");

	let Non_Canonical = Objects.join("not-a-digest");

	std::fs::write(&Non_Canonical, b"other").expect("write non-canonical");

	let mut Referenced_Set = std::collections::BTreeSet::new();

	Referenced_Set.insert(Referenced.clone());

	let Removed = Sweep_Objects(
		&Manager,
		&Referenced_Set,
		Duration::from_secs(300),
	);

	assert_eq!(2, Removed);

	assert!(Objects.join(&Referenced).is_file());

	assert!(Objects.join(&Young).is_file());

	assert!(!Objects.join(&Orphan).exists());

	assert!(!Stale_Temp.exists());

	assert!(Non_Canonical.is_file());

	let _ = std::fs::remove_dir_all(&Root);
}

struct Environment_Restore {
	Name:&'static str,

	Saved:Option<std::ffi::OsString>,
}

impl Drop for Environment_Restore {
	fn drop(&mut self) {
		// SAFETY: callers hold Serial_Guard and restore the observed value.
		unsafe {
			match &self.Saved {
				Some(Value) => std::env::set_var(self.Name, Value.as_os_str()),

				None => std::env::remove_var(self.Name),
			}
		}
	}
}

use std::{
	path::{Path, PathBuf},
	sync::{
		Mutex,
		atomic::{AtomicUsize, Ordering},
	},
	time::Duration,
};

use Hosted::Cache::{
	Manager::{Evict, Manager, Read},
	Policy::Struct as Policy,
};
use Hosted::Stage::Cache::{
	Collect,
	Digest_Outputs,
	Files_Current,
	Files_Current_At,
	Identity,
	Marker,
	Objects_Directory,
	Output,
	Output_State,
	Probe,
	Probe_Restore,
	Read_Object,
	Record,
	Sweep_Objects,
	Store_Object,
};
use Hosted::Stage::{Cache_Status, Why_Rebuilt};
