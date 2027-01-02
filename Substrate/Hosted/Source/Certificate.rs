//! # Hosted::Certificate: the one canonical certificate/provenance schema
//!
//! ## Contract
//!
//! - `Schema`: the canonical certificate schema tag `Land.Certificate/1`. Every
//!   generated-artifact certificate (`Keys.certificate.json`, KnowledgeDCE
//!   `Certificate.json`, Tauri `Certificate.json`, ...) is a projection of one
//!   `Hosted::Derivation::Certificate` serialized with this tag; the Deriver
//!   owns the content-addressed `Input`/`Key` model.
//! - `DigestRow`: one content-addressed input or output row (`Path`, `Kind`,
//!   `SHA256`, `Bytes`, `Policy`); the same shape is used by the provenance
//!   manifest entries. `SHA256` is the canonical field spelling; `Parse` also
//!   accepts the legacy `Sha256` alias and `JSON` always emits `SHA256`.
//! - `Stage`: one keyed internal derivation stage (`Name`, `Key`, `Digest`).
//! - `Invariant`: one recorded domain invariant (`ID`, `Ok`, `Detail`).
//! - `Problem`: one deterministic verification finding (`Code`, `Path`,
//!   `Detail`, `Regen`).
//! - `JSON(&Certificate)`: deterministic pretty JSON with a trailing newline;
//!   no timestamps, field order owned by the `Certificate` struct.
//! - `Canonicalize(&mut Certificate)` / `Canonical_JSON(&Certificate)`: sort
//!   dependencies, digest rows, stages, invariants and findings into their
//!   canonical order before rendering, so two certificates with the same rows
//!   in different producer order render identical bytes.
//! - `Parse`/`Read`: decode a canonical certificate document.
//! - `Verify(&Certificate)`: structural checks (schema tag, machine version,
//!   domain/generator/version, canonical keys, folded final key, sorted
//!   dependencies, policy vocabulary, closed row-kind vocabulary, digest-row
//!   shapes).
//! - `Fresh(&Certificate, Root)` / `Fresh_With(Certificate, Root, Resolve)` /
//!   `Fresh_With_Session(Certificate, Root, Session)` / `Fresh_Batch` /
//!   `Verify_Artifact` / `Verify_Artifact_Batch`: the `Certificate::Fresh` owner
//!   recomputes every recorded `File`, `Section`, `Directory` and `Glob`
//!   input/output digest through `Certificate::Row_State` and reports stale,
//!   drifted, missing, unreadable and glob-empty rows. Rows are verified in
//!   parallel with a bounded worker pool; results are sorted and deduplicated
//!   deterministically. Closure-taking signatures remain views over
//!   `Certificate::Resolver` (`Fn_Resolver`); `Fresh_With_Session` routes rows
//!   through one memoized `Certificate::Session`.
//! - `Resolver`: the one certificate row-digest resolver contract (`Resolve`,
//!   certificate-context `Resolve_Row`, composite-glob `Owns_Globs`), with the
//!   `Fn_Resolver` closure adapter and the `Current_Only` no-custom-row
//!   resolver. Domain adapters (for example the Maintain Store::Derived
//!   resolver) implement `Resolver` instead of passing ad-hoc closures.
//! - `Row_State`: the one row classification and state engine (`Same_Row` with
//!   zero-byte glob compatibility, `Current_Row`, `Resolve_Current`,
//!   `Resolve_Current_Row`, `State_Tuple`/`State_Row`) preserving both
//!   unreadable-digest conventions (`Error_Digest::Bytes` and
//!   `Error_Digest::Certificate_Error`), the state strings and the
//!   `Missing`/`BuildOnly`/`Symbolic` rules.
//! - `Current_Section_Root(Root, Rows, Resolve)`: `Certificate::Current_Section_Root`
//!   Merkle section identity over the current state of one input/output row
//!   section through `Row_State` (`Error_Digest::Bytes`), folded through
//!   `Hosted::Digest::Certificate_Rows` (the `Hosted::Digest::Certificate_Rows`
//!   view). The identity is additional verification state and is never written
//!   into a certificate.
//! - `Session`: the one memoized `Root` + `Resolver` session owner
//!   (`Session::Struct`): binds the shared `Hosted::Scan` cache, binds the
//!   opt-in persistent file-digest policy to the shared Scan family directory,
//!   memoizes file/directory/glob/section/certificate rows and declared
//!   input/output rows, and exposes `Fresh_With_Session`.
//! - `Declared`: generic declared input/output row classification and
//!   construction over a caller `Vocabulary` (cleaning, pathish and build-only
//!   policy) and `Source` (file/directory/glob/section digests), with
//!   `Resolver_Source` wrapping one `Resolver`; `Output_State::Check` is the
//!   shared declared-output state check.
//! - `Certificate` keeps the schema, digest-row/stage/invariant/problem
//!   vocabulary, canonical JSON, parse/read reuse, structural `Verify`, authority
//!   checks and `Attach`.
//! - `Check_Generator` / `Verify_Authority`: compare a certificate's
//!   `Generator` (and optionally `Domain`) with the authoritative producer
//!   supplied by the caller's ledger or registry.
//! - `Attach(&mut Certificate, &Certificate)`: copy the provenance fields
//!   (`Generator`, `Stages`, `Inputs`, `Outputs`, `Invariants`, `Regen`,
//!   `Policy`, `Metadata`) from a parsed domain certificate onto the engine's
//!   certificate for the same derivation.
//!
//! ## Hierarchy
//!
//! - `Resolver`: the row-digest resolver trait, `Fn_Resolver` closure adapter
//!   and `Current_Only`.
//! - `Row_State`: `Error_Digest`, `Current_Row`, `Same_Row`,
//!   `Resolve_Current`/`Resolve_Current_Row`, `State_Tuple`/`State_Row` and the
//!   `Row_Path`/`Section_Row` helpers (with `Read_Path`).
//! - `Current_Section_Root`: `With_Resolver`/`Fn` state-row section fold.
//! - `Fresh`: tasks, freshness findings, `Fn`/`With`/`With_Resolver`/
//!   `With_Session`/`Batch` and `Artifact`/`Artifact_Batch`.
//! - `Session`: `Struct` session state with `New`, file/directory/glob/section/
//!   certificate-row and declared-row memo methods, `Section_Rows`,
//!   `Fresh_With_Session` and the `Session_Resolver` view.
//! - `Declared`: `Vocabulary`, `Source`, `Resolver_Source`, `Input`/`Inputs`/
//!   `Output`; `Output_State`: `State` and `Check`.
//! - `Test`: the inline unit tests moved to `Certificate/Test.rs`.
//!
//! ## Limits
//!
//! - `Fresh` recomputes `File`, `Section`, `Directory` and `Glob` rows through
//!   `Hosted::Digest::Tree`, the same owner the provenance manifest uses.
//!   `Symbolic` rows are skipped by design; `Missing` rows are reported as
//!   missing (output `BuildOnly` rows are exempt).
//! - `Read_Path` resolves file digests through the one
//!   `Hosted::Scan::File::Digest_For_Root` engine: the persistent
//!   metadata-validated digest owner rooted at the shared scan-cache family
//!   directory when the shared cache is enabled, and the process stamp cache
//!   otherwise; both return the identical digest and error contract.
//! - Verification proves digest and structure consistency, not semantic
//!   invariants; each generator keeps its own semantic check.

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use serde::{Deserialize, Serialize};

