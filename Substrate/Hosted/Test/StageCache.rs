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
//! - `Probe_Rejects_CorruptAndPoisonedMarkers`: corrupt entry bytes, a wrongly
//!   typed payload, a foreign schema, a payload with another identity, a
//!   tampered output digest, rewritten output rows with a consistent digest, an
//!   empty output list and a marker with a mismatched output digest are misses;
//!   `Record` refuses empty or inconsistent markers and heals the slot.
//! - `Probe_Reports_MissingCorruptOutputsAndPartialRegeneration`: removing,
//!   corrupting or replacing a declared output with a directory misses; a
//!   partial regeneration recorded with an empty digest for a missing output
//!   misses; `Files_Current(&[])` and an empty recorded list are `Missing`.
//! - `Probe_Reports_InterruptedWriteAndIgnoresTempSiblings`: a stale manager
//!   temp sibling is ignored by a hit and swept by collection; an absent or
//!   truncated entry is a miss that `Record` heals; a partial sibling output
//!   never hides a missing recorded output.
//! - `Probe_Reports_EvictedEntriesAsMissAndRebuilds`: explicit eviction, clear
//!   and capacity collection make the stage miss; a re-record hits again.
//! - `Probe_Reports_UncacheableIdentity`: an incomplete or unsafe identity is
//!   uncacheable and never recorded.
//! - `Probe_Reports_DisabledCacheAndRecordRefuses`: with `LAND_REACTOR_BUILD=0`
//!   the probe is `Uncached`/`Cache_Disabled`, `Record` writes nothing and the
//!   slot stays absent.
//! - `Digest_Outputs_IsOrderSensitiveAndMatchesRecordedMarker`: the canonical
//!   output digest is deterministic, order-sensitive and matches
//!   `Hosted::Stage::Digest_Parts` over the recorded `At` and `Digest` rows.
//! - `SharedRootResolvesWorktreesAndOverride`: a linked git worktree (`.git`
//!   pointer + `commondir`) resolves the same shared cache base as the main
//!   workspace, a plain checkout resolves its own workspace, and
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
//! - `RecordStoresDirectoryManifestAndRestoresAnotherWorktreeRoot`: a directory
//!   output is stored as its verified `Hosted::Digest::Tree::Manifest` at
//!   `trees/<tree-digest>` plus child file objects; another worktree root
//!   misses on `Probe` and is repaired to a `Hit` by `Probe_Restore`; a
//!   tampered page is repaired; a stale extra file, corrupt child object or
//!   corrupt manifest never hits; re-recording heals both objects.
//! - `RecordStoresSectionBytesAndProbeRestoreUsesSectionHook`: a
//!   `Target/Knowledge.redb#...` section output is stored as verified canonical
//!   bytes; `Probe_Restore` never restores sections without a hook;
//!   `Probe_Restore_With` passes the verified bytes to the section hook and
//!   hits only when the hook restores the section; corrupt objects skip the
//!   hook, mismatched reader bytes store nothing, and virtual derivation
//!   identity rows are never read, stored or restored.
//! - `RecordStoresFileSectionSelectorAndRestoresWholeFile`: a `file#Selector`
//!   output is stored and restored as the whole file at the path before `#`,
//!   and a corrupt object never restores.
//! - `CollectKeepsDirectoryChildrenAndSectionObjects`: collection keeps the
//!   referenced directory manifest, its child file objects and section objects
//!   while the marker is leased, sweeps an unreferenced orphan, and removes the
//!   manifest, children and section object once the entry is evicted.
//! - `SweepTreesRemovesOnlyOldUnreferencedManifests`: `Sweep_Trees` keeps
//!   referenced and young manifests, removes old unreferenced manifests and
//!   stale temp files, and leaves non-canonical names untouched.
//! - `OutputsCurrentAtChecksFilesFileSectionsAndDirectories`: the generic
//!   checker accepts current file, file-section and directory rows, reports
//!   changed/missing states, and returns `Missing` for section/virtual rows it
//!   cannot verify.
//! - `CollectWithDeadRespectsLeasesKeepAndVirtualReportObjectRetention`: a
//!   verification report marker with a virtual report output keeps its report
//!   object alive through `Collect`; a `Collect_With_Dead` predicate refuses a
//!   leased slot and a `Keep` slot, then evicts the unleased/unkept marker and
//!   sweeps the now-unreferenced report object with zero temp grace.
//! - `CollectWithDeadKeepsMultiOutputVirtualReportObjects`: a two-output
//!   scenario-style marker (pass virtual row + `ScenarioReport` virtual row)
//!   keeps its stored report object through `Collect` and through leased/Keep
//!   `Collect_With_Dead` passes, then evicts the marker and sweeps the report
//!   object after lease release and without Keep.
//! - `CollectWithDeadKeepSlotDoesNotBlockOtherDeadEntries`: with two entries
//!   whose Dead predicate is true, `Keep` protects only the kept slot; the
//!   other dead entry and its zero-grace object are removed, and the kept
//!   entry/object survive until a later unkept `Collect_With_Dead`.
//! - `CollectWithDeadRespectsLeaseAndKeepTogether`: three entries all matching
//!   the Dead predicate; a held lease and `Keep` protect their two slots while
//!   the third is removed with its zero-grace object; releasing the lease lets
//!   the next kept pass remove the formerly leased slot, and an unkept pass
//!   removes the final kept slot/object.
//! - `MUST` use temporary directories only; tests serialize environment
//!   mutation through one guard and restore every value.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

