//! # Hosted::Stage::Cache: content-addressed skip-if-unchanged for stages
//!
//! ## Contract
//!
//! - `Identity { Namespace, Name, Generator, Input_Digest, Configuration_Digest
//!   }`: one stage's content address. `Key()` derives the
//!   `Hosted::Cache::Key::Key` whose slot is `(Namespace, Name)`, whose
//!   producer digest is `Digest_Parts("land.stage-cache-producer/1", Namespace,
//!   Name, Generator)` and whose source digest is
//!   `Digest_Parts("land.stage-cache-source/1", Input_Digest,
//!   Configuration_Digest)`. Changing the generator/owner version, any input
//!   digest or any relevant configuration therefore changes the key identity.
//! - `Output { At, Digest }`: one declared stage output and the digest recorded
//!   when the stage produced it. The `At` selector determines the class: a
//!   repository-relative or legacy absolute-inside-root plain file path; a
//!   `file#Selector` file-section selector whose digest is the whole file
//!   SHA-256; `Target/Knowledge.redb#<Section>` for derived rows; a directory
//!   path whose digest is `Hosted::Digest::Tree::Directory`; or a virtual
//!   non-file row such as `Hosted::Derivation`'s `derivation:<Domain>#Output`
//!   verified digest. Section rows are stored as canonical section bytes and
//!   restored only through a caller-supplied section hook; virtual rows are
//!   never object-stored or restored. `Outcome_Section(At)` names the
//!   stage-owned outcome sections `gate:<Name>#Outcome`,
//!   `validate:<Name>#Report` and `impact:<Name>#Outcome`: they are Section
//!   class, so `Record_With` stores their canonical bytes through the caller's
//!   section reader, `Collect` references those objects, and only the owning
//!   caller's output checker verifies them (the generic `Outputs_Current_At`
//!   reports `Missing` and `Restore` leaves them untouched).
//!   `Virtual_Identity(At)` names the caller-verified identity rows
//!   `derivation:<Domain>#Output` and `fact:<Name>#Output`: they are never
//!   object-stored or restored.
//! - `Marker`: the typed `land.stage-cache/1` payload stored through
//!   `Hosted::Cache::Manager`: stage id, full identity fields, output digest
//!   and the recorded `Output` rows. A marker must record at least one output
//!   and its `Output_Digest` must equal `Digest_Outputs(&Outputs)`; a stage
//!   that produced no verifiable output is never cached as a hit.
//! - `Output_State::{Current, Missing, Changed}`: result of checking recorded
//!   outputs. `Files_Current(&[Output])` and `Files_Current_At(Root,
//!   &[Output])` verify plain file outputs by existence and SHA-256 through
//!   `Hosted::Digest::File` (a directory at a recorded file path is `Missing`).
//!   `Outputs_Current_At(Root, &[Output])` verifies plain files, file-section
//!   selectors and directory outputs (through
//!   `Hosted::Digest::Tree::Directory`) and reports `Missing` for
//!   section/virtual rows, which only their owning caller can verify (for
//!   example Maintain's declared-output digest or
//!   `Hosted::Derivation::Verify_Stage_Outputs`).
//! - `Probe(Manager, Identity, Outputs_Current) -> Probe`: `Probe::Hit(Marker)`
//!   only when `Manager::Read` validates the full key identity, the decoded
//!   marker repeats the identity fields, records a non-empty output list whose
//!   `Output_Digest` equals `Digest_Outputs(&Outputs)`, and every recorded
//!   output is current. Otherwise `Probe::Miss { Cache, Why }` with the exact
//!   reason: `Cold` (no entry or a corrupt/undecodable payload),
//!   `Input_Changed` / `Generator_Changed` / `Configuration_Changed` (stale
//!   slot explained from the previous marker read through `Manager::Entries`),
//!   `Output_Missing` / `Output_Changed` (key matched but an output is absent,
//!   the output list is empty, or an output differs), `Unknown` (a poisoned
//!   marker whose identity or output digest does not match the key/rows),
//!   `Uncacheable` (incomplete or invalid identity) or `Cache_Disabled`
//!   (`Hosted::Cache::Enabled::Fn` is off). `Probe` records the decision in the
//!   shared process-local `Hosted::Cache::Metrics::Shared()` (`Hit`, `Miss`, or
//!   `Skip` for disabled/uncached; a corrupt read also records
//!   `Observe_Corrupt`).
//! - `Record(Manager, Root, Identity, Marker) -> bool` and
//!   `Record_With(Manager, Root, Identity, Marker, Read_Section) -> bool`:
//!   validate that the cache is enabled, the marker matches the identity,
//!   records a non-empty output list and its `Output_Digest` equals
//!   `Digest_Outputs(&Outputs)`, store verified content-addressed objects and
//!   write the marker atomically through `Manager::Write`, then run `Collect`
//!   best effort; a cache failure never fails the stage. Plain files and
//!   file-section selectors are stored as verified file bytes at `<manager
//!   root>/objects/<sha256>`; directory outputs are stored as their
//!   `Hosted::Digest::Tree::Manifest` bytes at `<manager root>/trees/<tree>`
//!   plus one verified child object per manifest row; section outputs are
//!   stored as the canonical section bytes `Read_Section(&Output)` returns at
//!   `objects/<section-sha256>` when those bytes hash to the recorded digest.
//!   `Record` is `Record_With` with a section reader that returns `None`.
//!   `Record_With` records `Write` in `Hosted::Cache::Metrics::Shared()` when
//!   the marker is written.
//! - `Digest_Outputs(&[Output]) -> String`: the one canonical digest over the
//!   recorded output rows (`At\tDigest` lines in recorded order through
//!   `Hosted::Stage::Digest_Parts`), recorded in `Marker.Output_Digest`.
//! - `Manager_Of(Root) -> Manager`: the one stage-cache root
//!   `Hosted::Cache::Layout::Resolve(Root, Kind::Stage)`
//!   (`<Hosted::Cache::Shared::Root(Root)>/stage-cache`, the shared
//!   worktree-independent cache base, overridden by `LAND_SHARED_CACHE`) with
//!   persistent retention and limits read from the `LAND_STAGE_CACHE`
//!   environment prefix.
//! - `Objects_Directory` / `Object_Path(Manager, Digest)` /
//!   `Store_Object(Manager, Digest, Bytes)` / `Read_Object(Manager, Digest)`:
//!   content-addressed plain-file and section output objects stored under
//!   `<manager root>/objects/<sha256>` through the shared
//!   `Hosted::Cache::Object` owner; a store or read refuses a non-canonical
//!   digest and a read refuses bytes whose SHA-256 differs from the digest, so
//!   a missing or corrupt object is always a miss.
//! - `Trees_Directory` / `Tree_Object_Path(Manager, Digest)` /
//!   `Store_Tree_Object(Manager, Digest, Bytes)` / `Read_Tree_Object(Manager,
//!   Digest)`: content-addressed directory manifests stored under `<manager
//!   root>/trees/<tree-sha256>`; the manifest bytes are exactly the bytes
//!   `Hosted::Digest::Tree::Directory` hashes, so the tree digest is also the
//!   manifest's content address, and a missing or corrupt manifest is always a
//!   miss.
//! - `Output_Path(Root, At) -> Option<PathBuf>`: the safe plain-file path of
//!   one recorded output (root-relative, no `#`, no `..`; a legacy absolute
//!   path inside `Root` is normalized to its root-relative form).
//! - `Restore(Manager, Root, &[Output]) -> usize`: restore missing or altered
//!   plain-file, file-section and directory outputs from verified
//!   content-addressed objects through write-if-changed. Directory restore
//!   writes every manifest row and then requires the complete
//!   `Hosted::Digest::Tree::Directory` digest to equal the recorded digest (a
//!   stale extra file, missing child object or mismatched manifest fails the
//!   restore and leaves the stage to re-derive); section and virtual rows are
//!   left untouched.
//! - `Sweep_Objects(Manager, Referenced, Grace) -> u64` and
//!   `Sweep_Trees(Manager, Referenced, Grace) -> u64`: remove canonical object
//!   files under `<manager root>/objects` or directory manifests under
//!   `<manager root>/trees` that no digest in `Referenced` names once older
//!   than `Grace`, plus stale atomic-write temp files older than `Grace`;
//!   non-canonical names and referenced entries are untouched. `Sweep_Objects`
//!   is also used by consumers whose manager root stores objects for their own
//!   typed records (for example Maintain's frontend Sky pages).
//! - `Probe_Restore(Manager, Root, Identity, Outputs_Current) -> Probe` and
//!   `Probe_Restore_With(Manager, Root, Identity, Outputs_Current,
//!   Restore_Section) -> Probe`: `Probe` under a slot lease that, on an
//!   `Output_Missing`/`Output_Changed` miss with a valid matching marker,
//!   records `Repair` in `Hosted::Cache::Metrics::Shared()` when a verified
//!   restore makes the outputs current, otherwise records the final probe
//!   decision once (the internal unrecorded probe avoids double counting),
//!   restores verified plain-file, file-section and directory objects into
//!   `Root` and calls `Restore_Section(&Output, &Verified_Bytes)` for each
//!   section row whose content-addressed object verified, then re-checks
//!   `Outputs_Current`; a restored current output set is a `Hit`, a missing or
//!   corrupt object or a refused section restore stays a miss. `Probe_Restore`
//!   supplies a hook that refuses every section row. Never records; write paths
//!   only.
//! - `Files_Current_At(Root, &[Output]) -> Output_State`: plain-file checker
//!   resolving recorded paths against `Root` (relative joined to `Root`; a
//!   legacy absolute path inside `Root` resolves, one outside `Root` is
//!   `Missing`).
//! - `Collect(Manager, Keep: Option<&Key>) -> Snapshot`: delegates to the
//!   shared `Hosted::Cache::Collect::Run` policy with the stage-cache label,
//!   `Keep`, a content closure over decoded markers (referenced objects,
//!   directory manifests, manifest child objects and their bytes) and both
//!   object and tree sweeps: manager age/count/corrupt/temp collection,
//!   referenced-byte cap eviction (oldest first, leases and `Keep` respected),
//!   orphan object and tree sweep plus shared metadata update; leased entries
//!   and their objects are never removed and non-canonical names are untouched.
//!   Canonical digests of virtual output rows are counted as referenced so a
//!   verification report object recorded under a
//!   `derivation:VerificationReport` row stays alive while its marker survives.
//!   Every pass records `Pruned(Evicted, Temps_Removed, Objects_Removed)` in
//!   `Hosted::Cache::Metrics::Shared()`, and removed corrupt entries are
//!   recorded by `Hosted::Cache::Collect::Run` through
//!   `Observe_Corrupt_Removed`, so stage, package, verification and
//!   documentation GC all feed the one aggregate cache snapshot.
//! - `Collect_With_Dead(Manager, Keep, Dead: &dyn Fn(&Entry) -> bool) ->
//!   Hosted::Cache::Collect::Report`: the same one collection pass with an
//!   owner-supplied dead-entry predicate evicted first through guarded
//!   `Manager::Evict`; `Collect` delegates with a never-true predicate. The
//!   shared verification ledger uses it to prune removed validators, gate
//!   checks, certificates, scenarios and stages, invalidated generators and
//!   corrupt verification rows without a second cache or GC policy.
//! - `Probe::Cache`, `Probe::Why`, `Probe::Is_Hit`, `Probe::Marker`: read the
//!   decision for `Hosted::Stage::Detail`.
//!
//! - `Verification::{Schema, Outcome_At, Outcome_Digest, Pass_Output}`: the one
//!   shared verification pass-outcome layout owner used by
//!   `Validate::Incremental`, `Scenario::Cache` and every verification outcome
//!   cache.
//! ## Limits
//!
//! - One manager slot per stage `(Namespace, Name)`; a recorded run overwrites
//!   the previous marker, so the cache does not grow per input key.
//! - Advisory only: a corrupt, undecodable or foreign payload is a miss. A
//!   stage body always writes its outputs write-if-changed through its own
//!   owner; `Restore`/`Probe_Restore` only rewrite recorded plain-file outputs
//!   from verified content-addressed objects through
//!   `Hosted::File::WriteChangedBytes`, and read-only check paths keep `Probe`
//!   so they never mutate the tree. This module never decides correctness
//!   beyond the recorded key and output digests.
//! - The marker is local advisory state: an actor that rewrites both the
//!   recorded output rows and their digest can still claim a different output
//!   set. Callers record the full declared output list (Maintain's
//!   `Declared_Outputs` keeps missing outputs with an empty digest) so partial
//!   regeneration never becomes a hit. A virtual derivation output identity row
//!   is not trusted from the marker: `Hosted::Derivation::Verify_Stage_Outputs`
//!   compares it with the freshly derived output digest, so a rewritten
//!   identity digest is an `Output_Changed` miss rather than a hit.
//! - The cache root is shared across worktrees and agents of one checkout
//!   through `Hosted::Cache::Shared::Root` (main checkout for linked worktrees,
//!   `LAND_SHARED_CACHE` override); `Maintain Clean Cache` on the main checkout
//!   removes `Target/build-reactor`, including this root and its objects.
//! - Shared output classes: plain-file outputs (including `file#Selector` rows
//!   whose digest is the whole file SHA-256), directory outputs whose digest is
//!   `Hosted::Digest::Tree::Directory`, and redb section outputs whose
//!   canonical section bytes hash to the recorded digest and whose owning
//!   caller supplies a verified restore hook (Maintain decodes the canonical
//!   `Derived<Kind>` rows, replaces the typed kind through
//!   `Store::Derived::Replace` and re-verifies the section digest before the
//!   restore counts). A stale key, corrupt or missing object, interrupted
//!   write, partial publish or disabled cache always misses and re-derives;
//!   directory restore never deletes stale extra files (they make the tree
//!   digest differ, so the stage re-derives), and section rows are never
//!   trusted from a marker without the hook's verified object round-trip.
//! - Local-verified classes (never silently shared): virtual
//!   `derivation:<Domain>#Output` rows are verified against the freshly derived
//!   output digest by `Hosted::Derivation::Verify_Stage_Outputs` and have no
//!   persistent content to restore; directory outputs whose digest is not
//!   `Hosted::Digest::Tree::Directory` (for example the package `app/` tree
//!   digest owned by `Build::Package::Digest::Output`, which keeps package
//!   directories the generic tree walk prunes) are not object-stored because
//!   the generic manifest cannot reproduce their digest; directory outputs
//!   recorded with an absolute `At` stay local-verified because the absolute
//!   path is worktree-specific and can never resolve in another worktree's
//!   root; redb section selectors other than `Derived<Kind>` (family tables,
//!   upstream facts and build-plan selectors) have no typed restore hook in
//!   Maintain and stay local-verified on a miss; and a legacy absolute output
//!   path outside `Root` is `Missing` in
//!   `Files_Current_At`/`Outputs_Current_At`, so a shared marker never hits on
//!   files that exist only in another worktree. Each class is verified by its
//!   existing owner on every probe and rebuilds locally when missing.
//! - Object storage, restore and collection are best effort: a missing or
//!   corrupt object is a miss, `Record` atomically heals a corrupt object from
//!   the current output, and `Collect` only removes canonical objects no
//!   remaining marker references once older than `Limits.Temp_Grace`; leased
//!   entries and their objects are never evicted. Slot leases are advisory with
//!   the manager policy `Lease_Ttl`; an abandoned lease expires.
//! - No timers, thresholds, process state or second cache: `Hosted::Cache` owns
//!   storage, locks and retention; `Hosted::Stage` owns telemetry;
//!   `Hosted::Digest` owns hashing.

