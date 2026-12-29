//! # Hosted::Stage::Cache: content-addressed skip-if-unchanged for stages
//!
//! ## Contract
//!
//! - `Identity { Namespace, Name, Generator, Input_Digest,
//!   Configuration_Digest }`: one stage's content address. `Key()` derives the
//!   `Hosted::Cache::Key::Key` whose slot is `(Namespace, Name)`, whose
//!   producer digest is `Digest_Parts("land.stage-cache-producer/1",
//!   Namespace, Name, Generator)` and whose source digest is
//!   `Digest_Parts("land.stage-cache-source/1", Input_Digest,
//!   Configuration_Digest)`. Changing the generator/owner version, any input
//!   digest or any relevant configuration therefore changes the key identity.
//! - `Output { At, Digest }`: one declared stage output (repository-relative
//!   path, absolute path, `Target/Knowledge.redb#<Section>` for derived rows
//!   or a virtual non-file row such as `Hosted::Derivation`'s
//!   `derivation:<Domain>#Output` verified digest) and the digest recorded
//!   when the stage produced it. Rows containing `#` are never object-stored
//!   or restored; the caller's checker verifies them.
//! - `Marker`: the typed `land.stage-cache/1` payload stored through
//!   `Hosted::Cache::Manager`: stage id, full identity fields, output digest
//!   and the recorded `Output` rows. A marker must record at least one output
//!   and its `Output_Digest` must equal `Digest_Outputs(&Outputs)`; a stage
//!   that produced no verifiable output is never cached as a hit.
//! - `Output_State::{Current, Missing, Changed}`: result of checking recorded
//!   outputs. `Files_Current(&[Output])` verifies plain file outputs by
//!   existence and SHA-256 through `Hosted::Digest::File`; stages with
//!   directory, section or derived-row outputs pass their own checker closure
//!   (for example Maintain's declared-output digest).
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
//!   (`Hosted::Cache::Enabled::Fn` is off).
//! - `Record(Manager, Root, Identity, Marker) -> bool`: validates that the
//!   cache is enabled, the marker matches the identity, records a non-empty
//!   output list and its `Output_Digest` equals `Digest_Outputs(&Outputs)`,
//!   stores verified content-addressed objects for plain-file outputs with
//!   canonical digests, writes the marker atomically through `Manager::Write`
//!   and runs `Collect` best effort; a cache failure never fails the stage.
//! - `Digest_Outputs(&[Output]) -> String`: the one canonical digest over the
//!   recorded output rows (`At\tDigest` lines in recorded order through
//!   `Hosted::Stage::Digest_Parts`), recorded in `Marker.Output_Digest`.
//! - `Manager_Of(Root) -> Manager`: the one stage-cache root
//!   `<Hosted::Cache::Shared::Root(Root)>/stage-cache` (the shared
//!   worktree-independent cache base, overridden by `LAND_SHARED_CACHE`) with
//!   persistent retention and limits read from the `LAND_STAGE_CACHE`
//!   environment prefix.
//! - `Objects_Directory` / `Object_Path(Manager, Digest)` /
//!   `Store_Object(Manager, Digest, Bytes)` / `Read_Object(Manager, Digest)`:
//!   content-addressed plain-file output objects stored under
//!   `<manager root>/objects/<sha256>`; a store or read refuses a non-canonical
//!   digest and a read refuses bytes whose SHA-256 differs from the digest, so
//!   a missing or corrupt object is always a miss.
//! - `Output_Path(Root, At) -> Option<PathBuf>`: the safe plain-file path of
//!   one recorded output (root-relative, no `#`, no `..`; a legacy absolute
//!   path inside `Root` is normalized to its root-relative form).
//! - `Restore(Manager, Root, &[Output]) -> usize`: restore missing or altered
//!   plain-file outputs from verified content-addressed objects through
//!   write-if-changed; section (`#`) and directory outputs are left untouched.
//! - `Sweep_Objects(Manager, Referenced, Grace) -> u64`: remove canonical
//!   object files under `<manager root>/objects` that no digest in `Referenced`
//!   names once older than `Grace`, plus stale atomic-write temp files older
//!   than `Grace`; non-canonical names and referenced objects are untouched.
//!   Used by `Collect` and by consumers whose manager root stores objects for
//!   their own typed records (for example Maintain's frontend Sky pages).
//! - `Probe_Restore(Manager, Root, Identity, Outputs_Current) -> Probe`: `Probe`
//!   under a slot lease that, on an `Output_Missing`/`Output_Changed` miss with
//!   a valid matching marker, restores verified objects into `Root` and
//!   re-checks `Outputs_Current`; a restored current output set is a `Hit`, a
//!   missing or corrupt object stays a miss. Never records; write paths only.
//! - `Files_Current_At(Root, &[Output]) -> Output_State`: plain-file checker
//!   resolving recorded paths against `Root` (relative joined to `Root`; a
//!   legacy absolute path inside `Root` resolves, one outside `Root` is
//!   `Missing`).
//! - `Collect(Manager, Keep: Option<&Key>) -> Snapshot`: `Manager::Collect_Keeping`
//!   or `Manager::Collect`, then evicts the oldest unleased entries while
//!   referenced object bytes exceed `Limits.Max_Bytes` through guarded
//!   `Manager::Evict`, then removes canonical object files no remaining marker
//!   references and stale atomic-write temp files once they are older than
//!   `Limits.Temp_Grace`; leased entries and their objects are never removed
//!   and other non-canonical names are untouched.
//! - `Probe::Cache`, `Probe::Why`, `Probe::Is_Hit`, `Probe::Marker`: read the
//!   decision for `Hosted::Stage::Detail`.
//!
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
//!   through `Hosted::Cache::Shared::Root` (main checkout for linked
//!   worktrees, `LAND_SHARED_CACHE` override); `Maintain Clean Cache` on the
//!   main checkout removes `Target/build-reactor`, including this root and its
//!   objects.
//! - Only plain-file outputs recorded as root-relative paths (or legacy
//!   absolute paths inside `Root`) are stored as objects and restored; section
//!   (`#`) and directory outputs stay local-verified and rebuild when another
//!   worktree lacks them. A legacy absolute output path outside `Root` is
//!   `Missing` in `Files_Current_At`, so a shared marker never hits on files
//!   that exist only in another worktree.
//! - Object storage, restore and collection are best effort: a missing or
//!   corrupt object is a miss, `Record` atomically heals a corrupt object from
//!   the current output, and `Collect` only removes canonical objects no
//!   remaining marker references once older than `Limits.Temp_Grace`; leased
//!   entries and their objects are never evicted. Slot leases are advisory
//!   with the manager policy `Lease_Ttl`; an abandoned lease expires.
//! - No timers, thresholds, process state or second cache: `Hosted::Cache`
//!   owns storage, locks and retention; `Hosted::Stage` owns telemetry;
//!   `Hosted::Digest` owns hashing.