use crate::Derivation::{Certificate, Key};

/// Canonical certificate schema tag.
pub const Schema: &str = "Land.Certificate/1";

/// Digest algorithm recorded for every `SHA256` field.
pub const Digest_Algorithm: &str = "sha256";

/// Closed policy vocabulary shared by certificates and the generation ledger.
pub const Policies: &[&str] =
	&["CheckedIn", "BuildOnly", "Mixed", "DirectiveOnly"];

/// Closed digest-row kind vocabulary.
pub const Kinds: &[&str] =
	&["File", "Directory", "Glob", "Section", "Missing", "Symbolic"];

/// One recorded input or output digest row.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DigestRow {
	/// Repository-relative path, glob pattern or symbolic input name.
	pub Path: String,

	/// `File`, `Directory`, `Glob`, `Section`, `Missing` or `Symbolic`.
	#[serde(default)]
	pub Kind: String,

	/// Lowercase SHA-256 hex; empty for `Symbolic` and `Missing`.
	#[serde(rename = "SHA256", alias = "Sha256", default)]
	pub SHA256: String,

	/// Total bytes hashed; zero for `Symbolic` and `Missing`.
	#[serde(default)]
	pub Bytes: u64,

	/// For outputs: `CheckedIn` or `BuildOnly`; empty for inputs.
	#[serde(default, skip_serializing_if = "String::is_empty")]
	pub Policy: String,
}

