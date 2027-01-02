//! # Hosted::Derivation: the shared content-addressed derivation engine
//!
//! ## Contract
//!
//! - `Domain` is one typed compile-time derivation: `Fingerprint` describes
//!   every direct input (source/fact roots, AST/fact queries, resolved profile,
//!   features, build flags, overlays, invariants and predecessor keys),
//!   `Derive` computes a typed `Output` without writing, and `Artifacts`
//!   optionally projects that same typed result into write-if-changed files.
//! - `Machine::Derive::<D>(&input) -> Result<Outcome<D::Output>, Error>` is the
//!   one callable entry point. Callers receive the typed value, the final
//!   content-addressed `Key`, predecessor `Dependencies`, `Findings` and a
//!   `Certificate`; they never parse a generated projection.
//! - `BaseKey = SHA-256(length-prefixed(MachineVersion, D::ID, D::VERSION,
//!   D::Fingerprint(input)))`; `Key = SHA-256(BaseKey, sorted predecessor
//!   Domain/Key/Version rows)`. Nested `Context::Derive` calls record their
//!   predecessor key automatically; a stage that takes predecessor keys in its
//!   own input folds them into its fingerprint as well.
//! - `Machine` memoizes computed outputs in memory per domain type and key.
//!   `Machine::With_Store(Arc<dyn Store>)` adds an optional persistent cache
//!   when a domain implements `Encode`/`Decode`; `FileStore` stores one JSON
//!   record per key under a caller-owned cache root using atomic writes.
//!   Corrupt, stale or undecodable records are misses, never failures.
//! - `Machine::Emit::<D>(&input)` derives once and writes `D::Artifacts` only
//!   when bytes differ, through `Hosted::File::Writes::WriteAtomic`. A cache hit still
//!   emits (no-op when the files already match).
//! - `Machine::Check::<D>(&input)` derives once and compares `D::Artifacts`
//!   with the bytes on disk without writing; each returned `Emitted.Changed`
//!   marks an artifact that is missing or stale. The comparison and the
//!   declared-input/output/row/certificate drift findings live in `Drift`
//!   (`Hosted::Derivation::Drift`), the one freshness verifier shared by the
//!   machine, generators and gates.
//! - `Output_Identity` / `Digest_Output` / `Output_Identity_Row`: the
//!   verifiable identity of one typed derivation output for stage caching. A
//!   domain's optional `Output_Identity` bytes default to its `Encode` codec;
//!   `Digest_Output::<D>` is their SHA-256 and `Output_Identity_Row::<D>` is
//!   the virtual `derivation:<Domain>#Output` stage-cache output row. A
//!   zero-artifact stage records that row so its marker can only hit when the
//!   freshly derived value matches; `Verify_Stage_Outputs::<D>` checks
//!   plain-file rows on disk plus the identity row against the fresh output and
//!   only accepts the identity row while the domain declares no artifacts.
//! - `Context::Derive` is the only nested-derivation entry: it carries the
//!   ancestor key path for cycle detection. Domains MUST NOT call
//!   `Machine::Derive` directly from inside `Domain::Derive`.
//! - `Prelude::Prepare(Domain)` is an optional hook run before a domain's
//!   fingerprint is computed (including nested domains). It lets a caller check
//!   or auto-regenerate inputs/facts so the refreshed bytes enter the key; it
//!   is idempotent, may write only inputs, and never runs while the machine
//!   holds a lock.
//! - Thread-safe: the machine holds only short-lived mutex guards around memo,
//!   stats and store records and never holds a lock across domain compute, so
//!   reentrant nested derivations and concurrent callers cannot deadlock. Two
//!   concurrent first calls for the same key may compute once each and store
//!   the identical deterministic result; later calls hit memory.
//! - `Incremental` (opt-in, `LAND_DERIVER_CACHE=auto|verify`, default `off`)
//!   accelerates fingerprinting without changing keys: domains build an ordered
//!   `Incremental::Part` list and call `Incremental::Fingerprint_Of`, which
//!   reuses a previously computed base key when every file's metadata stamp
//!   (size, mtime, ctime/change time, file id, ...) is unchanged and otherwise
//!   builds the exact raw fingerprint bytes (parallel reads, deterministic
//!   order). `Fingerprint::Path` semantics are unchanged;
//!   the metadata stamp is `Hosted::Scan::Stamp` and the one
//!   metadata-validated SHA-256 file-digest engine is
//!   `Hosted::Scan::File::{Digest_With, Digest_For_Root}` (the
//!   `Incremental::File_Digest_IO` view stays for one phase), used by
//!   `Digest::File`, `Certificate::Fresh::Fn`, `FactSnapshot::Check` and
//!   `Provenance::Digest`. A cache hit returns a
//!   `Fingerprint` carrying the precomputed key; `Machine::Key_Of` returns it
//!   directly. See `Incremental` for the trust model, bounds and fallbacks.
//!
//! ## Limits
//!
//! - No panic on domain, input, cache or write failure: every refusal is an
//!   `Error` with the owning domain id; cache write failures are ignored
//!   because the cache is an optimization and the computed value is returned.
//! - Domain version constants are owned by each domain; bump `VERSION` when its
//!   semantics change, and `MachineVersion` when this key/record layout
//!   changes.
//! - The persistent cache is advisory: it has no eviction policy, no lock
//!   across processes and no automatic invalidation of old keys; callers own
//!   the cache directory and may `Clear` it.
//! - Compute/key/certificate and write-if-changed projection only. The artifact
//!   lifecycle, effect vocabulary and receipts stay with
//!   `Store::Build::Generation`; a generator computes through this machine and
//!   then records its lifecycle there. `FileStore` caches typed derivation
//!   results by base key; it is not the emitted-file cache of
//!   `Eliminate::Stage::Emit::Cache` and is never wired implicitly by a domain.