// `Stage/Cache.rs` is declared through `#[path = "Stage/Cache.rs"]` from
// `Stage.rs`, so a plain `pub mod Verification;` would resolve to
// `Stage/Verification.rs`; name the real sibling file explicitly.
#[path = "Cache/Verification.rs"]
pub mod Verification;

/// Schema tag of one stage-cache marker.
pub const Schema: &str = "land.stage-cache/1";

/// One recorded stage output and its digest.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	/// Output location: a repository-relative or absolute path,
	/// `Target/Knowledge.redb#<Section>` for derived rows, or a virtual
	/// non-file row such as `derivation:<Domain>#Output` for a verified
	/// derivation output digest.
	pub At: String,

	/// Digest recorded for this output when the stage ran.
	pub Digest: String,
}

/// Canonical digest of the recorded output rows: one `At\tDigest` part per
/// output in recorded order through `Hosted::Stage::Digest_Parts`.
pub fn Digest_Outputs(Outputs: &[Output]) -> String {
	let Parts: Vec<String> = Outputs
		.iter()
		.map(|Each| format!("{}\t{}", Each.At, Each.Digest))
		.collect();

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	super::Digest_Parts(&Refs)
}

/// Typed stage-cache record stored under the stage's manager slot.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Marker {
	/// Schema tag (`Schema`).
	pub Schema: String,

	/// Canonical stage identifier (for example `Maintain.Provenance`).
	pub Stage: String,

	/// Generator or owner version identity.
	pub Generator: String,

	/// Digest of the stage's inputs.
	pub Input_Digest: String,

	/// Digest of the configuration relevant to the stage's outputs.
	pub Configuration_Digest: String,

	/// Digest of the recorded output rows.
	pub Output_Digest: String,

	/// Recorded outputs.
	pub Outputs: Vec<Output>,
}