/// Schema tag of one stage-cache marker.
pub const Schema:&str = "land.stage-cache/1";

/// One recorded stage output and its digest.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	/// Output location: a repository-relative or absolute path,
	/// `Target/Knowledge.redb#<Section>` for derived rows, or a virtual
	/// non-file row such as `derivation:<Domain>#Output` for a verified
	/// derivation output digest.
	pub At:String,

	/// Digest recorded for this output when the stage ran.
	pub Digest:String,
}

/// Canonical digest of the recorded output rows: one `At\tDigest` part per
/// output in recorded order through `Hosted::Stage::Digest_Parts`.
pub fn Digest_Outputs(Outputs:&[Output]) -> String {
	let Parts:Vec<String> = Outputs
		.iter()
		.map(|Each| format!("{}\t{}", Each.At, Each.Digest))
		.collect();

	let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

	super::Digest_Parts(&Refs)
}

/// Typed stage-cache record stored under the stage's manager slot.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Marker {
	/// Schema tag (`Schema`).
	pub Schema:String,

	/// Canonical stage identifier (for example `Maintain.Provenance`).
	pub Stage:String,

	/// Generator or owner version identity.
	pub Generator:String,

	/// Digest of the stage's inputs.
	pub Input_Digest:String,

	/// Digest of the configuration relevant to the stage's outputs.
	pub Configuration_Digest:String,

	/// Digest of the recorded output rows.
	pub Output_Digest:String,

	/// Recorded outputs.
	pub Outputs:Vec<Output>,
}

