//! # LibraryStore::Build::Freeze::Platform::Derivation: the shared-engine domain
//!
//! ## Contract
//!
//! - `PlatformFreeze` implements `Hosted::Derivation::Domain`:
//!   - `ID = "Store.Freeze.Platform"`, `VERSION = "1"`;
//!   - `Input { Root, Variant, Env }` carries the Land root, the freeze variant
//!     and the resolved build environment;
//!   - `Output` carries the target, the derived flags, the source path/digest
//!     and the label;
//!   - `Fingerprint` folds the variant, the sorted environment and the
//!     `platform.ts` bytes (or its absence);
//!   - `Derive` is pure; `Encode`/`Decode` persist the output as JSON;
//!   - `Artifacts` renders `.config/land/generated/platform-freeze/
//!     Certificate.json` as the canonical `Land.Certificate/1` document for
//!     `Machine::Emit`;
//!   - `Provenance` stamps the same canonical fields (`Generator`, `Regen`,
//!     `Policy`, `Inputs`, `Invariants`, `Metadata`) that the rendered
//!     certificate carries, so `Outcome.Certificate` and the artifact are one
//!     document. The former domain-only `Land.PlatformFreeze/1` shape is
//!     retired; its fields live in `Metadata`.
//! - `Compute(Input)` is the direct callable entry point; `Store::Build::
//!   Freeze::Rows` uses the same `Target`/`Values` functions, so the engine and
//!   the store consumer can never disagree.
//! - `MUST NOT` read any consumer file: `platform.ts` and the build environment
//!   are the only inputs.
//!
//! ## Limits
//!
//! - `Derive` reads `platform.ts` from `Input.Root`; a missing file is a
//!   supported fallback (the eleven host flags), not an error, so scratch
//!   stores still derive.
//! - The certificate is a projection of the engine's `Certificate`; the
//!   content-addressed keys and identity come from the shared Deriver.

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
use Hosted::Derivation::{
	Artifact,
	Context,
	Domain as DomainTrait,
	Error,
	Fingerprint,
};

/// Stable domain id.
pub const ID: &str = "Store.Freeze.Platform";

/// Semantic version of the derivation.
pub const VERSION: &str = "1";

/// Certificate schema tag (canonical `Land.Certificate/1`).
pub const SCHEMA: &str = Hosted::Certificate::Schema;

/// Certificate generator name.
pub const GENERATOR: &str = "Store.Build.Freeze.Platform";

/// Exact command that materializes the certificate artifact.
pub const REGEN: &str =
	"cargo run -q -p Maintain -- Derivations Emit --Only Store.Freeze.Platform";

/// Certificate path relative to the Land root.
pub const Artifact_Path: &str =
	".config/land/generated/platform-freeze/Certificate.json";

/// The shared provenance identity of this generator.
fn Provenance_Generator() -> Hosted::Provenance::Emit::Generator {
	Hosted::Provenance::Emit::Generator::New(GENERATOR, VERSION, ID, REGEN)
		.With_Policy("BuildOnly")
}

/// The typed input of one platform-freeze derivation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Input {
	/// The Land root the pinned `platform.ts` is read from.
	pub Root: PathBuf,

	/// The freeze variant key (usually `ProductFlavor`).
	pub Variant: String,

	/// The resolved build environment.
	pub Env: BBTreeMap<String, String>,
}

/// One frozen platform flag in the typed output.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flag {
	/// The `platform.ts` export name.
	pub Key: String,

	/// The frozen boolean value.
	pub Value: bool,

	/// The target label.
	pub Derivation: String,
}

/// The typed result of one platform-freeze derivation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Output {
	/// The freeze variant key.
	pub Variant: String,

	/// The resolved target axes.
	pub Target: super::Target::Target,

	/// The absolute source path when `platform.ts` was present.
	pub Source: Option<String>,

	/// SHA-256 of the source text when present.
	pub Source_Digest: Option<String>,

	/// The target label written on every row.
	pub Label: String,

	/// The derived flags in source order.
	pub Flags: Vec<Flag>,
}

/// Source provenance recorded in the certificate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source_Info {
	/// The pinned source path relative to the Land root.
	pub Path: String,

	/// SHA-256 of the source text when present.
	pub SHA256: Option<String>,

	/// Whether the source was present.
	pub Present: bool,
}