impl Marker {
	/// Build one marker for `Identity` from a successful stage run.
	///
	/// `Output_Digest` must equal `Digest_Outputs(&Outputs)`; `Probe` and
	/// `Record` reject a marker whose recorded digest does not match its rows.
	pub fn New(
		Stage: &str,

		Identity: &Identity,

		Output_Digest: &str,

		Outputs: Vec<Output>,
	) -> Self {
		Marker {
			Schema: Schema.to_string(),

			Stage: Stage.to_string(),

			Generator: Identity.Generator.clone(),

			Input_Digest: Identity.Input_Digest.clone(),

			Configuration_Digest: Identity.Configuration_Digest.clone(),

			Output_Digest: Output_Digest.to_string(),

			Outputs,
		}
	}

	/// Whether the marker schema and every identity field match `Identity`.
	pub fn Matches(&self, Identity: &Identity) -> bool {
		self.Schema == Schema
			&& self.Generator == Identity.Generator
			&& self.Input_Digest == Identity.Input_Digest
			&& self.Configuration_Digest == Identity.Configuration_Digest
	}
}

/// Content address of one stage: slot, generator/owner version, input digest
/// and relevant configuration digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
	/// Safe cache namespace (lowercase ASCII letters, digits, `-`, `_`, `.`).
	pub Namespace: String,

	/// Logical slot name inside the namespace.
	pub Name: String,

	/// Generator or owner version identity.
	pub Generator: String,

	/// Digest of the stage's inputs.
	pub Input_Digest: String,

	/// Digest of the configuration relevant to the stage's outputs.
	pub Configuration_Digest: String,
}

impl Identity {
	/// Start an identity for `Namespace`/`Name` with a generator identity;
	/// input and configuration digests start empty and must be set with
	/// `With_Input` and `With_Configuration`.
	pub fn New(Namespace: &str, Name: &str, Generator: &str) -> Self {
		Identity {
			Namespace: Namespace.to_string(),

			Name: Name.to_string(),

			Generator: Generator.to_string(),

			Input_Digest: String::new(),

			Configuration_Digest: String::new(),
		}
	}

	/// Set the input digest.
	pub fn With_Input(mut self, Input_Digest: &str) -> Self {
		self.Input_Digest = Input_Digest.to_string();

		self
	}

	/// Set the relevant configuration digest.
	pub fn With_Configuration(mut self, Configuration_Digest: &str) -> Self {
		self.Configuration_Digest = Configuration_Digest.to_string();

		self
	}

	/// Whether every identity field is present and the namespace is safe.
	pub fn Valid(&self) -> bool {
		crate::Cache::Key::Valid_Identifier(&self.Namespace)
			&& !self.Name.is_empty()
			&& !self.Name.contains('\0')
			&& !self.Generator.is_empty()
			&& !self.Input_Digest.is_empty()
			&& !self.Configuration_Digest.is_empty()
	}

	/// The manager key for this identity; refuses an incomplete identity.
	pub fn Key(&self) -> Result<crate::Cache::Key::Key, String> {
		if !self.Valid() {
			return Err(format!(
				"invalid stage cache identity {}/{}",
				self.Namespace, self.Name
			));
		}

		let Producer = super::Digest_Parts(&[
			"land.stage-cache-producer/1",
			&self.Namespace,
			&self.Name,
			&self.Generator,
		]);

		let Source = super::Digest_Parts(&[
			"land.stage-cache-source/1",
			&self.Input_Digest,
			&self.Configuration_Digest,
		]);

		crate::Cache::Key::Key::Of(
			&self.Namespace,
			&self.Name,
			&Producer,
			&Source,
		)
	}
}

/// Result of checking recorded outputs against the current tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Output_State {
	/// Every recorded output exists and matches its recorded digest.
	Current,

	/// A recorded output is absent or unreadable.
	Missing,

	/// A recorded output exists but its digest differs.
	Changed,
}

/// Result of one stage-cache probe.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Probe {
	/// Key matched and every recorded output is current: skip the stage body.
	Hit(Marker),

	/// The stage body must run; `Cache` and `Why` describe the decision.
	Miss { Cache: super::Cache_Status, Why: super::Why_Rebuilt },
}

impl Probe {
	/// Cache outcome of the probe.
	pub fn Cache(&self) -> super::Cache_Status {
		match self {
			Probe::Hit(_) => super::Cache_Status::Hit,

			Probe::Miss { Cache, .. } => *Cache,
		}
	}

	/// Why the stage ran or its outputs were rebuilt.
	pub fn Why(&self) -> super::Why_Rebuilt {
		match self {
			Probe::Hit(_) => super::Why_Rebuilt::Current,

			Probe::Miss { Why, .. } => *Why,
		}
	}

	/// Whether the stage body can be skipped.
	pub fn Is_Hit(&self) -> bool { matches!(self, Probe::Hit(_)) }

	/// The recorded marker of a hit.
	pub fn Marker(&self) -> Option<&Marker> {
		match self {
			Probe::Hit(Marker) => Some(Marker),

			Probe::Miss { .. } => None,
		}
	}
}

/// The stage-cache manager for one Land root.
pub fn Manager_Of(Root: &std::path::Path) -> crate::Cache::Manager::Manager {
	crate::Cache::Manager::Manager::New(
		crate::Cache::Layout::Resolve(Root, crate::Cache::Layout::Kind::Stage),
		crate::Cache::Policy::CachePolicyRow::Persistent().With_Limits(
			crate::Cache::Layout::Limits(crate::Cache::Layout::Kind::Stage),
		),
	)
}

/// Directory below the manager root holding content-addressed output objects.
pub const Objects_Directory: &str = crate::Cache::Object::Directory;

