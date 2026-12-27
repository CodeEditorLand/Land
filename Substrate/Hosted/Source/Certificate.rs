//! # Hosted::Certificate: the one canonical certificate/provenance schema
//!
//! ## Contract
//!
//! - `Schema`: the canonical certificate schema tag `Land.Certificate/1`. Every
//!   generated-artifact certificate (`Keys.certificate.json`, KnowledgeDce
//!   `Certificate.json`, Tauri `Certificate.json`, ...) is a projection of one
//!   `Hosted::Derivation::Certificate` serialized with this tag; the Deriver
//!   owns the content-addressed `Input`/`Key` model.
//! - `DigestRow`: one content-addressed input or output row (`Path`, `Kind`,
//!   `Sha256`, `Bytes`, `Policy`); the same shape is used by the provenance
//!   manifest entries.
//! - `Stage`: one keyed internal derivation stage (`Name`, `Key`, `Digest`).
//! - `Invariant`: one recorded domain invariant (`Id`, `Ok`, `Detail`).
//! - `Problem`: one deterministic verification finding (`Code`, `Path`,
//!   `Detail`, `Regen`).
//! - `JSON(&Certificate)`: deterministic pretty JSON with a trailing newline;
//!   no timestamps, field order owned by the `Certificate` struct.
//! - `Parse`/`Read`: decode a canonical certificate document.
//! - `Verify(&Certificate)`: structural checks (schema tag, machine version,
//!   domain/generator/version, canonical keys, folded final key, sorted
//!   dependencies, policy vocabulary, digest-row shapes).
//! - `Fresh(&Certificate, Root)`: recompute every recorded file input/output
//!   digest and report stale, drifted or missing rows.
//! - `Verify_Artifact(Root, Relative)`: read, `Verify` and `Fresh` one
//!   checked-in certificate file; the single verifier for provenance gates.
//! - `Attach(&mut Certificate, &Certificate)`: copy the provenance fields
//!   (`Generator`, `Stages`, `Inputs`, `Outputs`, `Invariants`, `Regen`,
//!   `Policy`, `Metadata`) from a parsed domain certificate onto the engine's
//!   certificate for the same derivation.
//!
//! ## Limits
//!
//! - `Fresh` re-hashes `File` rows only; tree/glob/section rows are classified
//!   and digested by the owning generator (`Kind` records how the digest was
//!   produced) and are shape-checked here.
//! - Verification proves digest and structure consistency, not semantic
//!   invariants; each generator keeps its own semantic check.

use std::{collections::BTreeSet, path::Path};

use serde::{Deserialize, Serialize};

use crate::Derivation::{Certificate, Key};

/// Canonical certificate schema tag.
pub const Schema:&str = "Land.Certificate/1";

/// Digest algorithm recorded for every `Sha256` field.
pub const Digest_Algorithm:&str = "sha256";

/// Closed policy vocabulary shared by certificates and the generation ledger.
pub const Policies:&[&str] =
	&["CheckedIn", "BuildOnly", "Mixed", "DirectiveOnly"];

/// One recorded input or output digest row.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DigestRow {
	/// Repository-relative path, glob pattern or symbolic input name.
	pub Path:String,

	/// `File`, `Directory`, `Glob`, `Section`, `Missing` or `Symbolic`.
	#[serde(default)]
	pub Kind:String,

	/// Lowercase SHA-256 hex; empty for `Symbolic` and `Missing`.
	#[serde(default)]
	pub Sha256:String,

	/// Total bytes hashed; zero for `Symbolic` and `Missing`.
	#[serde(default)]
	pub Bytes:u64,

	/// For outputs: `CheckedIn` or `BuildOnly`; empty for inputs.
	#[serde(default, skip_serializing_if = "String::is_empty")]
	pub Policy:String,
}

impl DigestRow {
	/// Digest raw bytes as one row of `Kind`.
	pub fn From_Bytes(Path:&str, Kind:&str, Bytes:&[u8]) -> Self {
		DigestRow {
			Path:Path.to_string(),
			Kind:Kind.to_string(),
			Sha256:crate::Digest::Bytes::Fn(Bytes),
			Bytes:Bytes.len() as u64,
			Policy:String::new(),
		}
	}

	/// Digest UTF-8 text as a `File` row.
	pub fn From_Text(Path:&str, Text:&str) -> Self {
		Self::From_Bytes(Path, "File", Text.as_bytes())
	}