/// Flag counts recorded in the certificate `Metadata`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts {
	/// Total frozen flags.
	pub Flags: usize,

	/// Flags frozen `true`.
	pub True: usize,

	/// Flags frozen `false`.
	pub False: usize,
}

/// The `Hosted::Derivation` domain type for platform flags.
pub struct PlatformFreeze;

impl PlatformFreeze {
	/// The direct callable entry point: compute the flags and provenance.
	///
	/// # Errors
	///
	/// Returns the derivation error when a present `platform.ts` no longer
	/// exports a core flag.
	pub fn Compute(Input: &Input) -> Result<Output, String> {
		let Source_Path = Input.Root.join(super::Rows::SourcePath);

		let Text = match Input.Root.as_os_str().is_empty() {
			true => None,

			false => Hosted::Scan::File::Text(&Source_Path).ok(),
		};

		let Target = super::Target::Target::Fn(&Input.Env);

		let Label = Target.Label();

		let Flags =
			super::Values::Fn(Text.as_deref(), &Target, &Input.Variant)?;

		let Source_Digest = Text
			.as_ref()
			.map(|Each| Operational::Seal::Digest::Fn(&[Each.as_ref()]));

		let Source = match Text.is_some() {
			true => Some(Source_Path.to_string_lossy().to_string()),

			false => None,
		};

		Ok(Output {
			Variant: Input.Variant.clone(),

			Target,

			Source,

			Source_Digest,

			Label,

			Flags: Flags
				.into_iter()
				.map(|Each| {
					Flag {
						Key: Each.Key,

						Value: Each.Value,

						Derivation: Each.Derivation,
					}
				})
				.collect(),
		})
	}

	/// Fill the canonical `Land.Certificate/1` provenance fields from one
	/// output.
	///
	/// `Inputs` records the pinned `platform.ts` as a `File` row (or a
	/// `Missing` row when the source is absent); `Invariants` records the flag
	/// counts, the source/digest agreement and the domain digest; `Metadata`
	/// carries the former `Land.PlatformFreeze/1` fields (`Variant`, `Target`,
	/// `Source`, `Flags`, `Counts`, `Digest`). `Outputs` stays empty because
	/// the only emitted artifact is the certificate itself.
	pub fn Stamp(
		Output: &Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		use Hosted::Certificate::{DigestRow, Invariant};

		let Flags_Text =
			serde_json::to_string(&Output.Flags).unwrap_or_default();

		let Digest = Operational::Seal::Digest::Fn(&[
			Output.Variant.as_str(),
			Output.Label.as_str(),
			Flags_Text.as_str(),
		]);

		let True_Count = Output.Flags.iter().filter(|Each| Each.Value).count();

		let Counts = Counts {
			Flags: Output.Flags.len(),

			True: True_Count,

			False: Output.Flags.len() - True_Count,
		};

		let Source = Source_Info {
			Path: super::Rows::SourcePath.to_string(),

			SHA256: Output.Source_Digest.clone(),

			Present: Output.Source.is_some(),
		};

		// Build-time artifact: emitted per build target/variant by
		// `PlatformFreeze::Emit` (or `Maintain Derivations Emit --Only
		// Store.Freeze.Platform`), never a committed file.
		Hosted::Provenance::Emit::Attach(&Provenance_Generator(), Certificate);

		let Source_Row = |Digest: Option<(String, u64)>| {
			match Digest {
				Some((SHA256, Bytes)) => {
					DigestRow {
						Path: super::Rows::SourcePath.to_string(),

						Kind: String::from("File"),

						SHA256,

						Bytes,

						Policy: String::new(),
					}
				},

				None => {
					DigestRow {
						Path: super::Rows::SourcePath.to_string(),

						Kind: String::from("Missing"),

						SHA256: String::new(),

						Bytes: 0,

						Policy: String::new(),
					}
				},
			}
		};

		Certificate.Inputs =
			vec![Source_Row(Output.Source.as_ref().and_then(|At| {
				Hosted::Digest::Stream::Read(std::path::Path::new(At.as_str()))
					.ok()
			}))];

		Certificate.Invariants = vec![
			Invariant {
				ID: String::from("Flags"),

				Ok: Counts.Flags == Output.Flags.len()
					&& Counts.True + Counts.False == Counts.Flags,

				Detail: format!(
					"flags={} true={} false={}",
					Counts.Flags, Counts.True, Counts.False
				),
			},
			Invariant {
				ID: String::from("Source"),

				Ok: Output.Source.is_some() == Output.Source_Digest.is_some(),

				Detail: format!(
					"present={} source={}",
					Output.Source.is_some(),
					super::Rows::SourcePath
				),
			},
			Invariant {
				ID: String::from("Digest"),

				Ok: !Digest.is_empty(),

				Detail: Digest.clone(),
			},
		];

		let mut Metadata = BBTreeMap::new();

		Metadata.insert(
			String::from("Variant"),
			serde_json::Value::String(Output.Variant.clone()),
		);

		Metadata.insert(
			String::from("Target"),
			serde_json::to_value(&Output.Target)
				.unwrap_or(serde_json::Value::Null),
		);

		Metadata.insert(
			String::from("Source"),
			serde_json::to_value(&Source).unwrap_or(serde_json::Value::Null),
		);

		Metadata.insert(
			String::from("Flags"),
			serde_json::to_value(&Output.Flags)
				.unwrap_or(serde_json::Value::Null),
		);

		Metadata.insert(
			String::from("Counts"),
			serde_json::to_value(&Counts).unwrap_or(serde_json::Value::Null),
		);

		Metadata
			.insert(String::from("Digest"), serde_json::Value::String(Digest));

		Certificate.Metadata = Metadata;
	}