/// Directory below the manager root holding content-addressed directory
/// manifests (`Hosted::Digest::Tree::Manifest` bytes keyed by tree digest).
pub const Trees_Directory: &str = crate::Cache::Object::Trees_Directory;

/// Path of the content-addressed object for a canonical digest.
pub fn Object_Path(
	Manager: &crate::Cache::Manager::Manager,

	Digest: &str,
) -> Option<std::path::PathBuf> {
	crate::Cache::Object::Path(Manager.Root(), Digest)
}

/// Store `Bytes` as the content-addressed object `Digest` when absent.
///
/// Refuses a non-canonical digest, bytes that do not hash to `Digest`, or a
/// failed atomic write; an already-present object whose bytes still hash to
/// `Digest` is accepted without a rewrite, while a corrupt object is replaced
/// atomically with the verified bytes. Delegates to `Hosted::Cache::Object`.
pub fn Store_Object(
	Manager: &crate::Cache::Manager::Manager,

	Digest: &str,

	Bytes: &[u8],
) -> bool {
	crate::Cache::Object::Store(Manager.Root(), Digest, Bytes)
}

/// Read and verify the content-addressed object `Digest`; `None` when absent,
/// non-canonical or corrupt. Delegates to `Hosted::Cache::Object`.
pub fn Read_Object(
	Manager: &crate::Cache::Manager::Manager,

	Digest: &str,
) -> Option<Vec<u8>> {
	crate::Cache::Object::Read(Manager.Root(), Digest)
}

/// Path of the content-addressed directory manifest for a canonical digest.
pub fn Tree_Object_Path(
	Manager: &crate::Cache::Manager::Manager,

	Digest: &str,
) -> Option<std::path::PathBuf> {
	crate::Cache::Object::Tree_Path(Manager.Root(), Digest)
}

/// Store `Bytes` as the directory manifest `Digest` when absent.
///
/// Refuses a non-canonical digest, manifest bytes that do not hash to `Digest`,
/// or a failed atomic write; a corrupt existing manifest is replaced atomically
/// with the verified bytes. Delegates to `Hosted::Cache::Object`.
pub fn Store_Tree_Object(
	Manager: &crate::Cache::Manager::Manager,

	Digest: &str,

	Bytes: &[u8],
) -> bool {
	crate::Cache::Object::Store_Tree(Manager.Root(), Digest, Bytes)
}

/// Read and verify the directory manifest `Digest`; `None` when absent,
/// non-canonical or corrupt. Delegates to `Hosted::Cache::Object`.
pub fn Read_Tree_Object(
	Manager: &crate::Cache::Manager::Manager,

	Digest: &str,
) -> Option<Vec<u8>> {
	crate::Cache::Object::Read_Tree(Manager.Root(), Digest)
}

/// Remove unreferenced canonical objects and stale atomic-write temp files
/// below `<manager root>/objects` once they are at least `Grace` old.
///
/// `Referenced` names every digest still claimed by a decoded consumer record;
/// a referenced object is never removed regardless of age. Non-canonical names
/// are never touched. Returns how many files were removed. Delegates to
/// `Hosted::Cache::Object::Sweep`.
pub fn Sweep_Objects(
	Manager: &crate::Cache::Manager::Manager,

	Referenced: &BBTreeSet<String>,

	Grace: std::time::Duration,
) -> u64 {
	crate::Cache::Object::Sweep(Manager.Root(), Referenced, Grace).Total()
}

/// Remove unreferenced canonical directory manifests and stale atomic-write
/// temp files below `<manager root>/trees` once they are at least `Grace` old;
/// referenced manifests and non-canonical names are never touched. Delegates to
/// `Hosted::Cache::Object::Sweep_Trees`.
pub fn Sweep_Trees(
	Manager: &crate::Cache::Manager::Manager,

	Referenced: &BBTreeSet<String>,

	Grace: std::time::Duration,
) -> u64 {
	crate::Cache::Object::Sweep_Trees(Manager.Root(), Referenced, Grace).Total()
}

/// The safe plain-file path of one recorded output below `Root`.
///
/// Accepts a root-relative path with only normal components, or a legacy
/// absolute path inside `Root` (normalized to its root-relative form). Refuses
/// section (`#`), empty, parent-traversal and outside-root paths.
pub fn Output_Path(
	Root: &std::path::Path,

	At: &str,
) -> Option<std::path::PathBuf> {
	if At.is_empty() || At.contains('#') {
		return None;
	}

	let Given = std::path::Path::new(At);

	let Relative = match Given.is_absolute() {
		true => Given.strip_prefix(Root).ok()?.to_path_buf(),

		false => Given.to_path_buf(),
	};

	let mut Parts = Vec::new();

	for Component in Relative.components() {
		match Component {
			std::path::Component::Normal(Part) => Parts.push(Part),

			std::path::Component::CurDir => {},

			_ => return None,
		}
	}

	if Parts.is_empty() {
		return None;
	}

	let mut Out = Root.to_path_buf();

	for Part in Parts {
		Out.push(Part);
	}

	Some(Out)
}

/// Output location class derived from the recorded `At` selector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Output_Class {
	File,

	File_Section,

	Section,

	Virtual,
}

/// Whether `At` names a stage-owned outcome section row:
/// `gate:<Name>#Outcome`, `validate:<Name>#Report` or
/// `impact:<Name>#Outcome`. Outcome sections are Section class: canonical bytes
/// are stored through `Record_With`'s section reader and referenced by
/// `Collect`, and only the owning caller's output checker verifies them; they
/// are never restored generically.
pub fn Outcome_Section(At: &str) -> bool {
	let Some((Head, Field)) = At.split_once('#') else {
		return false;
	};

	if Field.is_empty() || Head.contains('/') || Head.contains('\\') {
		return false;
	}

	let Some((Kind, Name)) = Head.split_once(':') else {
		return false;
	};

	if Name.is_empty() || Name.contains(':') || Name.contains('/') {
		return false;
	}

	matches!(
		(Kind, Field),
		("gate", "Outcome") | ("validate", "Report") | ("impact", "Outcome")
	)
}

/// Whether `At` names a caller-verified virtual identity row:
/// `derivation:<Domain>#Output` or `fact:<Name>#Output`. Virtual rows are
/// never object-stored or restored; the owning caller verifies their digest
/// against current state on every probe.
pub fn Virtual_Identity(At: &str) -> bool {
	if crate::Derivation::Output_Identity_Domain(At).is_some() {
		return true;
	}

	let Some((Head, Field)) = At.split_once('#') else {
		return false;
	};

	if Field != "Output" || Head.contains('/') || Head.contains('\\') {
		return false;
	}

	let Some((Kind, Name)) = Head.split_once(':') else {
		return false;
	};

	Kind == "fact" && !Name.is_empty() && !Name.contains(':')
}

fn Classify(At: &str) -> Output_Class {
	if Virtual_Identity(At) {
		return Output_Class::Virtual;
	}

	if At.starts_with("Target/Knowledge.redb#") || Outcome_Section(At) {
		return Output_Class::Section;
	}

	if At.contains('#') {
		return Output_Class::File_Section;
	}

	Output_Class::File
}

/// The plain file path of a file or file-section output below `Root`.
fn File_Path(Root: &std::path::Path, At: &str) -> Option<std::path::PathBuf> {
	match Classify(At) {
		Output_Class::File => Output_Path(Root, At),

		Output_Class::File_Section => {
			let (Path, Selector) = At.split_once('#')?;

			if Selector.is_empty() {
				return None;
			}

			Output_Path(Root, Path)
		},

		_ => None,
	}
}