fn Temporary(Name: &str) -> PathBuf {
	static NEXT: AtomicUsize = AtomicUsize::new(0);

	TestSupport::Scratch::Dir::Fn(
		"land-stage-cache",
		&format!("{Name}-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
	)
}

fn Identity_Of(Generator: &str, Input: &str, Configuration: &str) -> Identity {
	Identity::New("test-stage", "slot", Generator)
		.With_Input(Input)
		.With_Configuration(Configuration)
}

fn Marker_Of(Identity: &Identity, Outputs: Vec<Output>) -> Marker {
	let Digest = Digest_Outputs(&Outputs);

	Marker::New("Test.Stage", Identity, &Digest, Outputs)
}

fn Output_At(At: &Path, Digest: &str) -> Output {
	Output { At: At.to_string_lossy().into_owned(), Digest: Digest.to_string() }
}

fn Manager_Of(Root: &Path) -> Manager {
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
	let _Serial = TestSupport::Serial::Fn();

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
	let _Serial = TestSupport::Serial::Fn();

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
	let _Serial = TestSupport::Serial::Fn();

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

	assert_eq!(Configuration_Changed.Why(), Why_Rebuilt::Configuration_Changed);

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
	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("mismatch");

	let Manager = Manager_Of(&Root);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let Other = Identity_Of("generator/1", "input-b", "configuration-a");

	let Marker = Marker_Of(
		&Other,
		vec![Output {
			At: String::from("output.txt"),
			Digest: String::from("digest"),
		}],
	);

	assert!(!Record(&Manager, &Root, &Identity, &Marker));

	assert!(!Probe(&Manager, &Identity, Files_Current).Is_Hit());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Probe_Rejects_CorruptAndPoisonedMarkers() {
	let _Serial = TestSupport::Serial::Fn();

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
	std::fs::write(&Entry, b"{\"Schema\":\"land.stage-cache/1\"")
		.expect("corrupt entry");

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

	Manager.Write(&Key, &Tampered_Digest).expect("write tampered digest");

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
	let Empty =
		Marker::New("Test.Stage", &Identity, &Digest_Outputs(&[]), Vec::new());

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
	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("partial");

	let First = Root.join("first.txt");

	let Second = Root.join("second.txt");

	std::fs::write(&First, b"alpha").expect("write first output");

	std::fs::write(&Second, b"beta").expect("write second output");

	let First_Digest = Hosted::Digest::File::Fn(&First).expect("digest first");

	let Second_Digest =
		Hosted::Digest::File::Fn(&Second).expect("digest second");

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

		Output {
			At: Second.to_string_lossy().into_owned(),

			Digest: String::new(),
		},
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

	let _Serial = TestSupport::Serial::Fn();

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

	std::fs::write(&Entry, b"{\"Schema\":\"land.stage-cache/1\"")
		.expect("truncate entry");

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

	let _Serial = TestSupport::Serial::Fn();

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

	let _Serial = TestSupport::Serial::Fn();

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

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("disabled");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"first").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Manager = Manager_Of(&Root);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let Marker = Marker_Of(&Identity, vec![Output_At(&At, &Digest)]);

	let Saved = std::env::var_os("LAND_REACTOR_BUILD");

	let _Restore = Environment_Restore {
		Name: "LAND_REACTOR_BUILD",

		Saved: Saved.clone(),
	};

	// SAFETY: every test in this binary holds TestSupport::Serial::Fn and the
	// RAII guard restores the exact previous value before the next test can
	// run.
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

	let _Serial = TestSupport::Serial::Fn();

	let First = Output { At: String::from("a"), Digest: String::from("1") };

	let Second = Output { At: String::from("b"), Digest: String::from("2") };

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

	let _Serial = TestSupport::Serial::Fn();

	let Base = Temporary("shared-root");

	let Main = Base.join("Main");

	let Linked = Base.join("Linked");

	std::fs::create_dir_all(Main.join(".git").join("worktrees").join("wt"))
		.expect("main git directory");

	std::fs::create_dir_all(&Linked).expect("linked worktree directory");

	std::fs::write(Main.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.expect("main manifest");

	std::fs::write(Linked.join("Cargo.toml"), "[workspace]\nmembers = []\n")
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

	let _Restore = Environment_Restore { Name: "LAND_SHARED_CACHE", Saved };

	let Override = Base.join("shared-override");

	// SAFETY: every test in this binary holds TestSupport::Serial::Fn and the
	// RAII guard restores the exact previous value before the next test can
	// run.
	unsafe {
		std::env::set_var("LAND_SHARED_CACHE", &Override);
	}

	assert_eq!(Hosted::Cache::Shared::Root(&Linked), Override);

	unsafe {
		std::env::set_var("LAND_SHARED_CACHE", "relative-cache");
	}

	assert_eq!(
		Hosted::Cache::Shared::Root(&Linked),

		Main.join("relative-cache")
	);

	drop(_Restore);

	let _ = std::fs::remove_dir_all(&Base);
}

#[test]
fn RecordStoresObjectsAndProbeRestoreRepairsAnotherWorktreeRoot() {

	let _Serial = TestSupport::Serial::Fn();

	let Base = Temporary("restore");

	let Workspace = Base.join("Workspace");

	let First_Root = Workspace.join("First");

	let Second_Root = Workspace.join("Second");

	std::fs::create_dir_all(&First_Root).expect("first root");

	std::fs::create_dir_all(&Second_Root).expect("second root");

	std::fs::write(Workspace.join("Cargo.toml"), "[workspace]\nmembers = []\n")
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

	let Outputs = vec![Output { At: At.to_string(), Digest: Digest.clone() }];

	let Marker = Marker_Of(&Identity, Outputs);

	assert!(Record(&Manager, &First_Root, &Identity, &Marker));

	assert_eq!(
		Read_Object(&Manager, &Digest).as_deref(),

		Some(Content.as_slice())
	);

	assert!(Manager.Root().join(Objects_Directory).join(&Digest).is_file());

	let Second_Output = Second_Root.join(At);

	assert_eq!(
		Files_Current_At(&Second_Root, &Marker.Outputs),

		Output_State::Missing
	);

	let Missing = Probe(&Other, &Identity, |Outputs| {
		Files_Current_At(&Second_Root, Outputs)
	});

	assert_eq!(Missing.Why(), Why_Rebuilt::Output_Missing);

	let Restored = Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
		Files_Current_At(&Second_Root, Outputs)
	});

	assert!(Restored.Is_Hit());

	assert_eq!(
		std::fs::read(&Second_Output).expect("restored output"),

		Content
	);

	// A corrupt object never restores and never hits.
	std::fs::write(
		Manager.Root().join(Objects_Directory).join(&Digest),

		b"poisoned",
	)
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

	assert!(
		Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
			Files_Current_At(&Second_Root, Outputs)
		})
		.Is_Hit()
	);

	assert_eq!(std::fs::read(&Second_Output).expect("healed output"), Content);

	// The object store refuses a non-canonical digest or mismatched bytes.
	assert!(!Store_Object(&Manager, "not-a-digest", Content));

	assert!(!Store_Object(&Manager, &Digest, b"other"));

	let _ = std::fs::remove_dir_all(&Base);
}