// Carrier subject Kind for one certificate digest row.
Carrier::Define_Container_Kind!(
	DigestRowKind,
	"CertificateDigestRow",
	DigestRow
);

/// Canonical Container row carrying one certificate digest row as its Body.
pub type DigestRowContainer = Carrier::Container<DigestRowKind>;

/// Canonical Item-role alias for one certificate digest row Container row.
pub type DigestRowNotice = Carrier::Notice<DigestRowKind>;

impl DigestRow {
	/// Wraps one certificate digest row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> DigestRowContainer {
		DigestRowContainer::From_Body(NoticeID.into(), self.clone())
	}
}

impl DigestRow {
	/// Digest raw bytes as one row of `Kind`.
	pub fn From_Bytes(Path: &str, Kind: &str, Bytes: &[u8]) -> Self {
		DigestRow {
			Path: Path.to_string(),

			Kind: Kind.to_string(),

			SHA256: crate::Digest::Bytes::Fn(Bytes),

			Bytes: Bytes.len() as u64,

			Policy: String::new(),
		}
	}

	/// Digest UTF-8 text as a `File` row.
	pub fn From_Text(Path: &str, Text: &str) -> Self {
		Self::From_Bytes(Path, "File", Text.as_bytes())
	}

	/// Digest one directory tree below `Root` as a `Directory` row.
	///
	/// # Errors
	///
	/// Returns a message naming `Relative` when the tree cannot be read.
	pub fn From_Directory(Root: &Path, Relative: &str) -> Result<Self, String> {
		let (SHA256, Bytes) =
			crate::Digest::Tree::Directory(&Root.join(Relative))
				.map_err(|Why| format!("{Relative}: {Why}"))?;

		Ok(DigestRow {
			Path: Relative.to_string(),
			Kind: String::from("Directory"),
			SHA256,
			Bytes,
			Policy: String::new(),
		})
	}

	/// Digest the files matched by one root-relative pattern as a `Glob` row.
	///
	/// # Errors
	///
	/// Returns a message naming `Pattern` when the glob is invalid or a
	/// matched file cannot be read.
	pub fn From_Glob(Root: &Path, Pattern: &str) -> Result<Self, String> {
		let (SHA256, Bytes) = crate::Digest::Tree::Glob(Root, Pattern)
			.map_err(|Why| format!("{Pattern}: {Why}"))?;

		Ok(DigestRow {
			Path: Pattern.to_string(),
			Kind: String::from("Glob"),
			SHA256,
			Bytes,
			Policy: String::new(),
		})
	}