use std::{
	any::{Any, TypeId},
	fmt,
	path::{Path, PathBuf},
	sync::{Arc, Mutex, MutexGuard},
};

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};

pub mod Drift;

pub mod Incremental;

/// Engine version folded into every cache key and persistent record.
pub const MachineVersion: &str = "land-derivation/1";

fn Lock<T>(Value: &Mutex<T>) -> MutexGuard<'_, T> {
	Value.lock().unwrap_or_else(crate::Poison::Recover::Fn)
}

/// One content-addressed lowercase SHA-256 key.
#[derive(
	Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(transparent)]
pub struct Key(pub String);

impl Key {
	/// Length-prefixed SHA-256 of the ordered parts; unambiguous across
 	/// concatenation, through `Hosted::Digest::Key_Parts`.
	pub fn Of(Parts: &[&[u8]]) -> Self {
		Key(crate::Digest::Key_Parts::Fn(Parts))
	}

	/// The lowercase hex text.
	pub fn As_Str(&self) -> &str { &self.0 }

	/// Whether the text is one canonical 64-character lowercase hex digest.
	pub fn Is_Canonical(&self) -> bool {
		crate::Digest::Is_Canonical::Fn(&self.0)
	}
}

impl fmt::Display for Key {
	fn fmt(&self, Formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(&self.0)
	}
}

/// Error class of one failed derivation operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
	/// An input could not be read or fingerprinted.
	Input,
	/// The domain computation refused its input.
	Derive,
	/// A nested derivation would revisit an ancestor key.
	Cycle,
	/// A persistent cache operation failed.
	Cache,
	/// An artifact write failed.
	Emit,
}

/// One refused derivation operation, naming its owning domain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
	pub Domain: String,
	pub Kind: ErrorKind,
	pub Message: String,
}

impl Error {
	pub fn New(
		Domain: &str,
		Kind: ErrorKind,
		Message: impl Into<String>,
	) -> Self {
		Error { Domain: Domain.to_string(), Kind, Message: Message.into() }
	}

	/// A domain computation error (`ErrorKind::Derive`).
	pub fn Fn(Domain: &str, Message: impl Into<String>) -> Self {
		Self::New(Domain, ErrorKind::Derive, Message)
	}

	/// An input or fingerprint error (`ErrorKind::Input`).
	pub fn Input(Domain: &str, Message: impl Into<String>) -> Self {
		Self::New(Domain, ErrorKind::Input, Message)
	}
}

impl fmt::Display for Error {
	fn fmt(&self, Formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
		write!(Formatter, "{}: {}", self.Domain, self.Message)
	}
}

impl std::error::Error for Error {}

/// Canonical length-prefixed bytes describing a domain's direct inputs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fingerprint {
	Bytes: Vec<u8>,

	/// Base key already computed by `Incremental::Fingerprint_Of` for this
	/// exact fingerprint; `Machine::Key_Of` returns it without re-hashing.
	Precomputed: Option<Key>,
}

impl Fingerprint {
	pub fn New() -> Self { Self::default() }

	/// Append length-prefixed bytes.
	pub fn Bytes(&mut self, Bytes: &[u8]) -> &mut Self {
		self.Precomputed = None;
		self.Bytes.extend_from_slice(&(Bytes.len() as u64).to_le_bytes());
		self.Bytes.extend_from_slice(Bytes);
		self
	}

	/// Append a length-prefixed UTF-8 string.
	pub fn Text(&mut self, Text: &str) -> &mut Self {
		self.Bytes(Text.as_bytes())
	}

	/// Append a content-addressed key.
	pub fn Key(&mut self, Each: &Key) -> &mut Self { self.Text(Each.As_Str()) }

	/// Append one little-endian 64-bit integer.
	pub fn U64(&mut self, Value: u64) -> &mut Self {
		self.Bytes(&Value.to_le_bytes())
	}

	/// Append one `usize` as 64 bits.
	pub fn Usize(&mut self, Value: usize) -> &mut Self {
		self.U64(Value as u64)
	}

	/// Append one boolean.
	pub fn Bool(&mut self, Value: bool) -> &mut Self {
		self.U64(u64::from(Value))
	}

	/// Append one JSON value in compact deterministic encoding.
	pub fn JSON(&mut self, Value: &serde_json::Value) -> &mut Self {
		match serde_json::to_vec(Value) {
			Ok(Bytes) => {
				self.Bytes(&Bytes);
			},

			Err(_) => {
				self.Text("<unserialisable-json>");
			},
		}

		self
	}

	/// Append one serialisable value in compact deterministic encoding.
	pub fn Serialize<T: Serialize>(
		&mut self,
		Value: &T,
	) -> Result<&mut Self, Error> {
		let Bytes = serde_json::to_vec(Value)
			.map_err(|Why| Error::Input("Fingerprint", Why.to_string()))?;

		Ok(self.Bytes(&Bytes))
	}

	/// Append one file's raw bytes as a length-prefixed part; a missing or
	/// unreadable file is an `Input` error naming the path.
	///
	/// The bytes themselves enter the fingerprint, so any content change
	/// changes the key. Callers that want a fixed-size content address pass
	/// the file through `crate::Digest::Bytes::Fn` and `Key` instead.
	pub fn Path(&mut self, Path: &Path) -> Result<&mut Self, Error> {
		let Bytes = std::fs::read(Path).map_err(|Why| {
			Error::Input("Fingerprint", format!("{}: {Why}", Path.display()))
		})?;

		Ok(self.Bytes(&Bytes))
	}