	/// Build the canonical `Land.Certificate/1` certificate for one output:
	/// engine identity (machine, domain, version, base key) plus `Stamp`.
	pub fn Certificate(
		Input: &Input,

		Output: &Output,
	) -> Hosted::Derivation::Certificate {
		let Key = Hosted::Derivation::Machine::New()
			.Key_Of::<Self>(Input)
			.unwrap_or_else(|_| Hosted::Derivation::Key(String::new()));

		let mut Certificate =
			Hosted::Provenance::Emit::Draft(&Provenance_Generator(), &Key, &[]);

		Self::Stamp(Output, &mut Certificate);

		Certificate
	}

	/// Render the canonical certificate document as deterministic pretty JSON.
	pub fn Render_Certificate(Input: &Input, Output: &Output) -> String {
		Hosted::Provenance::Emit::JSON(&Self::Certificate(Input, Output))
			.unwrap_or_default()
	}

	/// Derive through the shared machine and write the certificate artifact
	/// when its bytes differ (one-call emit for build scripts and gates).
	///
	/// # Errors
	///
	/// Returns the engine's derivation or emit error.
	pub fn Emit(
		Input: &Input,
	) -> Result<Hosted::Derivation::Emission<Output>, Error> {
		Hosted::Derivation::Machine::New().Emit::<Self>(Input)
	}
}

impl DomainTrait for PlatformFreeze {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = "Store.Freeze.Platform";

	const VERSION: &'static str = "1";

	fn Fingerprint(Input: &Input) -> Result<Fingerprint, Error> {
		let mut Fp = Fingerprint::New();

		Fp.Text(Self::ID);

		Fp.Text(Self::VERSION);

		Fp.Text(Input.Variant.as_str());

		for (Key, Value) in &Input.Env {
			Fp.Text(Key.as_str());

			Fp.Text(Value.as_str());
		}

		let Source_Path = Input.Root.join(super::Rows::SourcePath);

		match Input.Root.as_os_str().is_empty() {
			true => {
				Fp.Text("platform.ts/absent");
			},

			false => {
				match Hosted::Scan::File::Text(&Source_Path) {
					Ok(Text) => {
						Fp.Text("platform.ts");

						Fp.Text(Text.as_ref());
					},

					Err(_) => {
						Fp.Text("platform.ts/absent");
					},
				}
			},
		}

		Ok(Fp)
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		Self::Compute(Input).map_err(|Why| Error::Fn(Self::ID, Why))
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		let Value = serde_json::to_value(Output).ok()?;

		crate::Foundation::Metadata::Encode("Derivation", &Value).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		let Value = crate::Foundation::Metadata::Decode(Bytes).ok()?;

		serde_json::from_value::<Self::Output>(Value).ok()
	}

	fn Provenance(
		_Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		Self::Stamp(Output, Certificate);
	}

	fn Artifacts(Input: &Self::Input, Output: &Self::Output) -> Vec<Artifact> {
		vec![Artifact::New(
			Input.Root.join(Artifact_Path),
			Self::Render_Certificate(Input, Output),
		)]
	}
}
