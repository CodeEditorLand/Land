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
//!   path, absolute path or `Target/Knowledge.redb#<Section>`) and the digest
//!   recorded when the stage produced it.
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
//! - `Record(Manager, Identity, Marker) -> bool`: writes the marker when the
//!   cache is enabled, the marker matches the identity, records a non-empty
//!   output list and its `Output_Digest` equals `Digest_Outputs(&Outputs)`;
//!   atomic through `Manager::Write`; a cache failure never fails the stage.
//! - `Digest_Outputs(&[Output]) -> String`: the one canonical digest over the
//!   recorded output rows (`At\tDigest` lines in recorded order through
//!   `Hosted::Stage::Digest_Parts`), recorded in `Marker.Output_Digest`.
//! - `Manager_Of(Root) -> Manager`: the one stage-cache root
//!   `<Root>/Target/build-reactor/stage-cache` with persistent retention and
//!   the shared default limits.
//! - `Probe::Cache`, `Probe::Why`, `Probe::Is_Hit`, `Probe::Marker`: read the
//!   decision for `Hosted::Stage::Detail`.
//!
//! ## Limits
//!
//! - One manager slot per stage `(Namespace, Name)`; a recorded run overwrites
//!   the previous marker, so the cache does not grow per input key.
//! - Advisory only: a corrupt, undecodable or foreign payload is a miss. A
//!   stage body always writes its outputs write-if-changed through its own
//!   owner; this module never writes outputs and never decides correctness
//!   beyond the recorded key and output digests.
//! - The marker is local advisory state: an actor that rewrites both the
//!   recorded output rows and their digest can still claim a different output
//!   set. Callers record the full declared output list (Maintain's
//!   `Declared_Outputs` keeps missing outputs with an empty digest) so partial
//!   regeneration never becomes a hit.
//! - No timers, thresholds, process state or second cache: `Hosted::Cache`
//!   owns storage, locks and retention; `Hosted::Stage` owns telemetry;
//!   `Hosted::Digest` owns hashing.

/// Schema tag of one stage-cache marker.
pub const Schema:&str = "land.stage-cache/1";

/// One recorded stage output and its digest.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	/// Output location: a repository-relative or absolute path, or
	/// `Target/Knowledge.redb#<Section>` for derived rows.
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
		Root.join("Target").join("build-reactor").join("stage-cache"),
		crate::Cache::Policy::Struct::Persistent(),
	)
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

/// Probe the shared stage cache for `Identity`.
///
/// Returns `Probe::Hit` only when the full key identity matches, the decoded
/// marker repeats the identity fields, records a non-empty output list whose
/// `Output_Digest` equals `Digest_Outputs(&Outputs)`, and `Outputs_Current`
/// accepts every recorded output. Never writes and never panics.
pub fn Probe(
	Manager:&crate::Cache::Manager::Manager,

	Identity:&Identity,

	Outputs_Current:impl FnOnce(&[Output]) -> Output_State,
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

/// Record one successful stage run in the shared cache.
///
/// Returns whether the marker was written; a disabled cache, an invalid
/// identity, a mismatched marker, an empty output list, an inconsistent output
/// digest or a storage failure is `false` and never fails the stage.
pub fn Record(
	Manager:&crate::Cache::Manager::Manager,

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

	Manager.Write(&Key, Marker).is_ok()
}