	pub fn As_Bytes(&self) -> &[u8] { &self.Bytes }

	pub fn Is_Empty(&self) -> bool {
		self.Bytes.is_empty() && self.Precomputed.is_none()
	}

	/// The base key precomputed by `Incremental::Fingerprint_Of`, when this
	/// fingerprint was served from the incremental cache.
	pub fn Precomputed_Key(&self) -> Option<&Key> { self.Precomputed.as_ref() }
}

/// Severity of one derivation finding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Severity {
	Error,
	Warning,
	Note,
}

/// One diagnostic emitted by a domain or its nested derivation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
	pub Domain: String,
	pub Severity: Severity,
	pub Code: String,
	pub Message: String,
	pub Subject: Option<String>,
}

// Carrier subject Kind for one derivation finding row.
Carrier::Define_Container_Kind!(FindingKind, "Finding", Finding);
/// Canonical Container row carrying one derivation finding as its Body.
pub type FindingContainer = Carrier::Container<FindingKind>;
/// Canonical Item-role alias for one derivation finding Container row.
pub type FindingNotice = Carrier::Notice<FindingKind>;
impl Finding {
	/// Wraps this finding in one canonical Container row.
	pub fn Into_Container(
		&self,
		NoticeID: impl Into<String>,
	) -> FindingContainer {
		FindingContainer::From_Body(NoticeID.into(), self.clone())
	}
}

impl Finding {
	pub fn New(
		Domain: &str,
		Severity: Severity,
		Code: &str,
		Message: impl Into<String>,
		Subject: Option<&str>,
	) -> Self {
		Finding {
			Domain: Domain.to_string(),
			Severity,
			Code: Code.to_string(),
			Message: Message.into(),
			Subject: Subject.map(str::to_string),
		}
	}
}

/// One predecessor derivation folded into a caller's key.
#[derive(
	Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct Dependency {
	pub Domain: String,
	pub Version: String,
	pub Input: Key,
	pub Key: Key,
}

// Carrier subject Kind for one derivation dependency row.
Carrier::Define_Container_Kind!(
	DependencyKind,
	"DerivationDependency",
	Dependency
);
/// Canonical Container row carrying one derivation dependency row as its Body.
pub type DependencyContainer = Carrier::Container<DependencyKind>;
/// Canonical Item-role alias for one derivation dependency row Container row.
pub type DependencyNotice = Carrier::Notice<DependencyKind>;
impl Dependency {
	/// Wraps one derivation dependency row in one canonical Container row.
	pub fn Into_Container(
		&self,
		NoticeID: impl Into<String>,
	) -> DependencyContainer {
		DependencyContainer::From_Body(NoticeID.into(), self.clone())
	}
}

/// Deterministic provenance of one derivation result.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Certificate {
	#[serde(default)]
	pub Schema: String,
	pub Machine: String,
	pub Domain: String,
	#[serde(default)]
	pub Generator: String,
	pub Version: String,
	/// Base key: machine version, domain id/version and direct input
	/// fingerprint.
	pub Input: Key,
	/// Final key: base key folded with sorted predecessor dependencies.
	pub Key: Key,
	pub Dependencies: Vec<Dependency>,
	#[serde(default)]
	pub Stages: Vec<crate::Certificate::Stage>,
	#[serde(default)]
	pub Inputs: Vec<crate::Certificate::DigestRow>,
	#[serde(default)]
	pub Outputs: Vec<crate::Certificate::DigestRow>,
	pub Findings: Vec<Finding>,
	#[serde(default)]
	pub Invariants: Vec<crate::Certificate::Invariant>,
	#[serde(default)]
	pub Regen: String,
	#[serde(default)]
	pub Policy: String,
	#[serde(default)]
	pub Metadata: BBTreeMap<String, serde_json::Value>,
}

// Carrier subject Kind for one derivation certificate row.
Carrier::Define_Container_Kind!(CertificateKind, "Certificate", Certificate);
/// Canonical Container row carrying one derivation certificate as its Body.
pub type CertificateContainer = Carrier::Container<CertificateKind>;
/// Canonical Item-role alias for one derivation certificate Container row.
pub type CertificateNotice = Carrier::Notice<CertificateKind>;
impl Certificate {
	/// Wraps this derivation certificate in one canonical Container row.
	pub fn Into_Container(
		&self,
		NoticeID: impl Into<String>,
	) -> CertificateContainer {
		CertificateContainer::From_Body(NoticeID.into(), self.clone())
	}
}

/// One text artifact projected from a typed output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Artifact {
	pub Path: PathBuf,
	pub Text: String,
}

// Carrier subject Kind for one derivation text artifact row.
Carrier::Define_Container_Kind!(ArtifactKind, "DerivationArtifact", Artifact);
/// Canonical Container row carrying one derivation text artifact row as its
/// Body.
pub type ArtifactContainer = Carrier::Container<ArtifactKind>;
/// Canonical Item-role alias for one derivation text artifact row Container
/// row.
pub type ArtifactNotice = Carrier::Notice<ArtifactKind>;
impl Artifact {
	/// Wraps one derivation text artifact row in one canonical Container row.
	pub fn Into_Container(
		&self,
		NoticeID: impl Into<String>,
	) -> ArtifactContainer {
		ArtifactContainer::From_Body(NoticeID.into(), self.clone())
	}
}

impl Artifact {
	pub fn New(Path: impl Into<PathBuf>, Text: impl Into<String>) -> Self {
		Artifact { Path: Path.into(), Text: Text.into() }
	}
}

/// Where a returned value came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cache {
	Computed,
	Memory,
	Persistent,
}

/// Machine counters since construction (or last reset).
#[derive(
	Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