/// Join one manifest relative path below `Base`, refusing traversal,
/// absolute, drive, backslash and empty components.
fn Safe_Join(
	Base: &std::path::Path,

	Relative: &str,
) -> Option<std::path::PathBuf> {
	if Relative.is_empty()
		|| Relative.starts_with('/')
		|| Relative.contains('\\')
		|| Relative.contains(':')
	{
		return None;
	}

	let mut Out = Base.to_path_buf();

	for Part in Relative.split('/') {
		if Part.is_empty() || Part == "." || Part == ".." {
			return None;
		}

		Out.push(Part);
	}

	Some(Out)
}

/// Restore one missing or altered file or file-section output from its
/// verified content-addressed object.
fn Restore_File(
	Manager: &crate::Cache::Manager::Manager,

	Root: &std::path::Path,

	Each: &Output,
) -> bool {
	let Some(Path) = File_Path(Root, &Each.At) else {
		return false;
	};

	if crate::Digest::File::Fn(&Path).ok().as_deref()
		== Some(Each.Digest.as_str())
	{
		return false;
	}

	let Some(Bytes) = Read_Object(Manager, &Each.Digest) else {
		return false;
	};

	if crate::File::WriteChangedBytes::Fn(&Path, &Bytes).is_err() {
		return false;
	}

	crate::Digest::File::Fn(&Path).ok().as_deref() == Some(Each.Digest.as_str())
}

/// Restore one directory output from its verified manifest and child objects;
/// the complete tree digest must equal the recorded digest after writing.
fn Restore_Directory(
	Manager: &crate::Cache::Manager::Manager,

	Each: &Output,

	Dir: &std::path::Path,
) -> bool {
	let Some(Manifest) = Read_Tree_Object(Manager, &Each.Digest) else {
		return false;
	};

	let Ok(Rows) = crate::Digest::Tree::Parse_Manifest(&Manifest) else {
		return false;
	};

	let Existed = Dir.is_dir();

	if std::fs::create_dir_all(Dir).is_err() {
		return false;
	}

	let mut Changed = !Existed;

	for (Relative, Digest) in &Rows {
		let Some(At) = Safe_Join(Dir, Relative) else {
			return false;
		};

		if crate::Digest::File::Fn(&At).ok().as_deref() == Some(Digest.as_str())
		{
			continue;
		}

		let Some(Bytes) = Read_Object(Manager, Digest) else {
			return false;
		};

		if crate::File::WriteChangedBytes::Fn(&At, &Bytes).is_err() {
			return false;
		}

		if crate::Digest::File::Fn(&At).ok().as_deref() != Some(Digest.as_str())
		{
			return false;
		}

		Changed = true;
	}

	match crate::Digest::Tree::Directory(Dir) {
		Ok((Actual, _)) if Actual == Each.Digest => Changed,

		_ => false,
	}
}

/// Restore one plain file or directory output from verified objects.
fn Restore_Plain_Output(
	Manager: &crate::Cache::Manager::Manager,

	Root: &std::path::Path,

	Each: &Output,
) -> bool {
	let Some(At) = Output_Path(Root, &Each.At) else {
		return false;
	};

	if At.is_dir() {
		if std::path::Path::new(&Each.At).is_absolute() {
			return false;
		}

		return Restore_Directory(Manager, Each, &At);
	}

	if At.is_file() {
		return Restore_File(Manager, Root, Each);
	}

	// Missing: the object namespace disambiguates file and directory; when
	// both or neither exist the restore refuses and the stage re-derives.
	let Has_Tree = Tree_Object_Path(Manager, &Each.Digest)
		.is_some_and(|Path| Path.is_file());

	let Has_File =
		Object_Path(Manager, &Each.Digest).is_some_and(|Path| Path.is_file());

	match (Has_Tree, Has_File) {
		(true, false) => Restore_Directory(Manager, Each, &At),

		(false, true) => Restore_File(Manager, Root, Each),

		_ => false,
	}
}

fn Restore_Outputs<F>(
	Manager: &crate::Cache::Manager::Manager,

	Root: &std::path::Path,

	Outputs: &[Output],

	Restore_Section: &F,
) -> usize
where
	F: Fn(&Output, &[u8]) -> bool, {
	let mut Restored = 0usize;

	for Each in Outputs {
		if !crate::Digest::Is_Canonical::Fn(&Each.Digest) {
			continue;
		}

		match Classify(&Each.At) {
			Output_Class::Virtual => {},

			Output_Class::Section => {
				let Some(Bytes) = Read_Object(Manager, &Each.Digest) else {
					continue;
				};

				if Restore_Section(Each, &Bytes) {
					Restored += 1;
				}
			},

			Output_Class::File_Section => {
				if Restore_File(Manager, Root, Each) {
					Restored += 1;
				}
			},

			Output_Class::File => {
				if Restore_Plain_Output(Manager, Root, Each) {
					Restored += 1;
				}
			},
		}
	}

	Restored
}

/// Restore missing or altered plain-file, file-section and directory outputs
/// from verified objects.
///
/// Returns how many outputs were restored; section (`Target/Knowledge.redb#`)
/// and virtual derivation identity rows are left untouched (use
/// `Probe_Restore_With` with a section hook), and non-canonical digests are
/// skipped. Directory restore requires the complete
/// `Hosted::Digest::Tree::Directory` digest to equal the recorded digest after
/// writing every manifest row.
pub fn Restore(
	Manager: &crate::Cache::Manager::Manager,

	Root: &std::path::Path,

	Outputs: &[Output],
) -> usize {
	Restore_Outputs(Manager, Root, Outputs, &|_, _| false)
}

/// One output's independent verification outcome.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Verified_Output {
	Current,

	Changed,

	Missing,
}

/// Ordered parallel map over outputs: native uses the shared Rayon pool,
/// wasm keeps the sequential loop.
#[cfg(not(target_family = "wasm"))]
fn Parallel_States<Item, Out>(
	Items: &[Item],

	Work: impl Fn(&Item) -> Out + Sync,
) -> Vec<Out>
where
	Item: Sync,
	Out: Send, {
	crate::Execution::Rayon::Map(Items, Work)
}

/// Ordered parallel map over outputs: wasm has no Rayon pool.
#[cfg(target_family = "wasm")]
fn Parallel_States<Item, Out>(
	Items: &[Item],

	Work: impl Fn(&Item) -> Out + Sync,
) -> Vec<Out>
where
	Item: Sync,
	Out: Send, {
	Items.iter().map(|Each| Work(Each)).collect()
}

/// Fold per-output states in input order: any missing output makes the set
/// missing, otherwise any changed output makes it changed, otherwise current.
fn Fold_States(States: Vec<Verified_Output>) -> Output_State {
	let mut Changed = false;

	for State in States {
		match State {
			Verified_Output::Missing => return Output_State::Missing,

			Verified_Output::Changed => Changed = true,

			Verified_Output::Current => {},
		}
	}

	match Changed {
		true => Output_State::Changed,

		false => Output_State::Current,
	}
}

/// Whether every recorded plain file output exists and matches its digest.
pub fn Files_Current(Outputs: &[Output]) -> Output_State {
	if Outputs.is_empty() {
		return Output_State::Missing;
	}

	// Outputs are independent files; verify their digests concurrently and fold
	// below so the result is identical to the sequential early-exit order.
	let States = Parallel_States(Outputs, |Each| {
		let At = std::path::Path::new(&Each.At);

		if !At.is_file() {
			return Verified_Output::Missing;
		}

		match crate::Digest::File::Fn(At) {
			Ok(Digest) if Digest == Each.Digest => Verified_Output::Current,

			Ok(_) => Verified_Output::Changed,

			Err(_) => Verified_Output::Missing,
		}
	});

	Fold_States(States)
}