	/// Read and digest one file below `Root` as a `File` row.
	///
	/// # Errors
	///
	/// Returns a message naming `Relative` when the file cannot be read.
	pub fn From_File(Root: &Path, Relative: &str) -> Result<Self, String> {
		// Metadata-validated SHA-256 of the raw bytes through the shared scan
		// stamp cache (identical row whether the file was read or cached).
		let (SHA256, Bytes) = crate::Scan::File::Digest(&Root.join(Relative))
			.map_err(|Why| format!("{Relative}: {Why}"))?;

		Ok(DigestRow {
			Path: Relative.to_string(),
			Kind: String::from("File"),
			SHA256,
			Bytes,
			Policy: String::new(),
		})
	}

	/// Mark a row with an output commit policy.
	pub fn With_Policy(mut self, Policy: &str) -> Self {
		self.Policy = Policy.to_string();

		self
	}

	/// Whether the row carries the digest shape its `Kind` requires.
	pub fn Is_Well_Formed(&self) -> bool {
		match self.Kind.as_str() {
			"Symbolic" | "Missing" => self.SHA256.is_empty() && self.Bytes == 0,

			"File" | "Directory" | "Glob" | "Section" => {
				crate::Digest::Is_Canonical::Fn(&self.SHA256)
			},

			_ => false,
		}
	}
}

/// One keyed internal derivation stage.
#[derive(
	Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct Stage {
	/// Stage name (`ingest`, `knowledge`, `decide`, `services`, `plan`, ...).
	pub Name: String,

	/// Content-addressed stage key.
	pub Key: String,

	/// Lowercase SHA-256 hex of the stage output.
	pub Digest: String,
}

// Carrier subject Kind for one certificate stage row.
Carrier::Define_Container_Kind!(StageKind, "CertificateStage", Stage);
/// Canonical Container row carrying one certificate stage row as its Body.
pub type StageContainer = Carrier::Container<StageKind>;
/// Canonical Item-role alias for one certificate stage row Container row.
pub type StageNotice = Carrier::Notice<StageKind>;
impl Stage {
	/// Wraps one certificate stage row in one canonical Container row.
	pub fn Into_Container(
		&self,
		NoticeID: impl Into<String>,
	) -> StageContainer {
		StageContainer::From_Body(NoticeID.into(), self.clone())
	}
}

/// One recorded domain invariant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invariant {
	/// Stable invariant id.
	pub ID: String,

	/// Whether the invariant holds.
	pub Ok: bool,

	/// Human-readable detail.
	pub Detail: String,
}

// Carrier subject Kind for one certificate invariant row.
Carrier::Define_Container_Kind!(
	InvariantKind,
	"CertificateInvariant",
	Invariant
);
/// Canonical Container row carrying one certificate invariant row as its Body.
pub type InvariantContainer = Carrier::Container<InvariantKind>;
/// Canonical Item-role alias for one certificate invariant row Container row.
pub type InvariantNotice = Carrier::Notice<InvariantKind>;
impl Invariant {
	/// Wraps one certificate invariant row in one canonical Container row.
	pub fn Into_Container(
		&self,
		NoticeID: impl Into<String>,
	) -> InvariantContainer {
		InvariantContainer::From_Body(NoticeID.into(), self.clone())
	}
}

/// One deterministic verification finding.
#[derive(
	Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct Problem {
	/// Stable problem code (`Schema`, `KeyMismatch`, `StaleInput`,
	/// `DriftedOutput`, `MissingOutput`, `InvariantFailed`, ...).
	pub Code: String,

	/// Repository-relative path or field name the problem names, or empty.
	pub Path: String,

	/// Human-readable detail with recorded and current values.
	pub Detail: String,

	/// Exact regeneration command for the owning certificate.
	pub Regen: String,
}