pub struct Stats {
	pub Computed: u64,
	pub MemoryHits: u64,
	pub PersistentHits: u64,
	pub Emitted: u64,
	pub Changed: u64,
}

/// The typed result of one derivation.
#[derive(Clone, Debug)]
pub struct Outcome<T> {
	pub Value: T,
	/// Final key including predecessor dependencies.
	pub Key: Key,
	/// Base key of the direct input fingerprint.
	pub Input: Key,
	pub Cache: Cache,
	pub Dependencies: Vec<Dependency>,
	pub Findings: Vec<Finding>,
	pub Certificate: Certificate,
}

/// One emitted artifact and whether its bytes changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Emitted {
	pub Path: PathBuf,
	pub Changed: bool,
}

// Carrier subject Kind for one derivation emitted artifact row.
Carrier::Define_Container_Kind!(EmittedKind, "DerivationEmitted", Emitted);
/// Canonical Container row carrying one derivation emitted artifact row as its
/// Body.
pub type EmittedContainer = Carrier::Container<EmittedKind>;
/// Canonical Item-role alias for one derivation emitted artifact row Container
/// row.
pub type EmittedNotice = Carrier::Notice<EmittedKind>;
impl Emitted {
	/// Wraps one derivation emitted artifact row in one canonical Container
	/// row.
	pub fn Into_Container(
		&self,
		NoticeID: impl Into<String>,
	) -> EmittedContainer {
		EmittedContainer::From_Body(NoticeID.into(), self.clone())
	}
}

/// The typed result plus write-if-changed emission report.
#[derive(Clone, Debug)]
pub struct Emission<T> {
	pub Value: T,
	pub Key: Key,
	pub Cache: Cache,
	pub Emitted: Vec<Emitted>,
	pub Findings: Vec<Finding>,
	pub Certificate: Certificate,
}

/// One typed compile-time derivation domain.
pub trait Domain: Send + Sync + 'static {
	type Input;
	type Output: Clone + Send + Sync + 'static;

	/// Stable domain id (e.g. `Maintain.FactKeys`).
	const ID: &'static str;

	/// Semantic version of the derivation; bump when output can change.
	const VERSION: &'static str;

	/// Canonical fingerprint of every direct input and any predecessor keys
	/// carried in the input.
	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error>;

	/// Pure computation: read inputs and return the typed result; no writes.
	fn Derive(
		Input: &Self::Input,
		Context: &Context<'_>,
	) -> Result<Self::Output, Error>;

	/// Optional domain provenance projection: fill `Stages`, `Inputs`,
	/// `Outputs`, `Invariants`, `Regen`, `Policy`, `Metadata`, `Generator` or
	/// other certificate fields from the typed input/output before the
	/// certificate is memoized and persisted. Default is a no-op.
	fn Provenance(
		_Input: &Self::Input,
		_Output: &Self::Output,
		_Certificate: &mut Certificate,
	) {
	}

	/// Optional persistent-cache encoding; pair with `Decode`.
	fn Encode(_Output: &Self::Output) -> Option<Vec<u8>> { None }

	/// Optional persistent-cache decoding; `None` is a cache miss.
	fn Decode(_Bytes: &[u8]) -> Option<Self::Output> { None }

	/// Optional verifiable output identity bytes of one typed derivation
	/// output: a deterministic encoding owned by the domain. `Digest_Output`
	/// hashes these bytes so a zero-artifact stage cache can record and verify
	/// the derived value itself; the default reuses the persistent-cache
	/// `Encode` codec. `None` means the domain exposes no verifiable output
	/// identity and its zero-artifact stage stays uncached.
	fn Output_Identity(Output: &Self::Output) -> Option<Vec<u8>> {
		Self::Encode(Output)
	}

	/// Optional write-if-changed artifacts projected from the typed output.
	fn Artifacts(
		_Input: &Self::Input,
		_Output: &Self::Output,
	) -> Vec<Artifact> {
		Vec::new()
	}
}

/// SHA-256 content address of one derived typed output through the domain's
/// `Output_Identity` bytes; `None` when the domain exposes no verifiable
/// output identity.
pub fn Digest_Output<D: Domain>(Output: &D::Output) -> Option<String> {
	D::Output_Identity(Output).map(|Bytes| crate::Digest::Bytes::Fn(&Bytes))
}

/// Canonical stage-cache output row location of a zero-artifact derivation's
/// verified output digest: `derivation:<Domain>#Output`.
pub fn Output_Identity_At(Domain: &str) -> String {
	format!("derivation:{Domain}#Output")
}

/// The domain id named by one stage-cache output identity row, if any.
pub fn Output_Identity_Domain(At: &str) -> Option<&str> {
	At.strip_prefix("derivation:")?.strip_suffix("#Output")
}

/// The stage-cache output row recording the verified digest of one
/// zero-artifact derivation output; `None` when the domain exposes no
/// verifiable output identity. The row's `derivation:<Domain>#Output`
/// selector is virtual: `Hosted::Stage::Cache` never object-stores or restores
/// it, and a fresh worktree re-derives and re-verifies it locally.
pub fn Output_Identity_Row<D: Domain>(
	Output: &D::Output,
) -> Option<crate::Stage::Cache::Output> {
	Digest_Output::<D>(Output).map(|Digest| {
		crate::Stage::Cache::Output { At: Output_Identity_At(D::ID), Digest }
	})
}