/// Whether every recorded plain file output exists and matches its digest
/// when relative paths resolve against `Root`.
///
/// A legacy absolute path inside `Root` resolves to that file; an absolute
/// path outside `Root` (for example a marker recorded by another worktree
/// before outputs became root-relative) is `Missing`, so a shared marker can
/// never hit on files that exist only in a different worktree.
pub fn Files_Current_At(
	Root: &std::path::Path,

	Outputs: &[Output],
) -> Output_State {
	if Outputs.is_empty() {
		return Output_State::Missing;
	}

	let States = Parallel_States(Outputs, |Each| {
		let Given = std::path::Path::new(&Each.At);

		let At = match Given.is_absolute() {
			true => {
				match Given.strip_prefix(Root) {
					Ok(Relative) => Root.join(Relative),

					Err(_) => return Verified_Output::Missing,
				}
			},

			false => Root.join(Given),
		};

		if !At.is_file() {
			return Verified_Output::Missing;
		}

		match crate::Digest::File::Fn(&At) {
			Ok(Digest) if Digest == Each.Digest => Verified_Output::Current,

			Ok(_) => Verified_Output::Changed,

			Err(_) => Verified_Output::Missing,
		}
	});

	Fold_States(States)
}

/// Whether every recorded output is current below `Root` for the generic
/// file, file-section and directory classes.
///
/// Plain files and `file#Selector` file-section rows are checked by file
/// existence and SHA-256; a directory at a recorded file path or a file at a
/// recorded directory path is compared through
/// `Hosted::Digest::Tree::Directory`. Section (`Target/Knowledge.redb#...`) and
/// virtual derivation identity rows cannot be verified here and are always
/// `Missing`; their owning callers use Maintain's declared-output checker or
/// `Hosted::Derivation::Verify_Stage_Outputs`.
pub fn Outputs_Current_At(
	Root: &std::path::Path,

	Outputs: &[Output],
) -> Output_State {
	if Outputs.is_empty() {
		return Output_State::Missing;
	}

	let States = Parallel_States(Outputs, |Each| {
		match Classify(&Each.At) {
			Output_Class::Virtual | Output_Class::Section => {
				Verified_Output::Missing
			},

			Output_Class::File_Section => {
				let Some(At) = File_Path(Root, &Each.At) else {
					return Verified_Output::Missing;
				};

				if !At.is_file() {
					return Verified_Output::Missing;
				}

				match crate::Digest::File::Fn(&At) {
					Ok(Digest) if Digest == Each.Digest => {
						Verified_Output::Current
					},

					Ok(_) => Verified_Output::Changed,

					Err(_) => Verified_Output::Missing,
				}
			},

			Output_Class::File => {
				let Some(At) = Output_Path(Root, &Each.At) else {
					return Verified_Output::Missing;
				};

				if At.is_dir() {
					match crate::Digest::Tree::Directory(&At) {
						Ok((Digest, _)) if Digest == Each.Digest => {
							Verified_Output::Current
						},

						Ok(_) => Verified_Output::Changed,

						Err(_) => Verified_Output::Missing,
					}
				} else if At.is_file() {
					match crate::Digest::File::Fn(&At) {
						Ok(Digest) if Digest == Each.Digest => {
							Verified_Output::Current
						},

						Ok(_) => Verified_Output::Changed,

						Err(_) => Verified_Output::Missing,
					}
				} else {
					Verified_Output::Missing
				}
			},
		}
	});

	Fold_States(States)
}

/// Probe the shared stage cache for `Identity` and record the decision in
/// `Hosted::Cache::Metrics::Shared()` (`Hit`, `Miss`, or `Skip` for a disabled
/// cache; a corrupt read also records `Observe_Corrupt`).
///
/// Returns `Probe::Hit` only when the full key identity matches, the decoded
/// marker repeats the identity fields, records a non-empty output list whose
/// `Output_Digest` equals `Digest_Outputs(&Outputs)`, and `Outputs_Current`
/// accepts every recorded output. Never writes and never panics.
pub fn Probe(
	Manager: &crate::Cache::Manager::Manager,

	Identity: &Identity,

	Outputs_Current: impl Fn(&[Output]) -> Output_State,
) -> Probe {
	let Outcome = Probe_Unrecorded(Manager, Identity, Outputs_Current);

	Record_Probe(&Outcome);

	Outcome
}

/// Record one probe decision in the shared process-local cache metrics.
fn Record_Probe(Outcome: &Probe) {
	match Outcome.Cache() {
		super::Cache_Status::Hit => crate::Cache::Metrics::Shared().Hit(),

		super::Cache_Status::Repair => crate::Cache::Metrics::Shared().Repair(),

		super::Cache_Status::Miss => crate::Cache::Metrics::Shared().Miss(),

		super::Cache_Status::Skip | super::Cache_Status::Uncached => {
			crate::Cache::Metrics::Shared().Skip()
		},
	}
}

/// Probe without recording process-local decision counters.
fn Probe_Unrecorded(
	Manager: &crate::Cache::Manager::Manager,

	Identity: &Identity,

	Outputs_Current: impl Fn(&[Output]) -> Output_State,
) -> Probe {
	if !crate::Cache::Enabled::Fn() {
		return Probe::Miss {
			Cache: super::Cache_Status::Uncached,

			Why: super::Why_Rebuilt::Cache_Disabled,
		};
	}

	let Key = match Identity.Key() {
		Ok(Key) => Key,

		Err(_) => {
			return Probe::Miss {
				Cache: super::Cache_Status::Miss,

				Why: super::Why_Rebuilt::Uncacheable,
			};
		},
	};

	match Manager.Read::<Marker>(&Key) {
		crate::Cache::Manager::Read::Hit(Record) => {
			if !Record.Matches(Identity) {
				return Probe::Miss {
					Cache: super::Cache_Status::Miss,

					Why: super::Why_Rebuilt::Unknown,
				};
			}

			if Record.Outputs.is_empty() {
				return Probe::Miss {
					Cache: super::Cache_Status::Miss,

					Why: super::Why_Rebuilt::Output_Missing,
				};
			}

			if Record.Output_Digest != Digest_Outputs(&Record.Outputs) {
				return Probe::Miss {
					Cache: super::Cache_Status::Miss,

					Why: super::Why_Rebuilt::Unknown,
				};
			}

			match Outputs_Current(&Record.Outputs) {
				Output_State::Current => Probe::Hit(Record),

				Output_State::Missing => {
					Probe::Miss {
						Cache: super::Cache_Status::Miss,

						Why: super::Why_Rebuilt::Output_Missing,
					}
				},

				Output_State::Changed => {
					Probe::Miss {
						Cache: super::Cache_Status::Miss,

						Why: super::Why_Rebuilt::Output_Changed,
					}
				},
			}
		},

		crate::Cache::Manager::Read::Miss => {
			Probe::Miss {
				Cache: super::Cache_Status::Miss,

				Why: super::Why_Rebuilt::Cold,
			}
		},

		crate::Cache::Manager::Read::Stale => {
			let Why = match Previous(Manager, Identity) {
				Some(Previous) => {
					if Previous.Generator != Identity.Generator {
						super::Why_Rebuilt::Generator_Changed
					} else if Previous.Configuration_Digest
						!= Identity.Configuration_Digest
					{
						super::Why_Rebuilt::Configuration_Changed
					} else if Previous.Input_Digest != Identity.Input_Digest {
						super::Why_Rebuilt::Input_Changed
					} else {
						super::Why_Rebuilt::Unknown
					}
				},

				None => super::Why_Rebuilt::Unknown,
			};

			Probe::Miss { Cache: super::Cache_Status::Miss, Why }
		},

		crate::Cache::Manager::Read::Corrupt => {
			crate::Cache::Metrics::Shared().Observe_Corrupt();

			Probe::Miss {
				Cache: super::Cache_Status::Miss,

				Why: super::Why_Rebuilt::Cold,
			}
		},
	}
}