// Carrier subject Kind for one certificate verification problem row.
Carrier::Define_Container_Kind!(ProblemKind, "CertificateProblem", Problem);
/// Canonical Container row carrying one certificate verification problem row as
/// its Body.
pub type ProblemContainer = Carrier::Container<ProblemKind>;
/// Canonical Item-role alias for one certificate verification problem row
/// Container row.
pub type ProblemNotice = Carrier::Notice<ProblemKind>;
impl Problem {
	/// Wraps one certificate verification problem row in one canonical
	/// Container row.
	pub fn Into_Container(
		&self,
		NoticeID: impl Into<String>,
	) -> ProblemContainer {
		ProblemContainer::From_Body(NoticeID.into(), self.clone())
	}
}

impl Problem {
	/// Build one problem row.
	pub fn New(
		Code: &str,
		Path: &str,
		Detail: impl Into<String>,
		Regen: &str,
	) -> Self {
		Problem {
			Code: Code.to_string(),
			Path: Path.to_string(),
			Detail: Detail.into(),
			Regen: Regen.to_string(),
		}
	}
}

pub(crate) fn Regen_Of(Certificate: &Certificate) -> &str {
	match Certificate.Regen.is_empty() {
		true => "Maintain Provenance",

		false => Certificate.Regen.as_str(),
	}
}

/// The authoritative producer identity a caller's ledger or registry expects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Authority {
	/// Expected derivation domain id.
	pub Domain: String,

	/// Expected generator name.
	pub Generator: String,
}

impl Authority {
	/// Build an authority row from a domain id and generator name.
	pub fn New(Domain: &str, Generator: &str) -> Self {
		Authority {
			Domain: Domain.to_string(),
			Generator: Generator.to_string(),
		}
	}
}

/// Compare a certificate's `Generator` with the authoritative producer name.
pub fn Check_Generator(
	Certificate: &Certificate,
	Expected: &str,
) -> Option<Problem> {
	let Regen = Regen_Of(Certificate);

	if Expected.is_empty() {
		return Some(Problem::New(
			"GeneratorAuthority",
			"Generator",
			String::from("authoritative generator name is empty"),
			Regen,
		));
	}

	if Certificate.Generator != Expected {
		return Some(Problem::New(
			"GeneratorMismatch",
			"Generator",
			format!(
				"certificate generator `{}` differs from authoritative \
				 generator `{Expected}`",
				Certificate.Generator
			),
			Regen,
		));
	}

	None
}

/// Check both domain and generator against the caller's authority row.
pub fn Verify_Authority(
	Certificate: &Certificate,
	Authority: &Authority,
) -> Vec<Problem> {
	let Regen = Regen_Of(Certificate);

	let mut Problems: Vec<Problem> = Vec::new();

	if Certificate.Domain != Authority.Domain {
		Problems.push(Problem::New(
			"DomainMismatch",
			"Domain",
			format!(
				"certificate domain `{}` differs from authoritative domain \
				 `{}`",
				Certificate.Domain, Authority.Domain
			),
			Regen,
		));
	}

	if let Some(Problem) = Check_Generator(Certificate, &Authority.Generator) {
		Problems.push(Problem);
	}

	Problems.sort();

	Problems.dedup();

	Problems
}

fn Check_Key(
	Value: &Key,
	Field: &str,
	Problems: &mut Vec<Problem>,
	Regen: &str,
) {
	if !Value.Is_Canonical() {
		Problems.push(Problem::New(
			"InvalidKey",
			Field,
			format!(
				"{Field} `{}` is not one lowercase SHA-256 hex digest",
				Value.As_Str()
			),
			Regen,
		));
	}
}

/// Render one certificate as deterministic pretty JSON with a trailing newline.
///
/// # Errors
///
/// Returns a message when the certificate cannot be serialized.
pub fn JSON(Certificate: &Certificate) -> Result<String, String> {
	let mut Text = serde_json::to_string_pretty(Certificate)
		.map_err(|Why| format!("certificate: {Why}"))?;

	Text.push('\n');

	Ok(Text)
}