/// Whether the recorded stage-cache outputs of one derivation are current.
///
/// Plain-file rows are verified on disk through
/// `Hosted::Stage::Cache::Files_Current_At`. A derivation output identity row
/// (`derivation:<Domain>#Output`) is verified against the freshly derived
/// `Digest_Output::<D>` and only hits while `D::Artifacts` is empty: an
/// identity-only marker can never hide a newly declared artifact, and a
/// foreign or unverifiable identity row never hits. Identity rows stay
/// local-verified: they are never object-stored or restored from the shared
/// cache.
pub fn Verify_Stage_Outputs<D: Domain>(
	Root: &std::path::Path,

	Input: &D::Input,

	Output: &D::Output,

	Outputs: &[crate::Stage::Cache::Output],
) -> crate::Stage::Cache::Output_State {
	if Outputs.is_empty() {
		return crate::Stage::Cache::Output_State::Missing;
	}

	let Identity = Digest_Output::<D>(Output);

	let Has_Identity =
		Outputs.iter().any(|Each| Output_Identity_Domain(&Each.At).is_some());

	if Has_Identity && !D::Artifacts(Input, Output).is_empty() {
		return crate::Stage::Cache::Output_State::Changed;
	}

	let mut State = crate::Stage::Cache::Output_State::Current;

	let mut Files: Vec<crate::Stage::Cache::Output> = Vec::new();

	for Each in Outputs {
		match Output_Identity_Domain(&Each.At) {
			Some(Domain) => {
				if Domain != D::ID {
					return crate::Stage::Cache::Output_State::Changed;
				}

				match &Identity {
					Some(Digest) if *Digest == Each.Digest => {},

					Some(_) => {
						State = crate::Stage::Cache::Output_State::Changed;
					},

					None => {
						return crate::Stage::Cache::Output_State::Missing;
					},
				}
			},

			None => Files.push(Each.clone()),
		}
	}

	if !Files.is_empty() {
		match crate::Stage::Cache::Files_Current_At(Root, &Files) {
			crate::Stage::Cache::Output_State::Current => {},

			Other => return Other,
		}
	}

	State
}

/// Raw persistent-cache storage for one record per domain and base key.
pub trait Store: Send + Sync + 'static {
	fn Get(&self, Domain: &str, Input: &Key)
	-> Result<Option<Vec<u8>>, String>;

	fn Put(
		&self,
		Domain: &str,
		Input: &Key,
		Bytes: &[u8],
	) -> Result<(), String>;

	fn Remove(&self, Domain: &str, Input: &Key) -> Result<(), String>;

	fn Clear(&self) -> Result<(), String>;
}

/// Filesystem store rooted at one caller-owned cache directory.
#[derive(Clone, Debug)]
pub struct FileStore {
	Root: PathBuf,
}

impl FileStore {
	pub fn New(Root: impl Into<PathBuf>) -> Self {
		FileStore { Root: Root.into() }
	}

	pub fn Root(&self) -> &Path { &self.Root }

	fn Safe_Domain(Domain: &str) -> String {
		let Cleaned: String = Domain
			.chars()
			.map(|Character| {
				if Character.is_ascii_alphanumeric()
					|| Character == '-'
					|| Character == '_'
					|| Character == '.'
				{
					Character
				} else {
					'_'
				}
			})
			.collect();

		let Trimmed = Cleaned.trim_matches('.').to_string();

		match Trimmed.is_empty() {
			true => "_".to_string(),

			false => Trimmed,
		}
	}

	fn Path_Of(&self, Domain: &str, Input: &Key) -> Result<PathBuf, String> {
		if !Input.Is_Canonical() {
			return Err(format!(
				"derivation cache key is not canonical: {}",
				Input.As_Str()
			));
		}

		Ok(self
			.Root
			.join(Self::Safe_Domain(Domain))
			.join(format!("{}.json", Input.As_Str())))
	}
}

impl Store for FileStore {
	fn Get(
		&self,
		Domain: &str,
		Input: &Key,
	) -> Result<Option<Vec<u8>>, String> {
		let Path = self.Path_Of(Domain, Input)?;

		match std::fs::read(&Path) {
			Ok(Bytes) => Ok(Some(Bytes)),

			Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => Ok(None),

			Err(Why) => Err(format!("{}: {Why}", Path.display())),
		}
	}

	fn Put(
		&self,
		Domain: &str,
		Input: &Key,
		Bytes: &[u8],
	) -> Result<(), String> {
		let Path = self.Path_Of(Domain, Input)?;

		let Text = std::str::from_utf8(Bytes).map_err(|Why| {
			format!("derivation cache record is not UTF-8: {Why}")
		})?;

		crate::File::Writes::WriteAtomic::Fn(&Path, Text)
	}

	fn Remove(&self, Domain: &str, Input: &Key) -> Result<(), String> {
		let Path = self.Path_Of(Domain, Input)?;

		match std::fs::remove_file(&Path) {
			Ok(()) => Ok(()),

			Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => Ok(()),

			Err(Why) => Err(format!("{}: {Why}", Path.display())),
		}
	}

	fn Clear(&self) -> Result<(), String> {
		match std::fs::remove_dir_all(&self.Root) {
			Ok(()) => Ok(()),

			Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => Ok(()),

			Err(Why) => Err(format!("{}: {Why}", self.Root.display())),
		}
	}
}

struct MemoEntry<Output> {
	Value: Output,
	Certificate: Certificate,
}

#[derive(Serialize, Deserialize)]
struct Record {
	#[serde(flatten)]
	Certificate: Certificate,
	Output: String,
}

/// Optional hook run before a domain's fingerprint is computed.
///
/// A prelude checks or regenerates inputs (for example Rest facts) so the
/// refreshed bytes enter the content-addressed key. It must be idempotent,
/// thread-safe and must not write derivation outputs; an error aborts the
/// derivation.
pub trait Prelude: Send + Sync + 'static {
	fn Prepare(&self, Domain: &str) -> Result<(), Error>;
}