#[test]
fn CollectRemovesOrphanObjectsAndRespectsLeases() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("collect");

	let At = Root.join("output.txt");

	std::fs::write(&At, b"content").expect("write output");

	let Digest = Hosted::Digest::File::Fn(&At).expect("digest output");

	let Limits = Hosted::Cache::Limits {
		Max_Entries: 0,

		Max_Age: None,

		Max_Bytes: Some(1),

		Temp_Grace: Duration::ZERO,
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

	let _Serial = TestSupport::Serial::Fn();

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

	let mut Referenced_Set = BBTreeSet::new();

	Referenced_Set.insert(Referenced.clone());

	let Removed =
		Sweep_Objects(&Manager, &Referenced_Set, Duration::from_secs(300));

	assert_eq!(2, Removed);

	assert!(Objects.join(&Referenced).is_file());

	assert!(Objects.join(&Young).is_file());

	assert!(!Objects.join(&Orphan).exists());

	assert!(!Stale_Temp.exists());

	assert!(Non_Canonical.is_file());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn RecordStoresDirectoryManifestAndRestoresAnotherWorktreeRoot() {

	let _Serial = TestSupport::Serial::Fn();

	let Base = Temporary("directory");

	let Workspace = Base.join("Workspace");

	let First_Root = Workspace.join("First");

	let Second_Root = Workspace.join("Second");

	std::fs::create_dir_all(&First_Root).expect("first root");

	std::fs::create_dir_all(&Second_Root).expect("second root");

	std::fs::write(Workspace.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.expect("workspace manifest");

	let At = "Documentation/Manual";

	let First_Dir = First_Root.join(At);

	std::fs::create_dir_all(First_Dir.join("Pages")).expect("manual tree");

	std::fs::write(First_Dir.join("README.md"), b"# Manual\n").expect("readme");

	std::fs::write(First_Dir.join("Pages").join("Guide.md"), b"# Guide\n")
		.expect("guide");

	let Digest = Hosted::Digest::Tree::Directory(&First_Dir)
		.expect("directory digest")
		.0;

	let Manager = Hosted::Stage::Cache::Manager_Of(&First_Root);

	let Other = Hosted::Stage::Cache::Manager_Of(&Second_Root);

	assert_eq!(Manager.Root(), Other.Root());

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let Outputs = vec![Output { At: At.to_string(), Digest: Digest.clone() }];

	let Marker = Marker_Of(&Identity, Outputs);

	assert!(Record(&Manager, &First_Root, &Identity, &Marker));

	let Manifest =
		Read_Tree_Object(&Manager, &Digest).expect("stored manifest");

	assert_eq!(Hosted::Digest::Bytes::Fn(&Manifest), Digest);

	assert_eq!(
		Hosted::Digest::Tree::Parse_Manifest(&Manifest)
			.expect("manifest rows")
			.len(),

		2
	);

	assert!(Tree_Object_Path(&Manager, &Digest).expect("tree path").is_file());

	assert_eq!(Read_Object(&Manager, &Digest), None);

	let Second_Dir = Second_Root.join(At);

	assert_eq!(
		Outputs_Current_At(&Second_Root, &Marker.Outputs),

		Output_State::Missing
	);

	assert_eq!(
		Probe(&Other, &Identity, |Outputs| {
			Outputs_Current_At(&Second_Root, Outputs)
		})
		.Why(),

		Why_Rebuilt::Output_Missing
	);

	assert!(
		Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
			Outputs_Current_At(&Second_Root, Outputs)
		})
		.Is_Hit()
	);

	assert_eq!(
		std::fs::read(Second_Dir.join("Pages").join("Guide.md"))
			.expect("restored guide"),

		b"# Guide\n"
	);

	assert_eq!(
		Hosted::Digest::Tree::Directory(&Second_Dir).expect("restored tree").0,

		Digest
	);

	// A tampered page is repaired from its verified object.
	std::fs::write(Second_Dir.join("README.md"), b"tampered\n")
		.expect("tamper page");

	assert_eq!(
		Outputs_Current_At(&Second_Root, &Marker.Outputs),

		Output_State::Changed
	);

	assert!(
		Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
			Outputs_Current_At(&Second_Root, Outputs)
		})
		.Is_Hit()
	);

	assert_eq!(
		std::fs::read(Second_Dir.join("README.md")).expect("healed readme"),

		b"# Manual\n"
	);

	// A stale extra file makes the tree digest differ: no false hit.
	std::fs::write(Second_Dir.join("Stale.md"), b"stale\n")
		.expect("stale extra");

	let Stale = Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
		Outputs_Current_At(&Second_Root, Outputs)
	});

	assert!(!Stale.Is_Hit());

	assert_eq!(Stale.Why(), Why_Rebuilt::Output_Changed);

	std::fs::remove_file(Second_Dir.join("Stale.md")).expect("remove stale");

	// A corrupt child object refuses the restore and leaves the miss.
	let Child = Hosted::Digest::Bytes::Fn(b"# Guide\n");

	std::fs::write(
		Object_Path(&Manager, &Child).expect("child path"),

		b"poisoned",
	)
	.expect("corrupt child");

	std::fs::remove_file(Second_Dir.join("Pages").join("Guide.md"))
		.expect("remove guide");

	assert_eq!(Read_Object(&Other, &Child), None);

	let Corrupt_Child =
		Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
			Outputs_Current_At(&Second_Root, Outputs)
		});

	assert!(!Corrupt_Child.Is_Hit());

	assert_eq!(Corrupt_Child.Why(), Why_Rebuilt::Output_Missing);

	// Re-recording heals the corrupt child object; restore hits again.
	assert!(Record(&Manager, &First_Root, &Identity, &Marker));

	assert!(
		Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
			Outputs_Current_At(&Second_Root, Outputs)
		})
		.Is_Hit()
	);

	// A corrupt manifest object never restores; re-recording heals it.
	std::fs::write(
		Tree_Object_Path(&Manager, &Digest).expect("tree path"),

		b"poisoned manifest",
	)
	.expect("corrupt manifest");

	std::fs::remove_dir_all(&Second_Dir).expect("remove restored tree");

	assert_eq!(Read_Tree_Object(&Other, &Digest), None);

	assert!(
		!Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
			Outputs_Current_At(&Second_Root, Outputs)
		})
		.Is_Hit()
	);

	assert!(Record(&Manager, &First_Root, &Identity, &Marker));

	assert!(
		Probe_Restore(&Other, &Second_Root, &Identity, |Outputs| {
			Outputs_Current_At(&Second_Root, Outputs)
		})
		.Is_Hit()
	);

	let _ = std::fs::remove_dir_all(&Base);
}