/// Sort every set-like certificate field into canonical order.
pub fn Canonicalize(Certificate: &mut Certificate) {
	Certificate.Dependencies.sort();

	Certificate.Dependencies.dedup();

	let Row_Order = |A: &DigestRow, B: &DigestRow| {
		A.Path.cmp(&B.Path).then(A.Kind.cmp(&B.Kind))
	};

	Certificate.Inputs.sort_by(&Row_Order);

	Certificate.Outputs.sort_by(&Row_Order);

	Certificate.Stages.sort();

	Certificate.Invariants.sort_by(|A, B| {
		A.ID.cmp(&B.ID).then(A.Ok.cmp(&B.Ok)).then(A.Detail.cmp(&B.Detail))
	});

	let Severity_Order = |Value: &crate::Derivation::Severity| {
		match Value {
			crate::Derivation::Severity::Error => 0u8,

			crate::Derivation::Severity::Warning => 1,

			crate::Derivation::Severity::Note => 2,
		}
	};

	Certificate.Findings.sort_by(|A, B| {
		A.Domain
			.cmp(&B.Domain)
			.then(Severity_Order(&A.Severity).cmp(&Severity_Order(&B.Severity)))
			.then(A.Code.cmp(&B.Code))
			.then(A.Message.cmp(&B.Message))
			.then(A.Subject.cmp(&B.Subject))
	});
}

/// Render a canonicalized clone as deterministic pretty JSON with a trailing
/// newline.
///
/// # Errors
///
/// Returns a message when the certificate cannot be serialized.
pub fn Canonical_JSON(Certificate: &Certificate) -> Result<String, String> {
	let mut Canonical = Certificate.clone();

	Canonicalize(&mut Canonical);

	JSON(&Canonical)
}

/// Parse one canonical certificate document.
///
/// # Errors
///
/// Returns a message when the text is not a certificate JSON document.
pub fn Parse(Text: &str) -> Result<Certificate, String> {
	serde_json::from_str(Text).map_err(|Why| format!("certificate: {Why}"))
}

/// Read and parse one certificate file below `Root`.
///
/// # Errors
///
/// Returns a message naming `Relative` when it cannot be read or parsed.
pub fn Read(Root: &Path, Relative: &str) -> Result<Certificate, String> {
	let At = Root.join(Relative);

	// Cross-run parsed certificate reuse through the shared persistent scan
	// cache: a valid certificate with an unchanged stamp returns the parsed
	// rows without reading or parsing the JSON again. A missing, unreadable or
	// invalid document falls through to the exact read/parse error path below.
	if crate::Cache::Enabled::Fn() {
		if let Ok(Parsed) = crate::Scan::File::Parsed::<Option<Certificate>>(
			"provenance.certificate",
			&At,
			|Text| Parse(Text).ok(),
		) {
			if let Some(Cert) = Parsed.as_ref().clone() {
				return Ok(Cert);
			}
		}
	}

	let Text = crate::Scan::File::Text(&At)
		.map_err(|Why| format!("{Relative}: {Why}"))?;

	Parse(&Text).map_err(|Why| format!("{Relative}: {Why}"))
}