/// The shared in-process derivation machine.
pub struct Machine {
	Version: String,
	Memo: Mutex<BBTreeMap<TypeId, BBTreeMap<Key, Arc<dyn Any + Send + Sync>>>>,
	Store: Option<Arc<dyn Store>>,
	Prelude: Option<Arc<dyn Prelude>>,
	Stats: Mutex<Stats>,
}

impl Machine {
	pub fn New() -> Self { Self::With_Version(MachineVersion) }

	pub fn With_Version(Version: &str) -> Self {
		Machine {
			Version: Version.to_string(),
			Memo: Mutex::new(BBTreeMap::new()),
			Store: None,
			Prelude: None,
			Stats: Mutex::new(Stats::default()),
		}
	}

	pub fn With_Store(Store: Arc<dyn Store>) -> Self {
		Self::With_Version_And_Store(MachineVersion, Store)
	}

	pub fn With_Version_And_Store(
		Version: &str,
		Store: Arc<dyn Store>,
	) -> Self {
		let mut Machine = Self::With_Version(Version);
		Machine.Store = Some(Store);
		Machine
	}

	/// A machine that runs `Prelude::Prepare` before every derivation key.
	pub fn With_Prelude(Prelude: Arc<dyn Prelude>) -> Self {
		let mut Machine = Self::New();
		Machine.Prelude = Some(Prelude);
		Machine
	}

	/// A machine with both a prelude hook and a persistent store.
	pub fn With_Prelude_And_Store(
		Prelude: Arc<dyn Prelude>,
		Store: Arc<dyn Store>,
	) -> Self {
		let mut Machine = Self::With_Store(Store);
		Machine.Prelude = Some(Prelude);
		Machine
	}

	pub fn Version(&self) -> &str { &self.Version }

	pub fn Stats(&self) -> Stats { *Lock(&self.Stats) }

	/// Base key of a domain input without computing the domain.
	pub fn Key_Of<D: Domain>(&self, Input: &D::Input) -> Result<Key, Error> {
		let Base_Key = self.Key_Of_Unflushed::<D>(Input)?;

		Incremental::Flush();

		Ok(Base_Key)
	}

	fn Key_Of_Unflushed<D: Domain>(
		&self,
		Input: &D::Input,
	) -> Result<Key, Error> {
		// The incremental base-key cache is only consulted inside this
		// fingerprint scope; direct helper calls always return raw bytes.
		let _Scope = Incremental::Enter_Machine(&self.Version);

		let Fingerprint = D::Fingerprint(Input)?;

		if let Some(Precomputed) = Fingerprint.Precomputed_Key() {
			return Ok(Precomputed.clone());
		}

		Ok(Key::Of(&[
			self.Version.as_bytes(),
			D::ID.as_bytes(),
			D::VERSION.as_bytes(),
			Fingerprint.As_Bytes(),
		]))
	}

	/// Fold sorted predecessor dependencies into a base key. Exposed so
	/// certificate verifiers and stage composers can recompute the final key.
	pub fn Fold_Key(Base: &Key, Dependencies: &[Dependency]) -> Key {
		if Dependencies.is_empty() {
			return Base.clone();
		}

		let mut Parts: Vec<&[u8]> =
			Vec::with_capacity(1 + Dependencies.len() * 3);

		Parts.push(Base.As_Str().as_bytes());

		for Each in Dependencies {
			Parts.push(Each.Domain.as_bytes());

			Parts.push(Each.Key.As_Str().as_bytes());

			Parts.push(Each.Version.as_bytes());
		}

		Key::Of(&Parts)
	}

	fn Memo_Get<D: Domain>(
		&self,

		Input: &Key,
	) -> Option<Arc<MemoEntry<D::Output>>> {
		let Memo = Lock(&self.Memo);

		let Entries = Memo.get(&TypeId::of::<D>())?;

		let Entry = Entries.get(Input)?.clone();

		Entry.downcast::<MemoEntry<D::Output>>().ok()
	}

	fn Memo_Put<D: Domain>(
		&self,

		Input: Key,

		Entry: Arc<MemoEntry<D::Output>>,
	) {
		let mut Memo = Lock(&self.Memo);

		let Any: Arc<dyn Any + Send + Sync> = Entry;

		Memo.entry(TypeId::of::<D>()).or_default().insert(Input, Any);
	}

	fn Store_Get<D: Domain>(
		&self,

		Base: &Key,
	) -> Option<Arc<MemoEntry<D::Output>>> {
		let Store = self.Store.as_ref()?;

		let Bytes = Store.Get(D::ID, Base).ok().flatten()?;

		let Text = std::str::from_utf8(&Bytes).ok()?;

		let Record: Record = serde_json::from_str(Text).ok()?;

		let Record { mut Certificate, Output } = Record;

		if Certificate.Schema != crate::Certificate::Schema {
			return None;
		}

		Certificate.Dependencies.sort();

		Certificate.Dependencies.dedup();

		if Certificate.Machine != self.Version
			|| Certificate.Domain != D::ID
			|| Certificate.Version != D::VERSION
			|| Certificate.Input != *Base
		{
			return None;
		}

		if Self::Fold_Key(&Certificate.Input, &Certificate.Dependencies)
			!= Certificate.Key
		{
			return None;
		}

		let Output_Bytes = crate::Hex::Decode::Fn(&Output).ok()?;

		let Value = D::Decode(&Output_Bytes)?;

		Some(Arc::new(MemoEntry { Value, Certificate }))
	}