/// Read the previous marker of the stage slot, including before `Record`
/// overwrites it (for example to explain a stale key or delete superseded
/// outputs); only a decodable payload with the current schema is returned.
pub fn Previous(
	Manager: &crate::Cache::Manager::Manager,

	Identity: &Identity,
) -> Option<Marker> {
	Manager
		.Entries()
		.into_iter()
		.find(|Entry| {
			Entry.Namespace == Identity.Namespace && Entry.Name == Identity.Name
		})
		.and_then(|Entry| serde_json::from_value::<Marker>(Entry.Payload).ok())
		.filter(|Marker| Marker.Schema == Schema)
}

/// `Probe` with verified object restore on an output miss.
///
/// Takes one advisory slot lease before probing so a concurrent collection
/// cannot evict the entry while the marker is read and its objects restored.
/// On an `Output_Missing` or `Output_Changed` miss with a valid matching
/// marker, restores missing or altered plain-file, file-section and directory
/// outputs from verified objects into `Root` and re-checks `Outputs_Current`;
/// a restored current output set is `Probe::Hit`. Section outputs are left to
/// the owning caller's hook (`Probe_Restore_With`); `Probe_Restore` refuses
/// every section row. Never records; use only on write paths (check paths keep
/// `Probe` so they never mutate the tree).
pub fn Probe_Restore(
	Manager: &crate::Cache::Manager::Manager,

	Root: &std::path::Path,

	Identity: &Identity,

	Outputs_Current: impl Fn(&[Output]) -> Output_State,
) -> Probe {
	Probe_Restore_With(Manager, Root, Identity, Outputs_Current, |_, _| false)
}

/// `Probe_Restore` with a section restore hook.
///
/// For every recorded section row (`Target/Knowledge.redb#...`) whose
/// content-addressed object bytes verify against the recorded digest,
/// `Restore_Section(&Output, &Verified_Bytes)` owns decoding and publishing
/// the section through its typed owner and returns whether it restored it; a
/// refused section leaves the miss in place. The hook is called only on a
/// write path after a valid matching marker and an `Output_Missing` or
/// `Output_Changed` miss.
pub fn Probe_Restore_With<F>(
	Manager: &crate::Cache::Manager::Manager,

	Root: &std::path::Path,

	Identity: &Identity,

	Outputs_Current: impl Fn(&[Output]) -> Output_State,

	Restore_Section: F,
) -> Probe
where
	F: Fn(&Output, &[u8]) -> bool, {
	let (Outcome, Repaired) = Probe_Restore_Unrecorded(
		Manager,
		Root,
		Identity,
		Outputs_Current,
		Restore_Section,
	);

	if Repaired && Outcome.Is_Hit() {
		crate::Cache::Metrics::Shared().Repair();
	} else {
		Record_Probe(&Outcome);
	}

	Outcome
}

/// `Probe_Restore_With` without recording process-local decision counters;
/// returns whether a verified restore made the outputs current.
fn Probe_Restore_Unrecorded<F>(
	Manager: &crate::Cache::Manager::Manager,

	Root: &std::path::Path,

	Identity: &Identity,

	Outputs_Current: impl Fn(&[Output]) -> Output_State,

	Restore_Section: F,
) -> (Probe, bool)
where
	F: Fn(&Output, &[u8]) -> bool, {
	let Key = match (crate::Cache::Enabled::Fn(), Identity.Key()) {
		(true, Ok(Key)) => Some(Key),

		_ => None,
	};

	let _Lease = Key.as_ref().and_then(|Each| Manager.Lease(Each));

	let First = Probe_Unrecorded(Manager, Identity, &Outputs_Current);

	if First.Is_Hit() {
		return (First, false);
	}

	let Why = First.Why();

	if !matches!(
		Why,
		super::Why_Rebuilt::Output_Missing | super::Why_Rebuilt::Output_Changed
	) {
		return (First, false);
	}

	let Some(Key) = Key else {
		return (First, false);
	};

	let Record = match Manager.Read::<Marker>(&Key) {
		crate::Cache::Manager::Read::Hit(Record)
			if Record.Matches(Identity)
				&& !Record.Outputs.is_empty()
				&& Record.Output_Digest == Digest_Outputs(&Record.Outputs) =>
		{
			Record
		},

		_ => return (First, false),
	};

	if Restore_Outputs(Manager, Root, &Record.Outputs, &Restore_Section) == 0 {
		return (First, false);
	}

	match Outputs_Current(&Record.Outputs) {
		Output_State::Current => (Probe::Hit(Record), true),

		Output_State::Missing => {
			(
				Probe::Miss {
					Cache: super::Cache_Status::Miss,

					Why: super::Why_Rebuilt::Output_Missing,
				},
				false,
			)
		},

		Output_State::Changed => {
			(
				Probe::Miss {
					Cache: super::Cache_Status::Miss,

					Why: super::Why_Rebuilt::Output_Changed,
				},
				false,
			)
		},
	}
}

/// Bounded collection of stage-cache entries, objects and directory manifests.
///
/// Delegates to `Hosted::Cache::Collect::Run` with the stage-cache label,
/// `Keep`, a content closure over decoded `Marker` rows (file/section objects,
/// directory manifests and manifest child objects, and their referenced bytes)
/// and both object and tree sweeps enabled. Leased entries and their objects
/// are never removed; non-canonical names are untouched. Best effort: lock
/// contention or filesystem failures leave the cache intact.
pub fn Collect(
	Manager: &crate::Cache::Manager::Manager,

	Keep: Option<&crate::Cache::Key::Key>,
) -> crate::Cache::Stats::Snapshot {
	Collect_With_Dead(Manager, Keep, &|_| false).Snapshot
}

/// Bounded collection with an owner-specific dead-entry predicate.
///
/// Runs the same `Hosted::Cache::Collect::Run` pass as `Collect` (stage-cache
/// label, content closure over decoded `Marker` rows, object and tree sweeps,
/// guarded eviction of leased entries) after evicting every entry named by
/// `Dead`. Used by the shared verification ledger to prune removed
/// validators, gate checks, certificates, scenarios and stages, invalidated
/// generators and corrupt verification rows through the one cache owner.
/// Records the removed entries, temp files and objects in
/// `Hosted::Cache::Metrics::Shared().Pruned(...)`, so every stage, package,
/// verification and documentation GC feeds the one aggregate cache snapshot.
pub fn Collect_With_Dead(
	Manager: &crate::Cache::Manager::Manager,

	Keep: Option<&crate::Cache::Key::Key>,

	Dead: &dyn Fn(&crate::Cache::Entry::Entry) -> bool,
) -> crate::Cache::Collect::Report {
	let Root = Manager.Root().to_path_buf();

	let Content = |Entries: &[crate::Cache::Entry::Entry]| {
		Referenced_Content(&Root, Entries)
	};

	let Content_Ref: &dyn Fn(
		&[crate::Cache::Entry::Entry],
	) -> crate::Cache::Collect::Content = &Content;

	let Report = crate::Cache::Collect::Run(
		Manager,
		crate::Cache::Collect::Options {
			Label: crate::Cache::Layout::Kind::Stage.Directory(),

			Keep,

			Dead: Some(Dead),

			Content: Content_Ref,

			Sweep_Objects: true,

			Sweep_Trees: true,
		},
	);

	crate::Cache::Metrics::Shared().Pruned(
		Report.Evicted,
		Report.Temps_Removed,
		Report.Objects_Removed,
	);

	Report
}