impl Marker {
	/// Build one marker for `Identity` from a successful stage run.
	///
	/// `Output_Digest` must equal `Digest_Outputs(&Outputs)`; `Probe` and
	/// `Record` reject a marker whose recorded digest does not match its rows.
	pub fn New(
		Stage:&str,

		Identity:&Identity,

		Output_Digest:&str,

		Outputs:Vec<Output>,
	) -> Self {
		Marker {
			Schema:Schema.to_string(),

			Stage:Stage.to_string(),

			Generator:Identity.Generator.clone(),

			Input_Digest:Identity.Input_Digest.clone(),

			Configuration_Digest:Identity.Configuration_Digest.clone(),

			Output_Digest:Output_Digest.to_string(),

			Outputs,
		}
	}

	/// Whether the marker schema and every identity field match `Identity`.
	pub fn Matches(&self, Identity:&Identity) -> bool {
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
	pub Namespace:String,

	/// Logical slot name inside the namespace.
	pub Name:String,

	/// Generator or owner version identity.
	pub Generator:String,

	/// Digest of the stage's inputs.
	pub Input_Digest:String,

	/// Digest of the configuration relevant to the stage's outputs.
	pub Configuration_Digest:String,
}

impl Identity {
	/// Start an identity for `Namespace`/`Name` with a generator identity;
	/// input and configuration digests start empty and must be set with
	/// `With_Input` and `With_Configuration`.
	pub fn New(Namespace:&str, Name:&str, Generator:&str) -> Self {
		Identity {
			Namespace:Namespace.to_string(),

			Name:Name.to_string(),

			Generator:Generator.to_string(),

			Input_Digest:String::new(),

			Configuration_Digest:String::new(),
		}
	}

	/// Set the input digest.
	pub fn With_Input(mut self, Input_Digest:&str) -> Self {
		self.Input_Digest = Input_Digest.to_string();

		self
	}