	fn Store_Put<D: Domain>(
		&self,

		Base: &Key,

		Entry: &MemoEntry<D::Output>,
	) -> Result<(), Error> {
		let Store = match &self.Store {
			Some(Store) => Store,

			None => return Ok(()),
		};

		let Bytes = match D::Encode(&Entry.Value) {
			Some(Bytes) => Bytes,

			None => return Ok(()),
		};

		let Record = Record {
			Certificate: Entry.Certificate.clone(),

			Output: crate::Hex::Fn(&Bytes),
		};

		let Text = serde_json::to_string(&Record).map_err(|Why| {
			Error::New(D::ID, ErrorKind::Cache, Why.to_string())
		})?;

		Store
			.Put(D::ID, Base, Text.as_bytes())
			.map_err(|Why| Error::New(D::ID, ErrorKind::Cache, Why))
	}

	fn Outcome<D: Domain>(
		Entry: Arc<MemoEntry<D::Output>>,

		Base: Key,

		Cache: Cache,
	) -> Outcome<D::Output> {
		Outcome {
			Value: Entry.Value.clone(),

			Key: Entry.Certificate.Key.clone(),

			Input: Base,

			Cache,

			Dependencies: Entry.Certificate.Dependencies.clone(),

			Findings: Entry.Certificate.Findings.clone(),

			Certificate: Entry.Certificate.clone(),
		}
	}

	/// Derive one typed domain, reusing an in-memory or persistent result when
	/// the content-addressed key matches.
	///
	/// # Errors
	///
	/// Returns an `Error` when the input fingerprint or domain computation
	/// refuses, or when a nested derivation would form a cycle.
	pub fn Derive<D: Domain>(
		&self,

		Input: &D::Input,
	) -> Result<Outcome<D::Output>, Error> {
		let Outcome = self.Derive_At::<D>(Input, &[]);

		Incremental::Flush();

		Outcome
	}

	fn Derive_At<D: Domain>(
		&self,

		Input: &D::Input,

		Path: &[Key],
	) -> Result<Outcome<D::Output>, Error> {
		if let Some(Prelude) = &self.Prelude {
			Prelude.Prepare(D::ID)?;
		}

		let Base = self.Key_Of_Unflushed::<D>(Input)?;

		if Path.iter().any(|Each| Each == &Base) {
			return Err(Error::New(
				D::ID,
				ErrorKind::Cycle,
				format!("derivation cycle at {}", Base.As_Str()),
			));
		}

		if let Some(Entry) = self.Memo_Get::<D>(&Base) {
			{
				let mut Stats = Lock(&self.Stats);

				Stats.MemoryHits += 1;
			}

			return Ok(Self::Outcome::<D>(Entry, Base, Cache::Memory));
		}

		if let Some(Entry) = self.Store_Get::<D>(&Base) {
			self.Memo_Put::<D>(Base.clone(), Entry.clone());

			{
				let mut Stats = Lock(&self.Stats);

				Stats.PersistentHits += 1;
			}

			return Ok(Self::Outcome::<D>(Entry, Base, Cache::Persistent));
		}

		let mut Next = Path.to_vec();

		Next.push(Base.clone());

		let Context = Context::New(self, Next, D::ID);

		let Value = D::Derive(Input, &Context)?;

		let Dependencies = Context.Dependencies();

		let Findings = Context.Findings();

		let Final = Self::Fold_Key(&Base, &Dependencies);

		let mut Certificate = Certificate {
			Schema: crate::Certificate::Schema.to_string(),

			Machine: self.Version.clone(),

			Domain: D::ID.to_string(),

			Generator: String::new(),

			Version: D::VERSION.to_string(),

			Input: Base.clone(),

			Key: Final.clone(),

			Dependencies: Dependencies.clone(),

			Stages: Vec::new(),

			Inputs: Vec::new(),

			Outputs: Vec::new(),

			Findings: Findings.clone(),

			Invariants: Vec::new(),

			Regen: String::new(),

			Policy: String::new(),

			Metadata: BBTreeMap::new(),
		};

		D::Provenance(Input, &Value, &mut Certificate);

		let Entry = Arc::new(MemoEntry {
			Value: Value.clone(),
			Certificate: Certificate.clone(),
		});

		self.Memo_Put::<D>(Base.clone(), Entry.clone());

		{
			let mut Stats = Lock(&self.Stats);

			Stats.Computed += 1;
		}

		// The persistent cache is an optimization: a failed or unwritable
		// record never fails the derivation that already produced its value.
		let _ = self.Store_Put::<D>(&Base, &Entry);

		Ok(Outcome {
			Value,
			Key: Final,
			Input: Base,
			Cache: Cache::Computed,
			Dependencies,
			Findings,
			Certificate,
		})
	}

	/// Derive and write the domain's artifacts when their bytes differ.
	///
	/// # Errors
	///
	/// Returns the derivation error, or an `Emit` error naming the path that
	/// could not be written.
	pub fn Emit<D: Domain>(
		&self,

		Input: &D::Input,
	) -> Result<Emission<D::Output>, Error> {
		let Outcome = self.Derive::<D>(Input)?;

		let Artifacts = D::Artifacts(Input, &Outcome.Value);

		// One all-or-nothing batch: unchanged artifacts are skipped, changed
		// artifacts are staged to sibling temporaries and committed together;
		// a failure rolls every destination back to its previous bytes.
		let mut Transaction = crate::File::Writes::Transaction::Transaction::New();

		for Each in &Artifacts {
			Transaction
				.Stage_Text(Each.Path.clone(), &Each.Text)
				.map_err(|Why| Error::New(D::ID, ErrorKind::Emit, Why))?;
		}

		let Report = Transaction.Commit().map_err(|Failure| {
			Error::New(D::ID, ErrorKind::Emit, Failure.Message)
		})?;

		let Emitted: Vec<Emitted> = Artifacts
			.into_iter()
			.zip(Report.Entries)
			.map(|(Each, Entry)| {
				Emitted {
					Path: Each.Path,
					Changed: crate::File::Writes::Transaction::Entry_State::Committed
						== Entry.State,
				}
			})
			.collect();

		let Count = Emitted.len() as u64;

		let Changed = Emitted.iter().filter(|Each| Each.Changed).count() as u64;

		{
			let mut Stats = Lock(&self.Stats);

			Stats.Emitted += Count;

			Stats.Changed += Changed;
		}

		Ok(Emission {
			Value: Outcome.Value,
			Key: Outcome.Key,
			Cache: Outcome.Cache,
			Emitted,
			Findings: Outcome.Findings,
			Certificate: Outcome.Certificate,
		})
	}