#[test]
fn RecordStoresSectionBytesAndProbeRestoreUsesSectionHook() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("section");

	let Manager = Manager_Of(&Root);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let At = "Target/Knowledge.redb#DerivedStateAuthority";

	let Bytes = b"StateAuthority\tAuthority\tprovenance\t\tAuthority=Fixture\n";

	let Digest = Hosted::Digest::Bytes::Fn(Bytes);

	let Marker = Marker_Of(
		&Identity,

		vec![Output { At: At.to_string(), Digest: Digest.clone() }],
	);

	assert!(Record_With(&Manager, &Root, &Identity, &Marker, |Output| {
		(Output.At.as_str() == At).then(|| Bytes.to_vec())
	}));

	assert_eq!(
		Read_Object(&Manager, &Digest).as_deref(),

		Some(Bytes.as_slice())
	);

	let Present = std::cell::Cell::new(true);

	let Restored = std::cell::Cell::new(false);

	let Current = |_Outputs: &[Output]| {
		match Present.get() {
			true => Output_State::Current,

			false => Output_State::Missing,
		}
	};

	let Hook = |Output: &Output, Verified: &[u8]| {
		assert_eq!(Output.At, At);

		assert_eq!(Verified, Bytes.as_slice());

		Restored.set(true);

		Present.set(true);

		true
	};

	assert!(
		Probe_Restore_With(&Manager, &Root, &Identity, &Current, &Hook)
			.Is_Hit()
	);

	assert!(!Restored.get());

	Present.set(false);

	assert_eq!(
		Probe(&Manager, &Identity, &Current).Why(),

		Why_Rebuilt::Output_Missing
	);

	// Without a section hook `Probe_Restore` never restores a section row.
	assert!(!Probe_Restore(&Manager, &Root, &Identity, &Current).Is_Hit());

	assert!(!Present.get());

	assert!(!Restored.get());

	let Restored_Decision =
		Probe_Restore_With(&Manager, &Root, &Identity, &Current, &Hook);

	assert!(Restored_Decision.Is_Hit());

	assert!(Restored.get());

	// A corrupt object skips the hook and keeps the miss.
	Present.set(false);

	Restored.set(false);

	std::fs::write(
		Object_Path(&Manager, &Digest).expect("object path"),

		b"poisoned",
	)
	.expect("corrupt section");

	assert!(
		!Probe_Restore_With(&Manager, &Root, &Identity, &Current, &Hook)
			.Is_Hit()
	);

	assert!(!Restored.get());

	assert!(!Present.get());

	assert!(Record_With(&Manager, &Root, &Identity, &Marker, |Output| {
		(Output.At.as_str() == At).then(|| Bytes.to_vec())
	}));

	assert!(
		Probe_Restore_With(&Manager, &Root, &Identity, &Current, &Hook)
			.Is_Hit()
	);

	// A reader whose bytes do not hash to the recorded digest stores nothing.
	let Other_Identity =
		Identity_Of("generator/1", "input-b", "configuration-a");

	std::fs::remove_file(Object_Path(&Manager, &Digest).expect("object path"))
		.expect("remove section object");

	let Bad_Marker = Marker_Of(
		&Other_Identity,

		vec![Output { At: At.to_string(), Digest: Digest.clone() }],
	);

	assert!(Record_With(&Manager, &Root, &Other_Identity, &Bad_Marker, |_| {
		Some(b"other".to_vec())
	}));

	assert_eq!(Read_Object(&Manager, &Digest), None);

	// Virtual derivation identity rows are never read, stored or restored.
	let Virtual_At = "derivation:Test.Domain#Output";

	let Virtual_Digest = Hosted::Digest::Bytes::Fn(b"virtual output");

	let Virtual_Marker = Marker_Of(
		&Other_Identity,

		vec![Output {
			At: Virtual_At.to_string(),

			Digest: Virtual_Digest.clone(),
		}],
	);

	let Read_Called = std::cell::Cell::new(false);

	assert!(Record_With(
		&Manager,

		&Root,

		&Other_Identity,

		&Virtual_Marker,

		|_| {
			Read_Called.set(true);

			Some(b"virtual output".to_vec())
		}
	));

	assert!(!Read_Called.get());

	assert_eq!(Read_Object(&Manager, &Virtual_Digest), None);

	assert_eq!(
		Outputs_Current_At(&Root, &Virtual_Marker.Outputs),

		Output_State::Missing
	);

	let Virtual_Hook_Called = std::cell::Cell::new(false);

	let _ = Probe_Restore_With(
		&Manager,

		&Root,

		&Other_Identity,

		|_| Output_State::Missing,

		|_, _| {
			Virtual_Hook_Called.set(true);

			true
		},
	);

	assert!(!Virtual_Hook_Called.get());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn RecordStoresFileSectionSelectorAndRestoresWholeFile() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("file-section");

	let Manager = Manager_Of(&Root);

	let At =
		"Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts#RouteFacts";

	let Path = "Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts";

	let Content = b"export const RouteFacts = [];\n";

	let File = Root.join(Path);

	std::fs::create_dir_all(File.parent().expect("parent"))
		.expect("create output directory");

	std::fs::write(&File, Content).expect("write policy");

	let Digest = Hosted::Digest::Bytes::Fn(Content);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let Marker = Marker_Of(
		&Identity,

		vec![Output { At: At.to_string(), Digest: Digest.clone() }],
	);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert_eq!(
		Read_Object(&Manager, &Digest).as_deref(),

		Some(Content.as_slice())
	);

	assert_eq!(
		Outputs_Current_At(&Root, &Marker.Outputs),

		Output_State::Current
	);

	std::fs::remove_file(&File).expect("remove policy");

	assert_eq!(
		Outputs_Current_At(&Root, &Marker.Outputs),

		Output_State::Missing
	);

	assert_eq!(
		Probe(&Manager, &Identity, |Outputs| {
			Outputs_Current_At(&Root, Outputs)
		})
		.Why(),

		Why_Rebuilt::Output_Missing
	);

	assert!(
		Probe_Restore(&Manager, &Root, &Identity, |Outputs| {
			Outputs_Current_At(&Root, Outputs)
		})
		.Is_Hit()
	);

	assert_eq!(std::fs::read(&File).expect("restored policy"), Content);

	std::fs::write(&File, b"tampered\n").expect("tamper policy");

	assert_eq!(
		Outputs_Current_At(&Root, &Marker.Outputs),

		Output_State::Changed
	);

	assert!(
		Probe_Restore(&Manager, &Root, &Identity, |Outputs| {
			Outputs_Current_At(&Root, Outputs)
		})
		.Is_Hit()
	);

	assert_eq!(std::fs::read(&File).expect("healed policy"), Content);

	std::fs::remove_file(&File).expect("remove policy again");

	std::fs::write(
		Object_Path(&Manager, &Digest).expect("object path"),

		b"poisoned",
	)
	.expect("corrupt object");

	assert!(
		!Probe_Restore(&Manager, &Root, &Identity, |Outputs| {
			Outputs_Current_At(&Root, Outputs)
		})
		.Is_Hit()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectKeepsDirectoryChildrenAndSectionObjects() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("collect-directory-section");

	let Dir = Root.join("Generated/Tree");

	std::fs::create_dir_all(&Dir).expect("tree directory");

	std::fs::write(Dir.join("A.txt"), b"alpha").expect("write a");

	std::fs::write(Dir.join("B.txt"), b"beta").expect("write b");

	let Dir_Digest =
		Hosted::Digest::Tree::Directory(&Dir).expect("tree digest").0;

	let Section_At = "Target/Knowledge.redb#DerivedStateAuthority";

	let Section_Bytes =
		b"StateAuthority\tAuthority\tprovenance\t\tAuthority=Fixture\n";

	let Section_Digest = Hosted::Digest::Bytes::Fn(Section_Bytes);

	let Limits = Hosted::Cache::Limits {
		Max_Entries: 0,

		Max_Age: None,

		Max_Bytes: Some(1),

		Temp_Grace: Duration::ZERO,

		..Hosted::Cache::Limits::default()
	};

	let Manager = Manager::New(
		Root.join("cache"),

		Policy::Persistent().With_Limits(Limits),
	);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let Outputs = vec![
		Output {
			At: String::from("Generated/Tree"),

			Digest: Dir_Digest.clone(),
		},

		Output { At: Section_At.to_string(), Digest: Section_Digest.clone() },
	];

	let Marker = Marker_Of(&Identity, Outputs);

	assert!(Record_With(&Manager, &Root, &Identity, &Marker, |Output| {
		(Output.At.as_str() == Section_At).then(|| Section_Bytes.to_vec())
	}));

	let Alpha = Hosted::Digest::Bytes::Fn(b"alpha");

	let Beta = Hosted::Digest::Bytes::Fn(b"beta");

	assert!(
		Tree_Object_Path(&Manager, &Dir_Digest).expect("tree path").is_file()
	);

	for Digest in [&Alpha, &Beta, &Section_Digest] {
		assert!(Object_Path(&Manager, Digest).expect("object path").is_file());
	}

	let Key = Identity.Key().expect("identity key");

	let Lease = Manager.Lease(&Key).expect("slot lease");

	// The leased marker keeps its manifest, children and section object while
	// an unreferenced orphan object is swept.
	let Orphan_Bytes = b"orphan";

	let Orphan = Hosted::Digest::Bytes::Fn(Orphan_Bytes);

	assert!(Store_Object(&Manager, &Orphan, Orphan_Bytes));

	let Collected = Collect(&Manager, None);

	assert_eq!(Collected.Entries, 1);

	assert!(!Object_Path(&Manager, &Orphan).expect("orphan path").exists());

	assert!(
		Tree_Object_Path(&Manager, &Dir_Digest).expect("tree path").is_file()
	);

	for Digest in [&Alpha, &Beta, &Section_Digest] {
		assert!(Object_Path(&Manager, Digest).expect("object path").is_file());
	}

	drop(Lease);

	// Unleased over-cap collection evicts the entry and sweeps its manifest,
	// child objects and section object.
	let Evicted = Collect(&Manager, None);

	assert_eq!(Evicted.Entries, 0);

	assert!(
		!Tree_Object_Path(&Manager, &Dir_Digest).expect("tree path").exists()
	);

	for Digest in [&Alpha, &Beta, &Section_Digest] {
		assert!(!Object_Path(&Manager, Digest).expect("object path").exists());
	}

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn SweepTreesRemovesOnlyOldUnreferencedManifests() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("sweep-trees");

	let Manager = Manager_Of(&Root);

	let Trees = Manager.Root().join(Trees_Directory);

	std::fs::create_dir_all(&Trees).expect("trees directory");

	let Referenced_Bytes = b"referenced manifest";

	let Referenced = Hosted::Digest::Bytes::Fn(Referenced_Bytes);

	let Orphan_Bytes = b"orphan manifest";

	let Orphan = Hosted::Digest::Bytes::Fn(Orphan_Bytes);

	let Young_Bytes = b"young manifest";

	let Young = Hosted::Digest::Bytes::Fn(Young_Bytes);

	assert!(Store_Tree_Object(&Manager, &Referenced, Referenced_Bytes));

	assert!(Store_Tree_Object(&Manager, &Orphan, Orphan_Bytes));

	assert!(Store_Tree_Object(&Manager, &Young, Young_Bytes));

	let Old = std::time::SystemTime::now() - Duration::from_secs(600);

	std::fs::OpenOptions::new()
		.write(true)
		.open(Trees.join(&Orphan))
		.expect("open orphan")
		.set_modified(Old)
		.expect("age orphan");

	let Stale_Temp = Trees.join(".stale.123.456.tmp");

	std::fs::write(&Stale_Temp, b"stale").expect("write stale temp");

	std::fs::OpenOptions::new()
		.write(true)
		.open(&Stale_Temp)
		.expect("open stale temp")
		.set_modified(Old)
		.expect("age stale temp");

	let Non_Canonical = Trees.join("not-a-digest");

	std::fs::write(&Non_Canonical, b"other").expect("write non-canonical");

	let mut Referenced_Set = BBTreeSet::new();

	Referenced_Set.insert(Referenced.clone());

	let Removed =
		Sweep_Trees(&Manager, &Referenced_Set, Duration::from_secs(300));

	assert_eq!(2, Removed);

	assert!(Trees.join(&Referenced).is_file());

	assert!(Trees.join(&Young).is_file());

	assert!(!Trees.join(&Orphan).exists());

	assert!(!Stale_Temp.exists());

	assert!(Non_Canonical.is_file());

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn OutputsCurrentAtChecksFilesFileSectionsAndDirectories() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("outputs-current");

	let File_At = "Generated/File.txt";

	let Section_At = "Generated/Policy.ts#RouteFacts";

	let Dir_At = "Generated/Tree";

	std::fs::create_dir_all(Root.join("Generated").join("Tree"))
		.expect("create directories");

	std::fs::write(Root.join(File_At), b"file").expect("write file");

	std::fs::write(Root.join("Generated").join("Policy.ts"), b"policy")
		.expect("write policy");

	std::fs::write(Root.join(Dir_At).join("Item.txt"), b"item")
		.expect("write item");

	let Outputs = vec![
		Output {
			At: File_At.to_string(),

			Digest: Hosted::Digest::Bytes::Fn(b"file"),
		},

		Output {
			At: Section_At.to_string(),

			Digest: Hosted::Digest::Bytes::Fn(b"policy"),
		},

		Output {
			At: Dir_At.to_string(),

			Digest: Hosted::Digest::Tree::Directory(&Root.join(Dir_At))
				.expect("tree digest")
				.0,
		},
	];

	assert_eq!(Outputs_Current_At(&Root, &Outputs), Output_State::Current);

	assert_eq!(
		Outputs_Current_At(
			&Root,

			&[Output {
				At: String::from("Target/Knowledge.redb#DerivedStateAuthority"),

				Digest: Hosted::Digest::Bytes::Fn(b"x"),
			}]
		),

		Output_State::Missing
	);

	assert_eq!(
		Outputs_Current_At(
			&Root,

			&[Output {
				At: String::from("derivation:Test#Output"),

				Digest: Hosted::Digest::Bytes::Fn(b"x"),
			}]
		),

		Output_State::Missing
	);

	std::fs::write(Root.join(File_At), b"other").expect("change file");

	assert_eq!(Outputs_Current_At(&Root, &Outputs), Output_State::Changed);

	std::fs::write(Root.join(File_At), b"file").expect("restore file");

	std::fs::write(Root.join("Generated").join("Policy.ts"), b"other")
		.expect("change policy");

	assert_eq!(Outputs_Current_At(&Root, &Outputs), Output_State::Changed);

	std::fs::write(Root.join("Generated").join("Policy.ts"), b"policy")
		.expect("restore policy");

	std::fs::write(Root.join(Dir_At).join("Item.txt"), b"other")
		.expect("change item");

	assert_eq!(Outputs_Current_At(&Root, &Outputs), Output_State::Changed);

	std::fs::remove_file(Root.join(Dir_At).join("Item.txt"))
		.expect("remove item");

	assert_eq!(Outputs_Current_At(&Root, &Outputs), Output_State::Missing);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn RecordStreamsLargeFileOutputAndRestoresByteIdentical() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("large-stream");

	let Work = Root.join("Work");

	std::fs::create_dir_all(&Work).unwrap();

	let At = Work.join("large.bin");

	let Bytes: Vec<u8> =
		(0..200_000usize).map(|Index| ((Index * 29) % 251) as u8).collect();

	std::fs::write(&At, &Bytes).unwrap();

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	let Manager = Manager_Of(&Root);

	let Identity =
		Identity_Of("generator/large", "input-large", "configuration-large");

	let Outputs = vec![Output_At(&At, &Digest)];

	let Marker = Marker_Of(&Identity, Outputs);

	assert!(
		Record(&Manager, &Work, &Identity, &Marker),

		"record large file output"
	);

	let Object = Manager.Root().join(Objects_Directory).join(&Digest);

	assert_eq!(
		std::fs::read(&Object).expect("streamed object"),

		Bytes,

		"the streamed object holds the exact bytes"
	);

	std::fs::remove_file(&At).unwrap();

	let Restored = Probe_Restore(&Manager, &Work, &Identity, |Outputs| {
		Files_Current_At(&Work, Outputs)
	});

	assert!(Restored.Is_Hit(), "the streamed object restores the output");

	assert_eq!(std::fs::read(&At).expect("restored large file"), Bytes);

	// A corrupt object is healed from the streamed source and restores again.
	std::fs::write(&Object, b"poisoned").unwrap();

	assert!(
		Record(&Manager, &Work, &Identity, &Marker),

		"re-record heals the corrupt object from the streamed source"
	);

	assert_eq!(std::fs::read(&Object).expect("healed object"), Bytes);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn Parallel_Output_Verification_Matches_Sequential_States() {

	let Root =
		TestSupport::Scratch::Dir::Fn("land-stage-verify-parallel", "root");

	let Fresh_Path = Root.join("Fresh.txt");

	let Changed_Path = Root.join("Changed.txt");

	std::fs::write(&Fresh_Path, "fresh\n").expect("write fresh");

	std::fs::write(&Changed_Path, "changed\n").expect("write changed");

	let Outputs = vec![
		Output {
			At: String::from("Fresh.txt"),

			Digest: Hosted::Digest::Bytes::Fn(b"fresh\n"),
		},

		Output {
			At: String::from("Changed.txt"),

			Digest: Hosted::Digest::Bytes::Fn(b"original\n"),
		},
	];

	let Sequential_Current = Files_Current_At(&Root, &Outputs);

	assert_eq!(Sequential_Current, Output_State::Changed);

	let Concurrent: Vec<Output_State> = std::thread::scope(|Scope| {
		let Handles: Vec<_> = (0..4)
			.map(|_| Scope.spawn(|| Files_Current_At(&Root, &Outputs)))
			.collect();

		Handles
			.into_iter()
			.map(|Handle| Handle.join().expect("verify worker"))
			.collect()
	});

	for Each in Concurrent {
		assert_eq!(
			Each, Sequential_Current,

			"concurrent output verification equals the sequential state"
		);
	}

	let Mutated = vec![
		Output {
			At: String::from("Changed.txt"),

			Digest: Hosted::Digest::Bytes::Fn(b"original\n"),
		},

		Output {
			At: String::from("Missing.txt"),

			Digest: Hosted::Digest::Bytes::Fn(b"absent\n"),
		},
	];

	assert_eq!(Files_Current_At(&Root, &Mutated), Output_State::Missing);

	assert_eq!(Files_Current_At(&Root, &Outputs[..1]), Output_State::Current);

	assert_eq!(Outputs_Current_At(&Root, &Outputs[..1]), Output_State::Current);

	assert_eq!(Files_Current(&[]), Output_State::Missing);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectWithDeadRespectsLeasesKeepAndVirtualReportObjectRetention() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("collect-dead-verification");

	let Manager = Manager::New(
		Root.join("cache"),

		Policy::Persistent().With_Limits(Zero_Grace_Limits()),
	);

	let Report_Bytes = b"verification report object";

	let Report_Digest = Hosted::Digest::Bytes::Fn(Report_Bytes);

	assert!(Store_Object(&Manager, &Report_Digest, Report_Bytes));

	let Identity =
		Identity::New("maintain-validate", "Validator_Report", "generator/1")
			.With_Input("input-a")
			.With_Configuration("configuration-a");

	let Outputs = vec![Output {
		At: Hosted::Derivation::Output_Identity_At(
			"VerificationReport.Maintain.Validate.Validator_Report",
		),

		Digest: Report_Digest.clone(),
	}];

	let Marker = Marker::New(
		"Maintain.Validate",

		&Identity,

		&Digest_Outputs(&Outputs),

		Outputs,
	);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(
		Object_Path(&Manager, &Report_Digest)
			.expect("report object path")
			.is_file()
	);

	let Collected = Collect(&Manager, None);

	assert_eq!(Collected.Entries, 1);

	assert!(Read_Object(&Manager, &Report_Digest).is_some());

	let Key = Identity.Key().expect("identity key");

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == "maintain-validate"
			&& Entry.Name == "Validator_Report"
	};

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	let Lease = Manager.Lease(&Key).expect("slot lease");

	let Leased = Collect_With_Dead(&Manager, None, Dead_Ref);

	assert_eq!(Leased.Dead, 0);

	assert_eq!(Leased.Snapshot.Entries, 1);

	assert!(Read_Object(&Manager, &Report_Digest).is_some());

	drop(Lease);

	let Kept = Collect_With_Dead(&Manager, Some(&Key), Dead_Ref);

	assert_eq!(Kept.Dead, 0);

	assert_eq!(Kept.Snapshot.Entries, 1);

	assert!(Read_Object(&Manager, &Report_Digest).is_some());

	let Removed = Collect_With_Dead(&Manager, None, Dead_Ref);

	assert_eq!(Removed.Dead, 1);

	assert_eq!(Removed.Snapshot.Entries, 0);

	assert!(
		!Object_Path(&Manager, &Report_Digest)
			.expect("report object path")
			.exists()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn ProbeRecordAndProbeRestoreRecordSharedMetrics() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("shared-metrics");

	std::fs::create_dir_all(&Root).expect("root");

	let Manager = Manager::New(
		Root.join("cache"),

		Policy::Persistent().With_Limits(Zero_Grace_Limits()),
	);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let At = "output.txt";

	let Content = b"shared metrics output\n";

	std::fs::write(Root.join(At), Content).expect("output");

	let Digest = Hosted::Digest::Bytes::Fn(Content);

	let Outputs = vec![Output { At: At.to_string(), Digest }];

	let Marker = Marker_Of(&Identity, Outputs);

	let Before = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	let After_Record = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After_Record.Writes >= Before.Writes + 1);

	let Hit =
		Probe(&Manager, &Identity, |Outputs| Files_Current_At(&Root, Outputs));

	assert!(Hit.Is_Hit());

	let After_Hit = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After_Hit.Hits >= Before.Hits + 1);

	std::fs::remove_file(Root.join(At)).expect("remove output");

	let Miss =
		Probe(&Manager, &Identity, |Outputs| Files_Current_At(&Root, Outputs));

	assert_eq!(Miss.Why(), Why_Rebuilt::Output_Missing);

	let After_Miss = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After_Miss.Misses >= Before.Misses + 1);

	let Restored = Probe_Restore(&Manager, &Root, &Identity, |Outputs| {
		Files_Current_At(&Root, Outputs)
	});

	assert!(Restored.Is_Hit());

	let After_Restore = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After_Restore.Repairs >= Before.Repairs + 1);

	assert_eq!(Files_Current_At(&Root, &Marker.Outputs), Output_State::Current);

	let Key = Identity.Key().expect("identity key");

	std::fs::write(Manager.Root().join(Key.Relative_Path()), b"corrupt entry")
		.expect("corrupt entry");

	let Before_Corrupt = Hosted::Cache::Metrics::Shared().Snapshot();

	let Corrupt =
		Probe(&Manager, &Identity, |Outputs| Files_Current_At(&Root, Outputs));

	assert!(!Corrupt.Is_Hit());

	assert_eq!(Corrupt.Why(), Why_Rebuilt::Cold);

	let After_Corrupt = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After_Corrupt.Corrupt >= Before_Corrupt.Corrupt + 1);

	assert!(After_Corrupt.Misses >= Before_Corrupt.Misses + 1);

	let Saved = std::env::var_os("LAND_REACTOR_BUILD");

	let _Restore = Environment_Restore { Name: "LAND_REACTOR_BUILD", Saved };

	// SAFETY: every test in this binary holds TestSupport::Serial::Fn and the
	// RAII guard restores the exact previous value before the next test can
	// run.
	unsafe {
		std::env::set_var("LAND_REACTOR_BUILD", "0");
	}

	let Before_Skip = Hosted::Cache::Metrics::Shared().Snapshot();

	let Disabled =
		Probe(&Manager, &Identity, |Outputs| Files_Current_At(&Root, Outputs));

	assert_eq!(Disabled.Cache(), Cache_Status::Uncached);

	let After_Skip = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After_Skip.Skips >= Before_Skip.Skips + 1);

	drop(_Restore);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectWithDeadWritesStageCacheMetadataAndUsage() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("collect-metadata");

	std::fs::create_dir_all(&Root).expect("root");

	std::fs::write(Root.join("Cargo.toml"), "[workspace]\nmembers = []\n")
		.expect("workspace manifest");

	let Manager = Hosted::Stage::Cache::Manager_Of(&Root);

	assert_eq!(
		Manager.Root(),

		Hosted::Cache::Layout::Directory(
			&Root,

			Hosted::Cache::Layout::Kind::Stage
		)
	);

	let Identity = Identity_Of("generator/1", "input-a", "configuration-a");

	let At = "output.txt";

	let Content = b"collect metadata output\n";

	std::fs::write(Root.join(At), Content).expect("output");

	let Digest = Hosted::Digest::Bytes::Fn(Content);

	let Outputs = vec![Output { At: At.to_string(), Digest }];

	let Marker = Marker_Of(&Identity, Outputs);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	let Dead = |_Entry: &Hosted::Cache::Entry::Entry| true;

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	let Removed = Collect_With_Dead(&Manager, None, Dead_Ref);

	assert_eq!(Removed.Dead, 1);

	assert_eq!(Removed.Snapshot.Entries, 0);

	assert!(Removed.Objects_Removed >= 1);

	let Metadata =
		Hosted::Cache::Metadata::Read(Manager.Root()).expect("metadata");

	assert_eq!(Metadata.Label, "stage-cache");

	assert!(Metadata.Collects >= 1);

	assert!(Metadata.Last_Evicted >= 1);

	assert!(Metadata.Last_Objects_Removed >= 1);

	assert_eq!(Metadata.Entries, 0);

	assert_eq!(Metadata.Objects, 0);

	let Usage = Hosted::Cache::Usage::Scan(Manager.Root());

	assert_eq!(Usage.Entries, 0);

	assert_eq!(Usage.Objects, 0);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectWithDeadKeepsMultiOutputVirtualReportObjects() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("collect-dead-multi-output");

	let Manager = Manager::New(
		Root.join("cache"),

		Policy::Persistent().With_Limits(Zero_Grace_Limits()),
	);

	let Report_Bytes = b"scenario report object";

	let Report_Digest = Hosted::Digest::Bytes::Fn(Report_Bytes);

	assert!(Store_Object(&Manager, &Report_Digest, Report_Bytes));

	let Identity =
		Identity::New("maintain-test", "scenario:hosted-probe", "generator/1")
			.With_Input("input-a")
			.With_Configuration("configuration-a");

	let Outputs = vec![
		Output {
			At: Hosted::Derivation::Output_Identity_At(
				"Verification.Maintain.Test.scenario:hosted-probe",
			),

			Digest: Hosted::Digest::Bytes::Fn(b"pass-row"),
		},

		Output {
			At: Hosted::Derivation::Output_Identity_At(
				"ScenarioReport.scenario:hosted-probe",
			),

			Digest: Report_Digest.clone(),
		},
	];

	let Marker = Marker::New(
		"Maintain.Test",

		&Identity,

		&Digest_Outputs(&Outputs),

		Outputs,
	);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	assert!(Read_Object(&Manager, &Report_Digest).is_some());

	let Collected = Collect(&Manager, None);

	assert_eq!(Collected.Entries, 1);

	assert!(Read_Object(&Manager, &Report_Digest).is_some());

	let Key = Identity.Key().expect("identity key");

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == "maintain-test"
			&& Entry.Name == "scenario:hosted-probe"
	};

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	let Lease = Manager.Lease(&Key).expect("slot lease");

	let Leased = Collect_With_Dead(&Manager, None, Dead_Ref);

	assert_eq!(Leased.Dead, 0);

	assert_eq!(Leased.Snapshot.Entries, 1);

	assert!(Read_Object(&Manager, &Report_Digest).is_some());

	drop(Lease);

	let Kept = Collect_With_Dead(&Manager, Some(&Key), Dead_Ref);

	assert_eq!(Kept.Dead, 0);

	assert_eq!(Kept.Snapshot.Entries, 1);

	assert!(Read_Object(&Manager, &Report_Digest).is_some());

	let Removed = Collect_With_Dead(&Manager, None, Dead_Ref);

	assert_eq!(Removed.Dead, 1);

	assert_eq!(Removed.Snapshot.Entries, 0);

	assert!(
		!Object_Path(&Manager, &Report_Digest)
			.expect("report object path")
			.exists()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectWithDeadRecordsSharedPrunedAndCorruptRemovals() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("collect-shared-pruned");

	std::fs::create_dir_all(&Root).expect("root");

	let Manager = Manager::New(
		Root.join("cache"),

		Policy::Persistent().With_Limits(Zero_Grace_Limits()),
	);

	let Identity_A = Identity::New("test-stage", "slot-a", "generator/1")
		.With_Input("input-a")
		.With_Configuration("configuration-a");

	let Identity_B = Identity::New("test-stage", "slot-b", "generator/1")
		.With_Input("input-b")
		.With_Configuration("configuration-a");

	let At_A = "a.txt";

	let At_B = "b.txt";

	let Content_A = b"pruned output a\n";

	let Content_B = b"corrupt output b\n";

	std::fs::write(Root.join(At_A), Content_A).expect("a");

	std::fs::write(Root.join(At_B), Content_B).expect("b");

	let Outputs_A = vec![Output {
		At: At_A.to_string(),

		Digest: Hosted::Digest::Bytes::Fn(Content_A),
	}];

	let Outputs_B = vec![Output {
		At: At_B.to_string(),

		Digest: Hosted::Digest::Bytes::Fn(Content_B),
	}];

	let Marker_A = Marker_Of(&Identity_A, Outputs_A);

	let Marker_B = Marker_Of(&Identity_B, Outputs_B);

	assert!(Record(&Manager, &Root, &Identity_A, &Marker_A));

	assert!(Record(&Manager, &Root, &Identity_B, &Marker_B));

	let Key_B = Identity_B.Key().expect("b key");

	std::fs::write(
		Manager.Root().join(Key_B.Relative_Path()),

		b"corrupt entry",
	)
	.expect("corrupt entry");

	let Before = Hosted::Cache::Metrics::Shared().Snapshot();

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == "test-stage" && Entry.Name == "slot-a"
	};

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	let Report = Collect_With_Dead(&Manager, None, Dead_Ref);

	assert_eq!(Report.Dead, 1);

	assert_eq!(Report.Corrupt_Removed, 1);

	assert_eq!(Report.Snapshot.Entries, 0);

	assert!(Report.Objects_Removed >= 2);

	let After = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After.Evicted >= Before.Evicted + 2);

	assert!(After.Corrupt_Removed >= Before.Corrupt_Removed + 1);

	assert!(After.Pruned >= Before.Pruned + Report.Pruned);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectWithDeadKeepSlotDoesNotBlockOtherDeadEntries() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("collect-dead-keep-other");

	let Manager = Manager::New(
		Root.join("cache"),

		Policy::Persistent().With_Limits(Zero_Grace_Limits()),
	);

	let At_A = Root.join("kept.txt");

	std::fs::write(&At_A, b"kept output").expect("write kept output");

	let Digest_A = Hosted::Digest::File::Fn(&At_A).expect("kept digest");

	let Identity_Keep =
		Identity::New("test-stage", "kept-slot", "generator/keep")
			.With_Input("input-a")
			.With_Configuration("configuration-a");

	let Marker_Keep =
		Marker_Of(&Identity_Keep, vec![Output_At(&At_A, &Digest_A)]);

	assert!(Record(&Manager, &Root, &Identity_Keep, &Marker_Keep));

	let At_B = Root.join("dead.txt");

	std::fs::write(&At_B, b"dead output").expect("write dead output");

	let Digest_B = Hosted::Digest::File::Fn(&At_B).expect("dead digest");

	let Identity_Dead =
		Identity::New("test-stage", "dead-slot", "generator/dead")
			.With_Input("input-b")
			.With_Configuration("configuration-b");

	let Marker_Dead =
		Marker_Of(&Identity_Dead, vec![Output_At(&At_B, &Digest_B)]);

	assert!(Record(&Manager, &Root, &Identity_Dead, &Marker_Dead));

	let Keep_Key = Identity_Keep.Key().expect("keep key");

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == "test-stage"
			&& (Entry.Name == "kept-slot" || Entry.Name == "dead-slot")
	};

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	let Removed = Collect_With_Dead(&Manager, Some(&Keep_Key), Dead_Ref);

	assert_eq!(Removed.Dead, 1);

	assert_eq!(Removed.Snapshot.Entries, 1);

	let Entries = Manager.Entries();

	assert!(Entries.iter().any(|Entry| Entry.Name == "kept-slot"));

	assert!(!Entries.iter().any(|Entry| Entry.Name == "dead-slot"));

	assert!(Read_Object(&Manager, &Digest_A).is_some());

	assert!(
		!Object_Path(&Manager, &Digest_B).expect("dead object path").exists()
	);

	let All = Collect_With_Dead(&Manager, None, Dead_Ref);

	assert_eq!(All.Dead, 1);

	assert_eq!(All.Snapshot.Entries, 0);

	assert!(
		!Object_Path(&Manager, &Digest_A).expect("kept object path").exists()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectWithDeadRespectsLeaseAndKeepTogether() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("collect-dead-lease-keep");

	let Manager = Manager::New(
		Root.join("cache"),

		Policy::Persistent().With_Limits(Zero_Grace_Limits()),
	);

	let Record_Entry =
		|Name: &str, Generator: &str, File: &str, Bytes: &[u8]| {
			let At = Root.join(File);

			std::fs::write(&At, Bytes).expect("write entry output");

			let Digest = Hosted::Digest::File::Fn(&At).expect("entry digest");

			let Identity = Identity::New("test-stage", Name, Generator)
				.With_Input(Name)
				.With_Configuration("config");

			let Marker = Marker_Of(&Identity, vec![Output_At(&At, &Digest)]);

			assert!(Record(&Manager, &Root, &Identity, &Marker));

			(Identity, Digest)
		};

	let (Leased_Identity, Leased_Digest) = Record_Entry(
		"leased-slot",

		"generator/leased",

		"leased.txt",

		b"leased",
	);

	let (Kept_Identity, Kept_Digest) =
		Record_Entry("kept-slot", "generator/kept", "kept.txt", b"kept");

	let (_Dead_Identity, Dead_Digest) =
		Record_Entry("dead-slot", "generator/dead", "dead.txt", b"dead");

	let Leased_Key = Leased_Identity.Key().expect("leased key");

	let Kept_Key = Kept_Identity.Key().expect("kept key");

	let Lease = Manager.Lease(&Leased_Key).expect("leased slot lease");

	let Dead = |Entry: &Hosted::Cache::Entry::Entry| {
		Entry.Namespace == "test-stage"
			&& matches!(
				Entry.Name.as_str(),

				"leased-slot" | "kept-slot" | "dead-slot"
			)
	};

	let Dead_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Dead;

	let First = Collect_With_Dead(&Manager, Some(&Kept_Key), Dead_Ref);

	assert_eq!(First.Dead, 1);

	assert_eq!(First.Snapshot.Entries, 2);

	let Entries = Manager.Entries();

	assert!(Entries.iter().any(|Entry| Entry.Name == "leased-slot"));

	assert!(Entries.iter().any(|Entry| Entry.Name == "kept-slot"));

	assert!(!Entries.iter().any(|Entry| Entry.Name == "dead-slot"));

	assert!(Read_Object(&Manager, &Leased_Digest).is_some());

	assert!(Read_Object(&Manager, &Kept_Digest).is_some());

	assert!(
		!Object_Path(&Manager, &Dead_Digest)
			.expect("dead object path")
			.exists()
	);

	drop(Lease);

	let Second = Collect_With_Dead(&Manager, Some(&Kept_Key), Dead_Ref);

	assert_eq!(Second.Dead, 1);

	assert_eq!(Second.Snapshot.Entries, 1);

	let Entries = Manager.Entries();

	assert!(Entries.iter().any(|Entry| Entry.Name == "kept-slot"));

	assert!(!Entries.iter().any(|Entry| Entry.Name == "leased-slot"));

	assert!(
		!Object_Path(&Manager, &Leased_Digest)
			.expect("leased object path")
			.exists()
	);

	assert!(Read_Object(&Manager, &Kept_Digest).is_some());

	let Third = Collect_With_Dead(&Manager, None, Dead_Ref);

	assert_eq!(Third.Dead, 1);

	assert_eq!(Third.Snapshot.Entries, 0);

	assert!(
		!Object_Path(&Manager, &Kept_Digest)
			.expect("kept object path")
			.exists()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

#[test]
fn CollectWithDeadRecordsSharedExpired() {

	let _Serial = TestSupport::Serial::Fn();

	let Root = Temporary("collect-shared-expired");

	std::fs::create_dir_all(&Root).expect("root");

	let Limits = Hosted::Cache::Limits {
		Max_Entries: 0,

		Max_Age: Some(Duration::from_millis(1)),

		Max_Bytes: None,

		Temp_Grace: Duration::ZERO,
		..Hosted::Cache::Limits::default()
	};

	let Manager = Manager::New(
		Root.join("cache"),

		Policy::Persistent().With_Limits(Limits),
	);

	let Identity =
		Identity_Of("generator/1", "input-expired", "configuration-a");

	let At = "expired.txt";

	let Content = b"expired output\n";

	std::fs::write(Root.join(At), Content).expect("output");

	let Outputs = vec![Output {
		At: At.to_string(),

		Digest: Hosted::Digest::Bytes::Fn(Content),
	}];

	let Marker = Marker_Of(&Identity, Outputs);

	assert!(Record(&Manager, &Root, &Identity, &Marker));

	std::thread::sleep(Duration::from_millis(20));

	let Before = Hosted::Cache::Metrics::Shared().Snapshot();

	let Report = Collect_With_Dead(&Manager, None, &|_| false);

	assert_eq!(Report.Expired, 1);

	assert_eq!(Report.Snapshot.Entries, 0);

	let After = Hosted::Cache::Metrics::Shared().Snapshot();

	assert!(After.Expired >= Before.Expired + 1);

	assert!(After.Pruned >= Before.Pruned + Report.Pruned);

	let _ = std::fs::remove_dir_all(&Root);
}

struct Environment_Restore {

	Name: &'static str,

	Saved: Option<std::ffi::OsString>,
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
	sync::atomic::{AtomicUsize, Ordering},
	time::Duration,
};

use bbtree::unsync::BBTreeSet;

use Hosted::{
	Cache::{
		Manager::{Evict, Manager, Read},
		Policy::CachePolicyRow as Policy,
	},
	Stage::{
		Cache::{
			Collect,
			Collect_With_Dead,
			Digest_Outputs,
			Files_Current,
			Files_Current_At,
			Identity,
			Marker,
			Object_Path,
			Objects_Directory,
			Output,
			Output_State,
			Outputs_Current_At,
			Probe,
			Probe_Restore,
			Probe_Restore_With,
			Read_Object,
			Read_Tree_Object,
			Record,
			Record_With,
			Store_Object,
			Store_Tree_Object,
			Sweep_Objects,
			Sweep_Trees,
			Tree_Object_Path,
			Trees_Directory,
		},
		Cache_Status,
		Why_Rebuilt,
	},
};