	/// Read and digest one file below `Root` as a `File` row.
	///
	/// # Errors
	///
	/// Returns a message naming `Relative` when the file cannot be read.
	pub fn From_File(Root:&Path, Relative:&str) -> Result<Self, String> {
		// Metadata-validated SHA-256 of the raw bytes (opt-in cache; identical
		// row whether the file was read or served from the digest memo).
		let (Sha256, Bytes) = crate::Derivation::Incremental::File_Digest_IO(
			&Root.join(Relative),
		)
		.map_err(|Why| format!("{Relative}: {Why}"))?;

		Ok(DigestRow {
			Path:Relative.to_string(),
			Kind:String::from("File"),
			Sha256,
			Bytes,
			Policy:String::new(),
		})
	}

	/// Mark a row with an output commit policy.
	pub fn With_Policy(mut self, Policy:&str) -> Self {
		self.Policy = Policy.to_string();

		self
	}

	/// Whether the row carries the digest shape its `Kind` requires.
	pub fn Is_Well_Formed(&self) -> bool {
		match self.Kind.as_str() {
			"Symbolic" | "Missing" => self.Sha256.is_empty(),

			_ => crate::Digest::Is_Canonical::Fn(&self.Sha256),
		}
	}
}

/// One keyed internal derivation stage.
#[derive(
	Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct Stage {
	/// Stage name (`ingest`, `knowledge`, `decide`, `services`, `plan`, ...).
	pub Name:String,

	/// Content-addressed stage key.
	pub Key:String,

	/// Lowercase SHA-256 hex of the stage output.
	pub Digest:String,
}

/// One recorded domain invariant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invariant {
	/// Stable invariant id.
	pub Id:String,

	/// Whether the invariant holds.
	pub Ok:bool,

	/// Human-readable detail.
	pub Detail:String,
}

/// One deterministic verification finding.
#[derive(
	Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct Problem {
	/// Stable problem code (`Schema`, `KeyMismatch`, `StaleInput`,
	/// `DriftedOutput`, `MissingOutput`, `InvariantFailed`, ...).
	pub Code:String,

	/// Repository-relative path or field name the problem names, or empty.
	pub Path:String,

	/// Human-readable detail with recorded and current values.
	pub Detail:String,

	/// Exact regeneration command for the owning certificate.
	pub Regen:String,
}

impl Problem {
	/// Build one problem row.
	pub fn New(
		Code:&str,
		Path:&str,
		Detail:impl Into<String>,
		Regen:&str,
	) -> Self {
		Problem {
			Code:Code.to_string(),
			Path:Path.to_string(),
			Detail:Detail.into(),
			Regen:Regen.to_string(),
		}
	}
}

fn Regen_Of(Certificate:&Certificate) -> &str {
	match Certificate.Regen.is_empty() {
		true => "Maintain Provenance",

		false => Certificate.Regen.as_str(),
	}
}