fn Verify_Rows(
	Section: &str,
	Rows: &[DigestRow],
	Problems: &mut Vec<Problem>,
	Regen: &str,
) {
	// Per-row shape/kind/digest/policy checks are independent; check rows
	// concurrently on the shared Hosted Rayon pool (wasm sequential) and fold
	// in row order below while tracking duplicate paths sequentially, so the
	// problem rows and their order are identical to a sequential pass.
	let Check_Row = |Row: &DigestRow| -> (bool, Vec<Problem>) {
		let mut Local: Vec<Problem> = Vec::new();

		if Row.Path.is_empty() {
			Local.push(Problem::New(
				"EmptyPath",
				Section,
				format!("{Section} has a row without a path"),
				Regen,
			));
		}

		if !Kinds.contains(&Row.Kind.as_str()) {
			Local.push(Problem::New(
				"InvalidKind",
				&Row.Path,
				format!(
					"{Section} `{}` has unknown kind `{}`",
					Row.Path, Row.Kind
				),
				Regen,
			));
		} else if !Row.Is_Well_Formed() {
			Local.push(Problem::New(
				"InvalidDigest",
				&Row.Path,
				format!(
					"{Section} `{}` has kind `{}` with digest `{}` and \
					 {} bytes",
					Row.Path, Row.Kind, Row.SHA256, Row.Bytes
				),
				Regen,
			));
		}

		if !Row.Policy.is_empty()
			&& !matches!(Row.Policy.as_str(), "CheckedIn" | "BuildOnly")
		{
			Local.push(Problem::New(
				"InvalidPolicy",
				&Row.Path,
				format!(
					"{Section} `{}` has policy `{}` (expected CheckedIn or \
					 BuildOnly)",
					Row.Path, Row.Policy
				),
				Regen,
			));
		}

		(Row.Path.is_empty(), Local)
	};

	#[cfg(not(target_family = "wasm"))]
	let Checked: Vec<(bool, Vec<Problem>)> =
		crate::Execution::Rayon::Map(Rows, |Row| Check_Row(Row));

	#[cfg(target_family = "wasm")]
	let Checked: Vec<(bool, Vec<Problem>)> =
		Rows.iter().map(|Row| Check_Row(Row)).collect();

	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

	for (Row, (Path_Empty, Local)) in Rows.iter().zip(Checked) {
		if !Path_Empty && !Seen.insert(Row.Path.as_str()) {
			Problems.push(Problem::New(
				"DuplicateRow",
				&Row.Path,
				format!("{Section} records `{}` more than once", Row.Path),
				Regen,
			));
		}

		Problems.extend(Local);
	}
}

