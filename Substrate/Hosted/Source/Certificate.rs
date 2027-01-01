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
//! - `Fresh(&Certificate, Root)`: recompute every recorded `File`, `Section`,
//!   `Directory` and `Glob` input/output digest and report stale, drifted or
//!   missing rows. Rows are verified in parallel with a bounded worker pool;
//!   results are sorted and deduplicated deterministically.
//! - `Fresh_Batch` / `Verify_Artifact_Batch`: verify many certificates in one
//!   call while preserving input order.
//! - `Current_Section_Root(Root, Rows, Resolve)`: Merkle section identity over
//!   the current state of one input/output row section; each leaf is the
//!   recorded row identity plus the resolved current digest or its
//!   deterministic missing/empty/unreadable/recorded state, folded through
//!   `Hosted::Stage::Digest_Rows`. The identity is additional verification
//!   state and is never written into a certificate.
//! - `Verify_Artifact(Root, Relative)`: read, `Verify` and `Fresh` one
//!   checked-in certificate file; the single verifier for provenance gates.
//! - `Check_Generator` / `Verify_Authority`: compare a certificate's
//!   `Generator` (and optionally `Domain`) with the authoritative producer
//!   supplied by the caller's ledger or registry.
//! - `Attach(&mut Certificate, &Certificate)`: copy the provenance fields
//!   (`Generator`, `Stages`, `Inputs`, `Outputs`, `Invariants`, `Regen`,
//!   `Policy`, `Metadata`) from a parsed domain certificate onto the engine's
//!   certificate for the same derivation.
//!
//! ## Limits
//!
//! - `Fresh` recomputes `File`, `Section`, `Directory` and `Glob` rows through
//!   `Hosted::Digest::Tree`, the same owner the provenance manifest uses.
//!   `Symbolic` rows are skipped by design; `Missing` rows are reported as
//!   missing (output `BuildOnly` rows are exempt).
//! - `Read_Path` resolves file digests through the persistent
//!   metadata-validated `Hosted::Derivation::Incremental::File_Digest_With`
//!   owner rooted at the shared scan-cache family directory when the shared
//!   cache is enabled, and the process stamp cache otherwise; both return the
//!   identical digest and error contract.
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
Carrier::Define_Container_Kind!(DigestRowKind, "CertificateDigestRow", DigestRow);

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
Carrier::Define_Container_Kind!(InvariantKind, "CertificateInvariant", Invariant);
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
/// Canonical Container row carrying one certificate verification problem row as its Body.
pub type ProblemContainer = Carrier::Container<ProblemKind>;
/// Canonical Item-role alias for one certificate verification problem row Container row.
pub type ProblemNotice = Carrier::Notice<ProblemKind>;
impl Problem {
	/// Wraps one certificate verification problem row in one canonical Container row.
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

fn Regen_Of(Certificate: &Certificate) -> &str {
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

fn Read_Path(
	Root: &Path,

	Path_Text: &str,
) -> Result<Option<(String, u64)>, String> {

	let At = Root.join(Path_Text);

	// Metadata-validated SHA-256 of the raw file bytes through the shared
	// persistent file-digest owner rooted at the scan-cache family directory
	// when the shared cache is enabled, and the process stamp cache otherwise.
	// Both return the identical digest and error contract; the persistent
	// record lets an unchanged certificate row reuse its digest across runs
	// without reading the file again.
	let Digest = match crate::Cache::Enabled::Fn() {
		true => {
			let Policy = crate::Derivation::Incremental::Policy::With_Root(
				crate::Cache::Layout::Resolve(
					Root,

					crate::Cache::Layout::Kind::Scan,
				),
			);

			crate::Derivation::Incremental::File_Digest_With(&Policy, &At)
		},

		false => crate::Scan::File::Digest(&At),
	};

	match Digest {
		Ok((SHA, Bytes)) => Ok(Some((SHA, Bytes))),

		Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => Ok(None),

		Err(Why) => Err(format!("{Path_Text}: {Why}")),
	}
}

/// The file path of one digest row (the part before `#` for Section rows).
pub(crate) fn Row_Path(Row: &DigestRow) -> &str {

	if Row.Kind == "Section" {
		Row.Path
			.split_once('#')
			.map(|(Path, _)| Path)
			.unwrap_or(Row.Path.as_str())
	} else {
		Row.Path.as_str()
	}
}

#[derive(Clone, Copy)]
enum Task<'a> {

	Input(&'a DigestRow),

	Output(&'a DigestRow),
}

fn Same_Row(Row: &DigestRow, SHA: &str, Bytes: u64) -> bool {

	// The SHA-256 digest is the freshness authority. `Bytes` is auxiliary
	// metadata: legacy glob rows recorded `0` as an unspecified byte count, so
	// zero stays compatible while a non-zero recorded count must match.
	Row.SHA256 == SHA && (Row.Bytes == 0 || Row.Bytes == Bytes)
}

enum Current_Row {

	Digest { SHA: String, Bytes: u64, Label: String },

	Missing { Label: &'static str },

	Glob_Empty,

	Unreadable(String),

	Skipped,
}

fn Resolve_Current<F>(
	Row: &DigestRow,

	Root: &Path,

	Resolve: &F,
) -> Current_Row
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {

	if !matches!(Row.Kind.as_str(), "File" | "Section" | "Directory" | "Glob") {
		return Current_Row::Skipped;
	}

	// A generator may own a digest convention that is not the canonical tree
	// row stream (for example a composite JSON digest over selected files).
	// The caller's resolver answers those rows; `None` falls through to the
	// canonical `Hosted::Digest::Tree` verification below.
	if let Some(Custom) = Resolve(Row, Root) {
		return match Custom {
			Ok((SHA, Bytes)) => {
				Current_Row::Digest {
					SHA,

					Bytes,

					Label: Row.Kind.to_ascii_lowercase(),
				}
			},

			Err(Why) => Current_Row::Unreadable(Why),
		};
	}

	match Row.Kind.as_str() {
		"File" | "Section" => {
			match Read_Path(Root, Row_Path(Row)) {
				Ok(Some((SHA, Bytes))) => {
					Current_Row::Digest {
						SHA,

						Bytes,

						Label: String::from("file"),
					}
				},

				Ok(None) => Current_Row::Missing { Label: "file" },

				Err(Why) => Current_Row::Unreadable(Why),
			}
		},

		"Directory" => {
			let Full = Root.join(&Row.Path);

			if !Full.is_dir() {
				return Current_Row::Missing { Label: "directory" };
			}

			match crate::Digest::Tree::Directory(&Full) {
				Ok((SHA, Bytes)) => {
					Current_Row::Digest {
						SHA,

						Bytes,

						Label: String::from("directory"),
					}
				},

				Err(Why) => Current_Row::Unreadable(Why),
			}
		},

		"Glob" => {
			match crate::Digest::Tree::Glob(Root, &Row.Path) {
				Ok((SHA, Bytes)) if SHA.is_empty() => Current_Row::Glob_Empty,

				Ok((SHA, Bytes)) => {
					Current_Row::Digest {
						SHA,

						Bytes,

						Label: String::from("glob"),
					}
				},

				Err(Why) => Current_Row::Unreadable(Why),
			}
		},

		_ => Current_Row::Skipped,
	}
}

/// Canonical state row of one certificate digest row for Merkle section
/// identities: the recorded row identity plus the current digest, or a
/// deterministic missing/empty/unreadable/recorded state.
fn Current_State_Row<F>(
	Row: &DigestRow,

	Root: &Path,

	Resolve: &F,
) -> DigestRow
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {

	let (State, SHA256, Bytes) = match Resolve_Current(Row, Root, Resolve) {
		Current_Row::Digest { SHA, Bytes, .. } => ("Current", SHA, Bytes),

		Current_Row::Missing { .. } => ("Missing", String::new(), 0),

		Current_Row::Glob_Empty => ("Empty", String::new(), 0),

		Current_Row::Unreadable(Why) => {
			("Unreadable", crate::Digest::Bytes::Fn(Why.as_bytes()), 0)
		},

		Current_Row::Skipped => ("Recorded", Row.SHA256.clone(), Row.Bytes),
	};

	DigestRow {
		Path: Row.Path.clone(),

		Kind: format!("{}\u{1f}{State}", Row.Kind),

		SHA256,

		Bytes,

		Policy: Row.Policy.clone(),
	}
}

/// Merkle section root over the current state of one certificate input or
/// output section: each leaf is the canonical state row of one recorded
/// certificate row (recorded identity plus the resolved current digest or
/// its deterministic missing/empty/unreadable/recorded state), folded
/// through `Hosted::Stage::Digest_Rows`. An unchanged section keeps its exact
/// root; any changed byte, path, kind, policy or read state changes it. This
/// is an additional verification identity and is never written into a
/// certificate.
pub fn Current_Section_Root<F>(
	Root: &Path,

	Rows: &[DigestRow],

	Resolve: &F,
) -> String
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {

	let States: Vec<DigestRow> = crate::Derivation::Incremental::Parallel_Map(
		Rows,

		crate::Derivation::Incremental::Workers(),

		|_, Row| Current_State_Row(Row, Root, Resolve),
	);

	crate::Stage::Digest_Rows(&States)
}

fn Verify_Task<F>(
	Task: Task<'_>,

	Root: &Path,

	Regen: &str,

	Resolve: &F,
) -> Option<Problem>
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {

	let (Row, Is_Input) = match Task {
		Task::Input(Row) => (Row, true),

		Task::Output(Row) => (Row, false),
	};

	let Build_Only = !Is_Input && Row.Policy == "BuildOnly";

	let (Subject, Missing_Code, Drift_Code, Unreadable_Code) = match Is_Input {
		true => ("input", "MissingInput", "StaleInput", "UnreadableInput"),

		false => {
			("output", "MissingOutput", "DriftedOutput", "UnreadableOutput")
		},
	};

	let Drift = |Kind: &str, SHA: &str, Bytes: u64| {
		Problem::New(
			Drift_Code,

			&Row.Path,

			format!(
				"{Subject} {Kind} `{}`: recorded {} ({} bytes) now {} ({} \
				 bytes)",
				Row.Path, Row.SHA256, Row.Bytes, SHA, Bytes
			),

			Regen,
		)
	};

	let Missing = |Kind: &str| {
		if Build_Only {
			None
		} else {
			Some(Problem::New(
				Missing_Code,

				&Row.Path,

				format!(
					"{Subject} {Kind} `{}` is missing (recorded {})",

					Row.Path, Row.SHA256
				),

				Regen,
			))
		}
	};

	match Resolve_Current(Row, Root, Resolve) {
		Current_Row::Skipped => None,

		Current_Row::Digest { SHA, Bytes, Label } => {
			match Same_Row(Row, &SHA, Bytes) {
				true => None,

				false => Some(Drift(&Label, &SHA, Bytes)),
			}
		},

		Current_Row::Missing { Label } => Missing(Label),

		Current_Row::Unreadable(Why) => {
			Some(Problem::New(Unreadable_Code, &Row.Path, Why, Regen))
		},

		Current_Row::Glob_Empty => {
			if Row.SHA256.is_empty() && Row.Bytes == 0 {
				None
			} else if Build_Only {
				None
			} else {
				Some(Problem::New(
					Drift_Code,

					&Row.Path,

					format!(
						"{Subject} glob `{}`: recorded {} ({} bytes) now \
						 matches nothing",
						Row.Path, Row.SHA256, Row.Bytes
					),

					Regen,
				))
			}
		},
	}
}

/// Recompute every recorded `File`, `Section`, `Directory` and `Glob` digest
/// below `Root` and report stale, drifted or missing rows. Rows are verified
/// in parallel; the returned problems are sorted and deduplicated.
pub fn Fresh(Certificate: &Certificate, Root: &Path) -> Vec<Problem> {

	Fresh_With(Certificate, Root, |_, _| None)
}

/// `Fresh` with a caller-supplied digest resolver for rows whose digest
/// convention is owned by the generator instead of `Hosted::Digest::Tree`.
///
/// `Resolve(Row, Root)` returns `Some(Ok((SHA256, Bytes)))` for a row the
/// caller owns, `Some(Err(message))` when that custom digest cannot be
/// computed, or `None` to let the canonical verifier handle the row.
/// Collect one certificate's digest tasks and static missing-row problems.
fn Fresh_Tasks<'a>(
	Certificate: &'a Certificate,

	Regen: &str,

	Tasks: &mut Vec<Task<'a>>,

	Problems: &mut Vec<Problem>,
) {

	for Row in &Certificate.Inputs {
		match Row.Kind.as_str() {
			"File" | "Section" | "Directory" | "Glob" => {
				Tasks.push(Task::Input(Row));
			},

			"Missing" => {
				Problems.push(Problem::New(
					"MissingInput",

					&Row.Path,

					format!("input `{}` is missing", Row.Path),

					Regen,
				))
			},

			_ => {},
		}
	}

	for Row in &Certificate.Outputs {
		match Row.Kind.as_str() {
			"File" | "Section" | "Directory" | "Glob" => {
				Tasks.push(Task::Output(Row));
			},

			"Missing" => {
				if Row.Policy != "BuildOnly" {
					Problems.push(Problem::New(
						"MissingOutput",

						&Row.Path,

						format!("output `{}` is missing", Row.Path),

						Regen,
					));
				}
			},

			_ => {},
		}
	}
}

pub fn Fresh_With<F>(
	Certificate: &Certificate,

	Root: &Path,

	Resolve: F,
) -> Vec<Problem>
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {

	let Regen = Regen_Of(Certificate);

	let mut Problems: Vec<Problem> = Vec::new();

	let mut Tasks: Vec<Task<'_>> = Vec::new();

	Fresh_Tasks(Certificate, Regen, &mut Tasks, &mut Problems);

	let Results = crate::Derivation::Incremental::Parallel_Map(
		&Tasks,

		crate::Derivation::Incremental::Workers(),

		|_, Task| Verify_Task(*Task, Root, Regen, &Resolve),
	);

	Problems.extend(Results.into_iter().flatten());

	Problems.sort();

	Problems.dedup();

	Problems
}

/// Verify freshness for many certificates in input order.
pub fn Fresh_Batch(
	Certificates: &[&Certificate],

	Root: &Path,
) -> Vec<Vec<Problem>> {

	let Regens: Vec<&str> =
		Certificates.iter().map(|Each| Regen_Of(Each)).collect();

	let mut Per_Cert_Tasks: Vec<Vec<Task<'_>>> = Vec::new();

	let mut Problems: Vec<Vec<Problem>> = Vec::new();

	for (Certificate, Regen) in Certificates.iter().zip(Regens.iter()) {
		let mut Tasks: Vec<Task<'_>> = Vec::new();

		let mut Static: Vec<Problem> = Vec::new();

		Fresh_Tasks(Certificate, Regen, &mut Tasks, &mut Static);

		Per_Cert_Tasks.push(Tasks);

		Problems.push(Static);
	}

	// Verify every certificate's rows in one bounded pass instead of one
	// worker team per certificate; results are regrouped per certificate in
	// input order and sorted/deduplicated exactly like Fresh_With.
	let Flat: Vec<(usize, Task<'_>)> = Per_Cert_Tasks
		.iter()
		.enumerate()
		.flat_map(|(Index, Tasks)| Tasks.iter().map(move |Task| (Index, *Task)))
		.collect();

	let Resolve = |_: &DigestRow,

	               _: &Path|
	 -> Option<Result<(String, u64), String>> { None };

	let Results = crate::Derivation::Incremental::Parallel_Map(
		&Flat,

		crate::Derivation::Incremental::Workers(),

		|_, (Index, Task)| {
			(*Index, Verify_Task(*Task, Root, Regens[*Index], &Resolve))
		},
	);

	for (Index, Found) in Results {
		if let Some(Found) = Found {
			Problems[Index].push(Found);
		}
	}

	for Each in &mut Problems {
		Each.sort();

		Each.dedup();
	}

	Problems
}

/// Read, structurally verify and freshness-check one checked-in certificate.
///
/// # Errors
///
/// Returns a message when the certificate file is missing or malformed.
pub fn Verify_Artifact(
	Root: &Path,

	Relative: &str,
) -> Result<Vec<Problem>, String> {

	let Certificate = Read(Root, Relative)?;

	let mut Problems = Verify(&Certificate);

	Problems.extend(Fresh(&Certificate, Root));

	Problems.sort();

	Problems.dedup();

	Ok(Problems)
}

/// Read, structurally verify and freshness-check many checked-in certificates
/// in parallel; results keep the input order.
pub fn Verify_Artifact_Batch(
	Root: &Path,

	Relatives: &[&str],
) -> Vec<Result<Vec<Problem>, String>> {

	let Items: Vec<String> =
		Relatives.iter().map(|Each| (*Each).to_string()).collect();

	// Read and structurally verify every certificate concurrently, then verify
	// all readable certificates' digest rows in one bounded worker pass
	// instead of spawning a nested worker team per certificate.
	let Loaded: Vec<Result<(Certificate, Vec<Problem>), String>> =
		crate::Derivation::Incremental::Parallel_Map(
			&Items,

			crate::Derivation::Incremental::Workers(),

			|_, Relative| {
				let Certificate = Read(Root, Relative)?;

				let Problems = Verify(&Certificate);

				Ok((Certificate, Problems))
			},
		);

	let mut Certificates: Vec<Option<Certificate>> =
		Vec::with_capacity(Loaded.len());

	let mut Problems: Vec<Vec<Problem>> = Vec::with_capacity(Loaded.len());

	let mut Failed: Vec<Option<String>> = Vec::with_capacity(Loaded.len());

	for Each in Loaded {
		match Each {
			Ok((Certificate, Structural)) => {
				Certificates.push(Some(Certificate));

				Problems.push(Structural);

				Failed.push(None);
			},

			Err(Why) => {
				Certificates.push(None);

				Problems.push(Vec::new());

				Failed.push(Some(Why));
			},
		}
	}

	let Regens: Vec<Option<String>> = Certificates
		.iter()
		.map(|Each| {
			Each.as_ref().map(|Certificate| Regen_Of(Certificate).to_string())
		})
		.collect();

	let Fresh: Vec<(usize, Option<Problem>)> = {
		let mut Per_Cert_Tasks: Vec<Vec<Task<'_>>> = Vec::new();

		let mut Cert_Index: Vec<usize> = Vec::new();

		for (Index, Certificate) in Certificates.iter().enumerate() {
			let Some(Certificate) = Certificate else {
				continue;
			};

			let Regen = Regens[Index].as_deref().unwrap_or("");

			let mut Tasks: Vec<Task<'_>> = Vec::new();

			let mut Static: Vec<Problem> = Vec::new();

			Fresh_Tasks(Certificate, Regen, &mut Tasks, &mut Static);

			Problems[Index].extend(Static);

			Per_Cert_Tasks.push(Tasks);

			Cert_Index.push(Index);
		}

		let Flat: Vec<(usize, Task<'_>)> = Per_Cert_Tasks
			.iter()
			.zip(Cert_Index.iter())
			.flat_map(|(Tasks, Index)| {
				Tasks.iter().map(move |Task| (*Index, *Task))
			})
			.collect();

		let Resolve =
			|_: &DigestRow,

			 _: &Path|
			 -> Option<Result<(String, u64), String>> { None };

		crate::Derivation::Incremental::Parallel_Map(
			&Flat,

			crate::Derivation::Incremental::Workers(),

			|_, (Index, Task)| {
				let Regen = Regens[*Index].as_deref().unwrap_or("");

				(*Index, Verify_Task(*Task, Root, Regen, &Resolve))
			},
		)
	};

	for (Index, Found) in Fresh {
		if let Some(Found) = Found {
			Problems[Index].push(Found);
		}
	}

	let mut Out: Vec<Result<Vec<Problem>, String>> =
		Vec::with_capacity(Problems.len());

	let mut Problem_Iter = Problems.into_iter();

	for Why in Failed {
		let mut Each = Problem_Iter.next().unwrap_or_default();

		match Why {
			Some(Why) => Out.push(Err(Why)),

			None => {
				Each.sort();

				Each.dedup();

				Out.push(Ok(Each));
			},
		}
	}

	Out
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

#[cfg(test)]
mod Test {
	use super::*;

	struct Temp {
		Root: std::path::PathBuf,
	}

	impl Temp {
		fn Create(Label: &str) -> Self {
			static NEXT: std::sync::atomic::AtomicUsize =
				std::sync::atomic::AtomicUsize::new(0);

			let Root = std::env::temp_dir().join(format!(
				"hosted-certificate-{Label}-{}-{}",

				std::process::id(),

				NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
			));

			let _ = std::fs::remove_dir_all(&Root);

			std::fs::create_dir_all(&Root).expect("create temporary root");

			Temp { Root }
		}
	}

	impl Drop for Temp {
		fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
	}

	#[test]
	fn Read_Reuses_Valid_Certificate_And_Preserves_Invalid_Errors() {
		let Temp = Temp::Create("read");

		let Root = &Temp.Root;

		let Input_Key = crate::Derivation::Key::Of(&[b"read-test".as_slice()]);

		let Key = crate::Derivation::Machine::Fold_Key(&Input_Key, &[]);

		let Cert = Certificate {
			Schema: Schema.to_string(),

			Machine: crate::Derivation::MachineVersion.to_string(),

			Domain: String::from("Maintain.Test"),

			Generator: String::from("Maintain Test"),

			Version: String::from("test/1"),

			Input: Input_Key,

			Key,

			Dependencies: Vec::new(),

			Stages: Vec::new(),

			Inputs: Vec::new(),

			Outputs: Vec::new(),

			Findings: Vec::new(),

			Invariants: Vec::new(),

			Regen: String::from("Maintain Test"),

			Policy: String::from("CheckedIn"),

			Metadata: Default::default(),
		};

		let Text = JSON(&Cert).expect("render certificate");

		std::fs::write(Root.join("Cert.json"), &Text)
			.expect("write certificate");

		assert_eq!(Read(Root, "Cert.json").expect("read certificate"), Cert);

		std::fs::write(Root.join("Bad.json"), "{ not json")
			.expect("write invalid certificate");

		let Invalid = Read(Root, "Bad.json").expect_err("invalid certificate");

		assert!(Invalid.contains("certificate"), "{Invalid}");

		let Missing =
			Read(Root, "Absent.json").expect_err("missing certificate");

		assert!(Missing.contains("Absent.json"), "{Missing}");
	}

	#[test]
	fn Track_Current_Section_Root_For_Unchanged_Changed_And_Removed_Rows() {
		let Temp = Temp::Create("section-root");

		let Root = &Temp.Root;

		std::fs::write(Root.join("Input.txt"), "one\n").expect("write input");

		std::fs::create_dir_all(Root.join("Tree")).expect("create tree");

		std::fs::write(Root.join("Tree/Child.txt"), "child\n")
			.expect("write child");

		let Rows = vec![
			DigestRow::From_File(Root, "Input.txt").expect("file row"),

			DigestRow::From_Directory(Root, "Tree").expect("directory row"),

			DigestRow {
				Path: String::from("Custom"),

				Kind: String::from("File"),

				SHA256: String::from("aa"),

				Bytes: 1,

				Policy: String::new(),
			},
		];

		let Resolve = |Row: &DigestRow,

		               _: &Path|
		 -> Option<Result<(String, u64), String>> {
			match Row.Path.as_str() {
				"Custom" => Some(Ok((String::from("bb"), 2))),

				_ => None,
			}
		};

		let First = Current_Section_Root(Root, &Rows, &Resolve);

		assert_eq!(First, Current_Section_Root(Root, &Rows, &Resolve));

		// A changed file row changes the section root.
		std::fs::write(Root.join("Input.txt"), "two\n").expect("change input");

		assert_ne!(First, Current_Section_Root(Root, &Rows, &Resolve));

		std::fs::write(Root.join("Input.txt"), "one\n").expect("restore input");

		assert_eq!(First, Current_Section_Root(Root, &Rows, &Resolve));

		// A removed directory child changes the section root.
		std::fs::remove_file(Root.join("Tree/Child.txt"))
			.expect("remove child");

		assert_ne!(First, Current_Section_Root(Root, &Rows, &Resolve));

		// A resolver-owned row's current digest changes the section root.
		let Other_Resolve = |Row: &DigestRow,

		                     _: &Path|
		 -> Option<Result<(String, u64), String>> {
			match Row.Path.as_str() {
				"Custom" => Some(Ok((String::from("cc"), 2))),

				_ => None,
			}
		};

		assert_ne!(First, Current_Section_Root(Root, &Rows, &Other_Resolve));
	}
}