fn Check_Key(Value:&Key, Field:&str, Problems:&mut Vec<Problem>, Regen:&str) {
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
pub fn JSON(Certificate:&Certificate) -> Result<String, String> {
	let mut Text = serde_json::to_string_pretty(Certificate)
		.map_err(|Why| format!("certificate: {Why}"))?;

	Text.push('\n');

	Ok(Text)
}

/// Parse one canonical certificate document.
///
/// # Errors
///
/// Returns a message when the text is not a certificate JSON document.
pub fn Parse(Text:&str) -> Result<Certificate, String> {
	serde_json::from_str(Text).map_err(|Why| format!("certificate: {Why}"))
}

/// Read and parse one certificate file below `Root`.
///
/// # Errors
///
/// Returns a message naming `Relative` when it cannot be read or parsed.
pub fn Read(Root:&Path, Relative:&str) -> Result<Certificate, String> {
	let At = Root.join(Relative);

	let Text = std::fs::read_to_string(&At)
		.map_err(|Why| format!("{Relative}: {Why}"))?;

	Parse(&Text).map_err(|Why| format!("{Relative}: {Why}"))
}

fn Verify_Rows(
	Section:&str,
	Rows:&[DigestRow],
	Problems:&mut Vec<Problem>,
	Regen:&str,
) {
	let mut Seen:BTreeSet<&str> = BTreeSet::new();

	for Row in Rows {
		if Row.Path.is_empty() {
			Problems.push(Problem::New(
				"EmptyPath",
				Section,
				format!("{Section} has a row without a path"),
				Regen,
			));
		} else if !Seen.insert(Row.Path.as_str()) {
			Problems.push(Problem::New(
				"DuplicateRow",
				&Row.Path,
				format!("{Section} records `{}` more than once", Row.Path),
				Regen,
			));
		}

		if !Row.Is_Well_Formed() {
			Problems.push(Problem::New(
				"InvalidDigest",
				&Row.Path,
				format!(
					"{Section} `{}` has kind `{}` with digest `{}`",
					Row.Path, Row.Kind, Row.Sha256
				),
				Regen,
			));
		}

		if !Row.Policy.is_empty()
			&& !matches!(Row.Policy.as_str(), "CheckedIn" | "BuildOnly")
		{
			Problems.push(Problem::New(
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
	}
}

/// Structural verification of one canonical certificate; returns every
/// problem in deterministic order.
pub fn Verify(Certificate:&Certificate) -> Vec<Problem> {
	let Regen = Regen_Of(Certificate);

	let mut Problems:Vec<Problem> = Vec::new();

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
		if Each.Id.is_empty() {
			Problems.push(Problem::New(
				"InvariantId",
				"Invariants",
				String::from("invariant row has an empty id"),
				Regen,
			));
		}

		if !Each.Ok {
			Problems.push(Problem::New(
				"InvariantFailed",
				&Each.Id,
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

fn Read_Row(
	Root:&Path,
	Row:&DigestRow,
) -> Result<Option<(String, u64)>, String> {
	let At = Root.join(&Row.Path);

	// Metadata-validated SHA-256 of the raw file bytes (opt-in cache; the
	// digest is identical to reading and hashing the file every time).
	match crate::Derivation::Incremental::File_Digest_IO(&At) {
		Ok((Sha, Bytes)) => Ok(Some((Sha, Bytes))),

		Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => Ok(None),

		Err(Why) => Err(format!("{}: {Why}", Row.Path)),
	}
}

/// Recompute every recorded `File` digest below `Root` and report stale,
/// drifted or missing rows.
pub fn Fresh(Certificate:&Certificate, Root:&Path) -> Vec<Problem> {
	let Regen = Regen_Of(Certificate);

	let mut Problems:Vec<Problem> = Vec::new();

	for Row in &Certificate.Inputs {
		if Row.Kind != "File" {
			continue;
		}

		match Read_Row(Root, Row) {
			Ok(Some((Sha, Bytes))) => {
				if Sha != Row.Sha256 {
					Problems.push(Problem::New(
						"StaleInput",
						&Row.Path,
						format!(
							"input `{}`: recorded {} now {} ({} bytes)",
							Row.Path, Row.Sha256, Sha, Bytes
						),
						Regen,
					));
				}
			},

			Ok(None) => {
				Problems.push(Problem::New(
					"MissingInput",
					&Row.Path,
					format!("input `{}` is missing", Row.Path),
					Regen,
				))
			},

			Err(Why) => {
				Problems.push(Problem::New(
					"UnreadableInput",
					&Row.Path,
					Why,
					Regen,
				))
			},
		}
	}

	for Row in &Certificate.Outputs {
		let Build_Only = Row.Policy == "BuildOnly";

		match Row.Kind.as_str() {
			"File" => {
				match Read_Row(Root, Row) {
					Ok(Some((Sha, Bytes))) => {
						if Sha != Row.Sha256 {
							Problems.push(Problem::New(
								"DriftedOutput",
								&Row.Path,
								format!(
									"output `{}`: recorded {} now {} ({} \
									 bytes)",
									Row.Path, Row.Sha256, Sha, Bytes
								),
								Regen,
							));
						}
					},

					Ok(None) => {
						if !Build_Only {
							Problems.push(Problem::New(
								"MissingOutput",
								&Row.Path,
								format!(
									"output `{}` is missing (recorded {})",
									Row.Path, Row.Sha256
								),
								Regen,
							));
						}
					},

					Err(Why) => {
						Problems.push(Problem::New(
							"UnreadableOutput",
							&Row.Path,
							Why,
							Regen,
						))
					},
				}
			},

			"Missing" => {
				if !Build_Only {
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

	Problems.sort();

	Problems.dedup();

	Problems
}

/// Read, structurally verify and freshness-check one checked-in certificate.
///
/// # Errors
///
/// Returns a message when the certificate file is missing or malformed.
pub fn Verify_Artifact(
	Root:&Path,
	Relative:&str,
) -> Result<Vec<Problem>, String> {
	let Certificate = Read(Root, Relative)?;

	let mut Problems = Verify(&Certificate);

	Problems.extend(Fresh(&Certificate, Root));

	Problems.sort();

	Problems.dedup();

	Ok(Problems)
}

/// Copy the provenance fields from a parsed domain certificate onto the
/// engine certificate of the same derivation.
pub fn Attach(Target:&mut Certificate, Source:&Certificate) {
	Target.Generator = Source.Generator.clone();

	Target.Stages = Source.Stages.clone();

	Target.Inputs = Source.Inputs.clone();

	Target.Outputs = Source.Outputs.clone();

	Target.Invariants = Source.Invariants.clone();

	Target.Regen = Source.Regen.clone();

	Target.Policy = Source.Policy.clone();

	Target.Metadata = Source.Metadata.clone();
}