	/// Set the relevant configuration digest.
	pub fn With_Configuration(mut self, Configuration_Digest:&str) -> Self {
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
	Miss {
		Cache:super::Cache_Status,

		Why:super::Why_Rebuilt,
	},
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
pub fn Manager_Of(Root:&std::path::Path) -> crate::Cache::Manager::Manager {
	crate::Cache::Manager::Manager::New(
		crate::Cache::Shared::Root(Root).join("stage-cache"),
		crate::Cache::Policy::Struct::Persistent()
			.With_Limits(crate::Cache::Limits::From_Env("LAND_STAGE_CACHE")),
	)
}

/// Directory below the manager root holding content-addressed output objects.
pub const Objects_Directory:&str = "objects";

/// Path of the content-addressed object for a canonical digest.
pub fn Object_Path(
	Manager:&crate::Cache::Manager::Manager,

	Digest:&str,
) -> Option<std::path::PathBuf> {
	crate::Digest::Is_Canonical::Fn(Digest).then(|| {
		Manager.Root().join(Objects_Directory).join(Digest)
	})
}

/// Store `Bytes` as the content-addressed object `Digest` when absent.
///
/// Refuses a non-canonical digest, bytes that do not hash to `Digest`, or a
/// failed atomic write; an already-present object whose bytes still hash to
/// `Digest` is accepted without a rewrite, while a corrupt object is replaced
/// atomically with the verified bytes.
pub fn Store_Object(
	Manager:&crate::Cache::Manager::Manager,

	Digest:&str,

	Bytes:&[u8],
) -> bool {
	let Some(At) = Object_Path(Manager, Digest) else {
		return false;
	};

	if crate::Digest::Bytes::Fn(Bytes) != Digest {
		return false;
	}

	if let Ok(Existing) = std::fs::read(&At) {
		if crate::Digest::Bytes::Fn(&Existing) == Digest {
			return true;
		}
	}

	crate::File::WriteAtomicBytes::Fn(&At, Bytes).is_ok()
}

/// Read and verify the content-addressed object `Digest`; `None` when absent,
/// non-canonical or corrupt.
pub fn Read_Object(
	Manager:&crate::Cache::Manager::Manager,

	Digest:&str,
) -> Option<Vec<u8>> {
	let At = Object_Path(Manager, Digest)?;

	let Bytes = std::fs::read(&At).ok()?;

	(crate::Digest::Bytes::Fn(&Bytes) == Digest).then_some(Bytes)
}

/// Remove unreferenced canonical objects and stale atomic-write temp files
/// below `<manager root>/objects` once they are at least `Grace` old.
///
/// `Referenced` names every digest still claimed by a decoded consumer record;
/// a referenced object is never removed regardless of age. Non-canonical names
/// are never touched. Returns how many files were removed.
pub fn Sweep_Objects(
	Manager:&crate::Cache::Manager::Manager,

	Referenced:&std::collections::BTreeSet<String>,

	Grace:std::time::Duration,
) -> u64 {
	let Objects = Manager.Root().join(Objects_Directory);

	let Now = crate::Time::Now_Millis::Fn();

	let Grace_Millis =
		u64::try_from(Grace.as_millis()).unwrap_or(u64::MAX);

	let mut Removed = 0u64;

	let Ok(Entries) = std::fs::read_dir(&Objects) else {
		return 0;
	};

	for Each in Entries.flatten() {
		let Name = Each.file_name();

		let Some(Digest) = Name.to_str() else {
			continue;
		};

		let Stale_Temp = crate::File::WriteAtomicBytes::Is_Temp(Digest);

		if !Stale_Temp && !crate::Digest::Is_Canonical::Fn(Digest) {
			continue;
		}

		if !Stale_Temp && Referenced.contains(Digest) {
			continue;
		}

		let Ok(Meta) = Each.metadata() else {
			continue;
		};

		let Age = Meta
			.modified()
			.ok()
			.map(crate::Time::Unix_Millis::Fn)
			.map(|Stamp| Now.saturating_sub(Stamp))
			.unwrap_or(0);

		if Age >= Grace_Millis
			&& std::fs::remove_file(Each.path()).is_ok()
		{
			Removed += 1;
		}
	}

	Removed
}

/// The safe plain-file path of one recorded output below `Root`.
///
/// Accepts a root-relative path with only normal components, or a legacy
/// absolute path inside `Root` (normalized to its root-relative form). Refuses
/// section (`#`), empty, parent-traversal and outside-root paths.
pub fn Output_Path(Root:&std::path::Path, At:&str) -> Option<std::path::PathBuf> {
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

/// Restore missing or altered plain-file outputs from verified objects.
///
/// Returns how many files were rewritten; section, directory, non-canonical
/// digest and non-file outputs are left untouched.
pub fn Restore(
	Manager:&crate::Cache::Manager::Manager,

	Root:&std::path::Path,

	Outputs:&[Output],
) -> usize {
	let mut Restored = 0usize;

	for Each in Outputs {
		if !crate::Digest::Is_Canonical::Fn(&Each.Digest) {
			continue;
		}

		let Some(Path) = Output_Path(Root, &Each.At) else {
			continue;
		};

		if crate::Digest::File::Fn(&Path).ok().as_deref()
			== Some(Each.Digest.as_str())
		{
			continue;
		}

		let Some(Bytes) = Read_Object(Manager, &Each.Digest) else {
			continue;
		};

		if crate::File::WriteChangedBytes::Fn(&Path, &Bytes).is_ok() {
			Restored += 1;
		}
	}

	Restored
}

/// Whether every recorded plain file output exists and matches its digest.
pub fn Files_Current(Outputs:&[Output]) -> Output_State {
	if Outputs.is_empty() {
		return Output_State::Missing;
	}

	let mut State = Output_State::Current;

	for Each in Outputs {
		let At = std::path::Path::new(&Each.At);

		if !At.is_file() {
			return Output_State::Missing;
		}

		match crate::Digest::File::Fn(At) {
			Ok(Digest) if Digest == Each.Digest => {},

			Ok(_) => State = Output_State::Changed,

			Err(_) => return Output_State::Missing,
		}
	}

	State
}

/// Whether every recorded plain file output exists and matches its digest
/// when relative paths resolve against `Root`.
///
/// A legacy absolute path inside `Root` resolves to that file; an absolute
/// path outside `Root` (for example a marker recorded by another worktree
/// before outputs became root-relative) is `Missing`, so a shared marker can
/// never hit on files that exist only in a different worktree.
pub fn Files_Current_At(
	Root:&std::path::Path,

	Outputs:&[Output],
) -> Output_State {
	if Outputs.is_empty() {
		return Output_State::Missing;
	}

	let mut State = Output_State::Current;

	for Each in Outputs {
		let Given = std::path::Path::new(&Each.At);

		let At = match Given.is_absolute() {
			true => match Given.strip_prefix(Root) {
				Ok(Relative) => Root.join(Relative),

				Err(_) => return Output_State::Missing,
			},

			false => Root.join(Given),
		};

		if !At.is_file() {
			return Output_State::Missing;
		}

		match crate::Digest::File::Fn(&At) {
			Ok(Digest) if Digest == Each.Digest => {},

			Ok(_) => State = Output_State::Changed,

			Err(_) => return Output_State::Missing,
		}
	}

	State
}

/// Probe the shared stage cache for `Identity`.
///
/// Returns `Probe::Hit` only when the full key identity matches, the decoded
/// marker repeats the identity fields, records a non-empty output list whose
/// `Output_Digest` equals `Digest_Outputs(&Outputs)`, and `Outputs_Current`
/// accepts every recorded output. Never writes and never panics.
pub fn Probe(
	Manager:&crate::Cache::Manager::Manager,

	Identity:&Identity,

	Outputs_Current:impl Fn(&[Output]) -> Output_State,
) -> Probe {
	if !crate::Cache::Enabled::Fn() {
		return Probe::Miss {
			Cache:super::Cache_Status::Uncached,

			Why:super::Why_Rebuilt::Cache_Disabled,
		};
	}

	let Key = match Identity.Key() {
		Ok(Key) => Key,

		Err(_) => {
			return Probe::Miss {
				Cache:super::Cache_Status::Miss,

				Why:super::Why_Rebuilt::Uncacheable,
			}
		},
	};

	match Manager.Read::<Marker>(&Key) {
		crate::Cache::Manager::Read::Hit(Record) => {
			if !Record.Matches(Identity) {
				return Probe::Miss {
					Cache:super::Cache_Status::Miss,

					Why:super::Why_Rebuilt::Unknown,
				};
			}

			if Record.Outputs.is_empty() {
				return Probe::Miss {
					Cache:super::Cache_Status::Miss,

					Why:super::Why_Rebuilt::Output_Missing,
				};
			}

			if Record.Output_Digest != Digest_Outputs(&Record.Outputs) {
				return Probe::Miss {
					Cache:super::Cache_Status::Miss,

					Why:super::Why_Rebuilt::Unknown,
				};
			}

			match Outputs_Current(&Record.Outputs) {
				Output_State::Current => Probe::Hit(Record),

				Output_State::Missing => {
					Probe::Miss {
						Cache:super::Cache_Status::Miss,

						Why:super::Why_Rebuilt::Output_Missing,
					}
				},

				Output_State::Changed => {
					Probe::Miss {
						Cache:super::Cache_Status::Miss,

						Why:super::Why_Rebuilt::Output_Changed,
					}
				},
			}
		},

		crate::Cache::Manager::Read::Miss => {
			Probe::Miss {
				Cache:super::Cache_Status::Miss,

				Why:super::Why_Rebuilt::Cold,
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
					} else if Previous.Input_Digest != Identity.Input_Digest
					{
						super::Why_Rebuilt::Input_Changed
					} else {
						super::Why_Rebuilt::Unknown
					}
				},

				None => super::Why_Rebuilt::Unknown,
			};

			Probe::Miss { Cache:super::Cache_Status::Miss, Why }
		},

		crate::Cache::Manager::Read::Corrupt => {
			Probe::Miss {
				Cache:super::Cache_Status::Miss,

				Why:super::Why_Rebuilt::Cold,
			}
		},
	}
}

/// Read the previous marker of the stage slot to explain a stale key; only a
/// decodable payload with the current schema is returned.
fn Previous(
	Manager:&crate::Cache::Manager::Manager,

	Identity:&Identity,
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
/// marker, restores missing or altered plain-file outputs from verified
/// objects into `Root` and re-checks `Outputs_Current`; a restored current
/// output set is `Probe::Hit`. Never records; use only on write paths (check
/// paths keep `Probe` so they never mutate the tree).
pub fn Probe_Restore(
	Manager:&crate::Cache::Manager::Manager,

	Root:&std::path::Path,

	Identity:&Identity,

	Outputs_Current:impl Fn(&[Output]) -> Output_State,
) -> Probe {
	let Key = match (crate::Cache::Enabled::Fn(), Identity.Key()) {
		(true, Ok(Key)) => Some(Key),

		_ => None,
	};

	let _Lease = Key.as_ref().and_then(|Each| Manager.Lease(Each));

	let First = Probe(Manager, Identity, &Outputs_Current);

	if First.Is_Hit() {
		return First;
	}

	let Why = First.Why();

	if !matches!(
		Why,
		super::Why_Rebuilt::Output_Missing | super::Why_Rebuilt::Output_Changed
	) {
		return First;
	}

	let Some(Key) = Key else {
		return First;
	};

	let Record = match Manager.Read::<Marker>(&Key) {
		crate::Cache::Manager::Read::Hit(Record)
			if Record.Matches(Identity)
				&& !Record.Outputs.is_empty()
				&& Record.Output_Digest == Digest_Outputs(&Record.Outputs) =>
		{
			Record
		},

		_ => return First,
	};

	if Restore(Manager, Root, &Record.Outputs) == 0 {
		return First;
	}

	match Outputs_Current(&Record.Outputs) {
		Output_State::Current => Probe::Hit(Record),

		Output_State::Missing => {
			Probe::Miss {
				Cache:super::Cache_Status::Miss,

				Why:super::Why_Rebuilt::Output_Missing,
			}
		},

		Output_State::Changed => {
			Probe::Miss {
				Cache:super::Cache_Status::Miss,

				Why:super::Why_Rebuilt::Output_Changed,
			}
		},
	}
}

/// Bounded collection of stage-cache entries and unreferenced objects.
///
/// Runs the manager's guarded collection (keeping `Keep` when given), then
/// evicts the oldest unleased entries while referenced object bytes exceed
/// `Limits.Max_Bytes` through guarded `Manager::Evict`, then removes canonical
/// object files no remaining marker references and stale atomic-write temp
/// files once they are older than `Limits.Temp_Grace`. Leased entries and
/// their objects are never removed; other non-canonical names are untouched.
/// Best effort: lock contention or filesystem failures leave the cache intact.
pub fn Collect(
	Manager:&crate::Cache::Manager::Manager,

	Keep:Option<&crate::Cache::Key::Key>,
) -> crate::Cache::Stats::Snapshot {
	let _ = match Keep {
		Some(Key) => Manager.Collect_Keeping(Key),

		None => Manager.Collect(),
	};

	let Limits = Manager.Policy().Limits;

	let Objects = Manager.Root().join(Objects_Directory);

	let mut Records:Vec<(
		crate::Cache::Key::Key,
		crate::Cache::Entry::Entry,
		Marker,
	)> = Vec::new();

	for Entry in Manager.Entries() {
		let Ok(Record) = serde_json::from_value::<Marker>(Entry.Payload.clone())
		else {
			continue;
		};

		if Record.Schema != Schema {
			continue;
		}

		let Ok(Key) = crate::Cache::Key::Key::Of(
			&Entry.Namespace,
			&Entry.Name,
			&Entry.Producer,
			&Entry.Source,
		) else {
			continue;
		};

		Records.push((Key, Entry, Record));
	}

	if let Some(Max_Bytes) = Limits.Max_Bytes {
		let mut Total = Referenced_Bytes(&Objects, &Records);

		if Total > Max_Bytes {
			let mut Order:Vec<(u64, String, crate::Cache::Key::Key)> = Records
				.iter()
				.map(|(Key, Entry, _)| {
					(Entry.Updated, Entry.Name.clone(), Key.clone())
				})
				.collect();

			Order.sort_by(|Left, Right| {
				Left.0.cmp(&Right.0).then_with(|| Left.1.cmp(&Right.1))
			});

			for (_, _, Key) in Order {
				if Total <= Max_Bytes {
					break;
				}

				if Keep.is_some_and(|Keep| Keep.Slot_Of() == Key.Slot_Of()) {
					continue;
				}

				if Manager.Evict(&Key)
					== crate::Cache::Manager::Evict::Removed
				{
					Records.retain(|(Each, _, _)| {
						Each.Slot_Of() != Key.Slot_Of()
					});

					Total = Referenced_Bytes(&Objects, &Records);
				}
			}
		}
	}

	let Referenced = Referenced_Digests(&Records);

	let _ = Sweep_Objects(Manager, &Referenced, Limits.Temp_Grace);

	Manager.Stats()
}

/// Every canonical output digest referenced by the decoded markers.
fn Referenced_Digests(
	Records:&[(
		crate::Cache::Key::Key,
		crate::Cache::Entry::Entry,
		Marker,
	)],
) -> std::collections::BTreeSet<String> {
	let mut Out = std::collections::BTreeSet::new();

	for (_, _, Record) in Records {
		for Each in &Record.Outputs {
			if crate::Digest::Is_Canonical::Fn(&Each.Digest) {
				Out.insert(Each.Digest.clone());
			}
		}
	}

	Out
}

/// Total on-disk bytes of the referenced objects.
fn Referenced_Bytes(
	Objects:&std::path::Path,

	Records:&[(
		crate::Cache::Key::Key,
		crate::Cache::Entry::Entry,
		Marker,
	)],
) -> u64 {
	Referenced_Digests(Records)
		.iter()
		.map(|Digest| {
			std::fs::metadata(Objects.join(Digest))
				.map(|Meta| Meta.len())
				.unwrap_or(0)
		})
		.sum()
}

/// Record one successful stage run in the shared cache.
///
/// Stores verified content-addressed objects for plain-file outputs with
/// canonical digests, writes the marker atomically and runs `Collect` best
/// effort. Returns whether the marker was written; a disabled cache, an
/// invalid identity, a mismatched marker, an empty output list, an
/// inconsistent output digest or a storage failure is `false` and never fails
/// the stage.
pub fn Record(
	Manager:&crate::Cache::Manager::Manager,

	Root:&std::path::Path,

	Identity:&Identity,

	Marker:&Marker,
) -> bool {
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

		let Some(Path) = Output_Path(Root, &Each.At) else {
			continue;
		};

		let Ok(Bytes) = std::fs::read(&Path) else {
			continue;
		};

		if crate::Digest::Bytes::Fn(&Bytes) == Each.Digest {
			Store_Object(Manager, &Each.Digest, &Bytes);
		}
	}

	let Written = Manager.Write(&Key, Marker).is_ok();

	if Written {
		let _ = Collect(Manager, Some(&Key));
	}

	Written
}