/// Structural verification of one canonical certificate; returns every
/// problem in deterministic order.
pub fn Verify(Certificate: &Certificate) -> Vec<Problem> {
	let Regen = Regen_Of(Certificate);

	let mut Problems: Vec<Problem> = Vec::new();

	if Certificate.Schema != Schema {
		Problems.push(Problem::New(
			"Schema",
			"",
			format!(
				"certificate schema `{}` is not `{Schema}`",
				Certificate.Schema
			),
			Regen,
		));
	}

	if Certificate.Machine != crate::Derivation::MachineVersion {
		Problems.push(Problem::New(
			"MachineVersion",
			"",
			format!(
				"certificate machine `{}` is not `{}`",
				Certificate.Machine,
				crate::Derivation::MachineVersion
			),
			Regen,
		));
	}

	for (Field, Value) in [
		("Domain", &Certificate.Domain),
		("Generator", &Certificate.Generator),
		("Version", &Certificate.Version),
		("Regen", &Certificate.Regen),
	] {
		if Value.is_empty() {
			Problems.push(Problem::New(
				"MetadataMissing",
				Field,
				format!("{Field} is empty"),
				Regen,
			));
		}
	}

	if !Policies.contains(&Certificate.Policy.as_str()) {
		Problems.push(Problem::New(
			"InvalidPolicy",
			"",
			format!(
				"certificate policy `{}` is not CheckedIn, BuildOnly, Mixed \
				 or DirectiveOnly",
				Certificate.Policy
			),
			Regen,
		));
	}

	Check_Key(&Certificate.Input, "Input", &mut Problems, Regen);

	Check_Key(&Certificate.Key, "Key", &mut Problems, Regen);

	let mut Sorted = Certificate.Dependencies.clone();

	Sorted.sort();

	Sorted.dedup();

	if Sorted != Certificate.Dependencies {
		Problems.push(Problem::New(
			"DependenciesOrder",
			"",
			String::from(
				"dependencies are not sorted and unique by domain/key/version",
			),
			Regen,
		));
	}

	for Each in &Certificate.Dependencies {
		if Each.Domain.is_empty() || Each.Version.is_empty() {
			Problems.push(Problem::New(
				"DependencyIdentity",
				&Each.Domain,
				String::from("dependency row has an empty domain or version"),
				Regen,
			));
		}

		Check_Key(&Each.Input, "Dependency.Input", &mut Problems, Regen);

		Check_Key(&Each.Key, "Dependency.Key", &mut Problems, Regen);
	}

	if Certificate.Input.Is_Canonical() && Certificate.Key.Is_Canonical() {
		let Folded = crate::Derivation::Fold_Key(
			&Certificate.Input,
			&Certificate.Dependencies,
		);

		if Folded != Certificate.Key {
			Problems.push(Problem::New(
				"KeyMismatch",
				"",
				format!(
					"Key {} is not the fold of Input {} and {} \
					 dependencies (expected {})",
					Certificate.Key.As_Str(),
					Certificate.Input.As_Str(),
					Certificate.Dependencies.len(),
					Folded.As_Str()
				),
				Regen,
			));
		}
	}

	Verify_Rows("Inputs", &Certificate.Inputs, &mut Problems, Regen);

	Verify_Rows("Outputs", &Certificate.Outputs, &mut Problems, Regen);

	for Each in &Certificate.Stages {
		if Each.Name.is_empty() {
			Problems.push(Problem::New(
				"StageName",
				"Stages",
				String::from("stage row has an empty name"),
				Regen,
			));
		}

		if !crate::Digest::Is_Canonical::Fn(&Each.Key) {
			Problems.push(Problem::New(
				"StageKey",
				&Each.Name,
				format!("stage `{}` key is not canonical", Each.Name),
				Regen,
			));
		}

		if !crate::Digest::Is_Canonical::Fn(&Each.Digest) {
			Problems.push(Problem::New(
				"StageDigest",
				&Each.Name,
				format!("stage `{}` digest is not canonical", Each.Name),
				Regen,
			));
		}
	}

	for Each in &Certificate.Invariants {
		if Each.ID.is_empty() {
			Problems.push(Problem::New(
				"InvariantID",
				"Invariants",
				String::from("invariant row has an empty id"),
				Regen,
			));
		}

		if !Each.Ok {
			Problems.push(Problem::New(
				"InvariantFailed",
				&Each.ID,
				Each.Detail.clone(),
				Regen,
			));
		}
	}

	for Each in &Certificate.Findings {
		if Each.Severity == crate::Derivation::Severity::Error {
			Problems.push(Problem::New(
				&Each.Code,
				Each.Subject.as_deref().unwrap_or(""),
				Each.Message.clone(),
				Regen,
			));
		}
	}

	Problems.sort();

	Problems.dedup();

	Problems
}

/// Copy the provenance fields from a parsed domain certificate onto the
/// engine certificate of the same derivation.
pub fn Attach(Target: &mut Certificate, Source: &Certificate) {
	Target.Generator = Source.Generator.clone();

	Target.Stages = Source.Stages.clone();

	Target.Inputs = Source.Inputs.clone();

	Target.Outputs = Source.Outputs.clone();

	Target.Invariants = Source.Invariants.clone();

	Target.Regen = Source.Regen.clone();

	Target.Policy = Source.Policy.clone();

	Target.Metadata = Source.Metadata.clone();
}

pub mod Current_Section_Root;

pub mod Declared;

pub mod Fresh;

pub mod Output_State;

#[path = "Certificate/Resolver.rs"]
mod Resolver_Impl;

pub use Resolver_Impl::{Current_Only, Fn_Resolver, Resolver};

pub mod Row_State;

pub mod Session;

pub use Current_Section_Root::Fn as Current_Section_Root;

pub use Fresh::{
	Artifact as Verify_Artifact,
	Artifact_Batch as Verify_Artifact_Batch,
	Batch as Fresh_Batch,
	Fn as Fresh,
	With as Fresh_With,
	With_Session as Fresh_With_Session,
};

pub(crate) use Row_State::Row_Path;

#[cfg(test)]
mod Test;