/// Referenced content digests and total on-disk bytes across file/section
/// objects and directory manifests, including manifest child files.
fn Referenced_Content(
	Root: &std::path::Path,

	Entries: &[crate::Cache::Entry::Entry],
) -> crate::Cache::Collect::Content {
	let Objects = Root.join(Objects_Directory);

	let Trees = Root.join(Trees_Directory);

	let mut Object_Refs = BBTreeSet::new();

	let mut Tree_Refs = BBTreeSet::new();

	for Entry in Entries {
		if Entry.Key().is_err() {
			continue;
		}

		let Ok(Record) =
			serde_json::from_value::<Marker>(Entry.Payload.clone())
		else {
			continue;
		};

		if Record.Schema != Schema {
			continue;
		}

		for Each in &Record.Outputs {
			if !crate::Digest::Is_Canonical::Fn(&Each.Digest) {
				continue;
			}

			match Classify(&Each.At) {
				// Virtual rows are never object-stored themselves, but a report
				// row (derivation:VerificationReport.*#Output) records the
				// digest of the report object stored under objects/<digest>;
				// referencing it keeps that object alive while the marker
				// survives.
				Output_Class::Virtual => {
					Object_Refs.insert(Each.Digest.clone());
				},

				Output_Class::Section | Output_Class::File_Section => {
					Object_Refs.insert(Each.Digest.clone());
				},

				Output_Class::File => {
					let Has_Tree =
						crate::Cache::Object::Tree_Path(Root, &Each.Digest)
							.is_some_and(|Path| Path.is_file());

					if Has_Tree {
						Tree_Refs.insert(Each.Digest.clone());

						if let Some(Manifest) =
							crate::Cache::Object::Read_Tree(Root, &Each.Digest)
						{
							if let Ok(Rows) =
								crate::Digest::Tree::Parse_Manifest(&Manifest)
							{
								for (_, Child) in Rows {
									Object_Refs.insert(Child);
								}
							}
						}
					} else {
						Object_Refs.insert(Each.Digest.clone());
					}
				},
			}
		}
	}

	let mut Total = 0u64;

	for Digest in &Object_Refs {
		Total += std::fs::metadata(Objects.join(Digest))
			.map(|Meta| Meta.len())
			.unwrap_or(0);
	}

	for Digest in &Tree_Refs {
		Total += std::fs::metadata(Trees.join(Digest))
			.map(|Meta| Meta.len())
			.unwrap_or(0);
	}

	crate::Cache::Collect::Content {
		Objects: Object_Refs,

		Trees: Tree_Refs,

		Bytes: Total,
	}
}

/// Store one file path as the verified content-addressed object `Digest`
/// without loading the file whole: an existing verified object is left
/// untouched after the source digest is re-streamed, and otherwise the file is
/// copied through a hashing reader into the atomic object writer, removing an
/// object whose copied bytes no longer hash to `Digest`.
fn Store_Path_Object(
	Manager: &crate::Cache::Manager::Manager,

	Path: &std::path::Path,

	Digest: &str,
) -> bool {
	crate::Cache::Object::Store_Path(Manager.Root(), Digest, Path)
}

/// Store one file or file-section output as a verified object.
fn Store_File_Object(
	Manager: &crate::Cache::Manager::Manager,

	Root: &std::path::Path,

	Each: &Output,
) -> bool {
	let Some(Path) = File_Path(Root, &Each.At) else {
		return false;
	};

	Store_Path_Object(Manager, &Path, &Each.Digest)
}

/// Store one directory output as its verified manifest and child objects.
fn Store_Directory_Objects(
	Manager: &crate::Cache::Manager::Manager,

	Dir: &std::path::Path,

	Digest: &str,
) -> bool {
	let Ok(Manifest) = crate::Digest::Tree::Manifest(Dir) else {
		return false;
	};

	if crate::Digest::Bytes::Fn(&Manifest) != Digest {
		return false;
	}

	let Ok(Rows) = crate::Digest::Tree::Parse_Manifest(&Manifest) else {
		return false;
	};

	for (Relative, Child) in &Rows {
		let Some(At) = Safe_Join(Dir, Relative) else {
			return false;
		};

		if !Store_Path_Object(Manager, &At, Child.as_str()) {
			return false;
		}
	}

	Store_Tree_Object(Manager, Digest, &Manifest)
}

fn Store_Output_Object<F>(
	Manager: &crate::Cache::Manager::Manager,

	Root: &std::path::Path,

	Each: &Output,

	Read_Section: &F,
) -> bool
where
	F: Fn(&Output) -> Option<Vec<u8>>, {
	match Classify(&Each.At) {
		Output_Class::Virtual => false,

		Output_Class::Section => {
			let Some(Bytes) = Read_Section(Each) else {
				return false;
			};

			if crate::Digest::Bytes::Fn(&Bytes) != Each.Digest {
				return false;
			}

			Store_Object(Manager, &Each.Digest, &Bytes)
		},

		Output_Class::File_Section => Store_File_Object(Manager, Root, Each),

		Output_Class::File => {
			let Some(At) = Output_Path(Root, &Each.At) else {
				return false;
			};

			if At.is_dir() {
				if std::path::Path::new(&Each.At).is_absolute() {
					return false;
				}

				Store_Directory_Objects(Manager, &At, &Each.Digest)
			} else if At.is_file() {
				Store_File_Object(Manager, Root, Each)
			} else {
				false
			}
		},
	}
}

/// Record one successful stage run in the shared cache.
///
/// Stores verified content-addressed objects for plain-file, file-section and
/// directory outputs with canonical digests (see `Record_With` for section
/// outputs), writes the marker atomically and runs `Collect` best effort.
/// Returns whether the marker was written; a disabled cache, an invalid
/// identity, a mismatched marker, an empty output list, an inconsistent output
/// digest or a storage failure is `false` and never fails the stage.
pub fn Record(
	Manager: &crate::Cache::Manager::Manager,

	Root: &std::path::Path,

	Identity: &Identity,

	Marker: &Marker,
) -> bool {
	Record_With(Manager, Root, Identity, Marker, |_| None)
}

/// `Record` with a section reader for `Target/Knowledge.redb#...` outputs.
///
/// `Read_Section(&Output)` returns the canonical section bytes for one recorded
/// section row; the bytes are stored at `objects/<section-sha256>` only when
/// their SHA-256 equals the recorded digest. A row whose section reader
/// returns `None`, mismatched bytes, or a virtual derivation identity row is
/// never object-stored; the marker is still written best effort so same-tree
/// probes stay governed by the caller's output checker and a fresh tree
/// re-derives locally.
pub fn Record_With<F>(
	Manager: &crate::Cache::Manager::Manager,

	Root: &std::path::Path,

	Identity: &Identity,

	Marker: &Marker,

	Read_Section: F,
) -> bool
where
	F: Fn(&Output) -> Option<Vec<u8>>, {
	if !crate::Cache::Enabled::Fn() {
		return false;
	}

	let Key = match Identity.Key() {
		Ok(Key) => Key,

		Err(_) => return false,
	};

	if !Marker.Matches(Identity) {
		return false;
	}

	if Marker.Outputs.is_empty()
		|| Marker.Output_Digest != Digest_Outputs(&Marker.Outputs)
	{
		return false;
	}

	// Hold an advisory slot lease while storing objects and publishing the
	// marker so a concurrent collection never evicts the slot or its objects.
	let _Lease = Manager.Lease(&Key);

	for Each in &Marker.Outputs {
		if !crate::Digest::Is_Canonical::Fn(&Each.Digest) {
			continue;
		}

		// swallow-policy: justified: best-effort output object store; a failed
		// store leaves the cache incomplete but safe
		let _ = Store_Output_Object(Manager, Root, Each, &Read_Section);
	}

	let Written = Manager.Write(&Key, Marker).is_ok();

	if Written {
		crate::Cache::Metrics::Shared().Write();

		// swallow-policy: justified: best-effort prune after write; failure is
		// retried on the next collection
		let _ = Collect(Manager, Some(&Key));
	}

	Written
}

use bbtree::unsync::BBTreeSet;