	/// Derive one domain and compare its artifacts with the bytes on disk
	/// without writing anything.
	///
	/// Returns one `Emitted` row per artifact; `Changed` is true when the file
	/// is missing or its bytes differ from the fresh derivation. The machine's
	/// emitted/changed counters are not modified by a check.
	///
	/// # Errors
	///
	/// Returns the derivation error when the input fingerprint or domain
	/// computation refuses.
	pub fn Check<D: Domain>(
		&self,

		Input: &D::Input,
	) -> Result<Vec<Emitted>, Error> {
		let Outcome = self.Derive::<D>(Input)?;

		let Artifacts = D::Artifacts(Input, &Outcome.Value);

		Ok(Drift::Artifact::Check_Artifacts::Fn(&Artifacts))
	}

	/// Drop every in-memory memo entry; persistent records are kept.
	pub fn Invalidate(&self) { Lock(&self.Memo).clear(); }

	/// Drop in-memory entries and clear the persistent store, if any.
	///
	/// # Errors
	///
	/// Returns a `Cache` error when the store refuses to clear.
	pub fn Clear(&self) -> Result<(), Error> {
		Lock(&self.Memo).clear();

		match &self.Store {
			Some(Store) => {
				Store
					.Clear()
					.map_err(|Why| Error::New("Machine", ErrorKind::Cache, Why))
			},

			None => Ok(()),
		}
	}
}

impl Default for Machine {
	fn default() -> Self { Self::New() }
}

/// Fold sorted predecessor dependencies into a base key.
///
/// Free-function form for certificate verifiers and stage composers; equivalent
/// to `Machine::Fold_Key`.
pub fn Fold_Key(Base: &Key, Dependencies: &[Dependency]) -> Key {
	Machine::Fold_Key(Base, Dependencies)
}

/// Per-derivation context: nested typed derivations, findings and dependencies.
pub struct Context<'a> {
	Machine: &'a Machine,

	Path: Vec<Key>,

	Domain: &'static str,

	Dependencies: Mutex<Vec<Dependency>>,

	Findings: Mutex<Vec<Finding>>,
}

impl<'a> Context<'a> {
	fn New(Machine: &'a Machine, Path: Vec<Key>, Domain: &'static str) -> Self {
		Context {
			Machine,

			Path,

			Domain,

			Dependencies: Mutex::new(Vec::new()),

			Findings: Mutex::new(Vec::new()),
		}
	}

	/// Derive an upstream domain through the same machine, recording its key
	/// as a predecessor of the caller and folding it into the caller's key.
	///
	/// # Errors
	///
	/// Returns the upstream error, or a cycle error when the upstream key is
	/// already an ancestor of this derivation.
	pub fn Derive<D: Domain>(
		&self,

		Input: &D::Input,
	) -> Result<Outcome<D::Output>, Error> {
		let Outcome = self.Machine.Derive_At::<D>(Input, &self.Path)?;

		{
			let mut Dependencies = Lock(&self.Dependencies);

			Dependencies.push(Dependency {
				Domain: D::ID.to_string(),
				Version: D::VERSION.to_string(),
				Input: Outcome.Input.clone(),
				Key: Outcome.Key.clone(),
			});

			Dependencies.sort();

			Dependencies.dedup();
		}

		{
			let mut Findings = Lock(&self.Findings);

			for Each in &Outcome.Findings {
				if !Findings.contains(Each) {
					Findings.push(Each.clone());
				}
			}
		}

		Ok(Outcome)
	}

	/// Record an explicit predecessor or external content key.
	pub fn Depend(&self, Dependency: Dependency) {
		let mut Dependencies = Lock(&self.Dependencies);

		if !Dependencies.contains(&Dependency) {
			Dependencies.push(Dependency);
		}
	}

	/// Record an explicit predecessor by its parts.
	pub fn Depend_On(
		&self,

		Domain: &str,

		Version: &str,

		Input: &Key,

		Output: &Key,
	) {
		self.Depend(Dependency {
			Domain: Domain.to_string(),
			Version: Version.to_string(),
			Input: Input.clone(),
			Key: Output.clone(),
		});
	}

	/// Record one diagnostic owned by the current domain.
	pub fn Finding(
		&self,

		Severity: Severity,

		Code: &str,

		Message: impl Into<String>,

		Subject: Option<&str>,
	) {
		let Finding =
			Finding::New(self.Domain, Severity, Code, Message, Subject);

		let mut Findings = Lock(&self.Findings);

		if !Findings.contains(&Finding) {
			Findings.push(Finding);
		}
	}

	fn Dependencies(&self) -> Vec<Dependency> {
		let mut Dependencies = Lock(&self.Dependencies).clone();

		Dependencies.sort();

		Dependencies.dedup();

		Dependencies
	}

	fn Findings(&self) -> Vec<Finding> { Lock(&self.Findings).clone() }
}
