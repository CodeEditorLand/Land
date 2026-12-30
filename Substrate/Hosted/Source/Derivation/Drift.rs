//! # Hosted::Derivation::Drift: declared-artifact freshness and drift verification
//!
//! ## Contract
//!
//! - One engine for every generator/gate freshness check. A producer declares
//!   its `Generator` identity, fresh rendered `Artifact` outputs, owned output
//!   `Scopes`, declared input `DigestRow`s and/or redb `RowSet`s in a
//!   `Declaration`; `Verify(&Declaration) -> Report` compares that declaration
//!   with what is on disk and in the store without writing anything.
//! - `Digest_Bytes`/`Digest_Text`/`Digest_Path`/`Digest_Row` delegate every
//!   digest to `Hosted::Digest` (`Bytes`, `Tree::File`, `Tree::Directory`,
//!   `Tree::Glob`); this module never implements a hash.
//! - `Kind` is the closed finding vocabulary: `StaleInput`, `MissingInput`,
//!   `ExtraInput`, `StaleOutput`, `MissingOutput`, `ExtraOutput`, `StaleRows`,
//!   `MissingRows`, `ExtraRows`, `FindingError`, `CertificateProblem`,
//!   `CertificateDrift`. `Finding { Kind, Subject, Detail, Regen }` is the one
//!   drift finding shape; every finding is error-severity and carries the exact
//!   regeneration command from the declaration's `Generator.Regen`.
//! - Output verification: a missing file is `MissingOutput`, differing bytes
//!   are `StaleOutput` with committed/fresh byte counts, and any file below a
//!   declared output `Scope` (a root-relative directory or glob) that the fresh
//!   derivation did not declare is `ExtraOutput`.
//! - Input verification: declared `DigestRow`s are re-digested through
//!   `Hosted::Digest::Tree`; missing/unreadable/changed rows report
//!   `MissingInput`/`StaleInput` and a recorded-missing row that now exists is
//!   `ExtraInput`. `Symbolic` rows are never compared.
//! - Row verification: a `RowSet` declares a redb table name, the expected
//!   fresh rows (`Key -> canonical row text`) and the actual rows read from
//!   `Target/Knowledge.redb`. Keys missing from the store are `MissingRows`,
//!   keys with a different `Hosted::Digest::Bytes` value digest are
//!   `StaleRows`, and store keys the fresh derivation does not produce are
//!   `ExtraRows`. `RowSet::Digest` is the sorted `Key NUL value-digest LF`
//!   digest of one row map.
//! - Certificate verification (`Verify_Certificate`): parse the committed
//!   `Land.Certificate/1` artifact, run `Hosted::Certificate::{Verify, Fresh,
//!   Verify_Authority}` and compare its canonical bytes rendered through the
//!   shared `Hosted::Provenance::Emit::JSON` owner with the fresh engine
//!   certificate. A mismatch is `CertificateDrift`; structural, freshness and
//!   authority problems are `CertificateProblem`. `Verify_Certificate_With`
//!   accepts a row resolver for generators whose digest convention is owned by
//!   the generator (for example KnowledgeDCE's composite `Glob` rows or
//!   `Target/Knowledge.redb#<Section>` inputs) and otherwise behaves
//!   identically.
//! - `Verify_With` threads the same row resolver through declared input rows
//!   and the committed certificate; `Verify` is `Verify_With` with the
//!   canonical tree resolver. Generators whose rows use a non-canonical digest
//!   convention (for example `Target/Knowledge.redb#<Section>` rows) pass their
//!   resolver through `Verify_With`.
//! - Cached certificate verification: `Certificate_Verification_Identity`
//!   folds the committed certificate content digest, the fresh emitted
//!   certificate digest, the current input/output Merkle section roots through
//!   `Hosted::Certificate::Current_Section_Root` and the authority/policy
//!   vocabulary; `Verify_Certificate_Cached` / `Verify_With_Cached` / `Verify_Cached`
//!   consult a caller-supplied `Certificate_Outcome_Cache` (the Maintain
//!   `Validate::Certificate` wrapper implements it over the one shared
//!   `Validate::Incremental` ledger), return no finding on a prior pass of the
//!   exact identity, and record only a zero-finding verification. The
//!   committed certificate is parsed through the shared persistent
//!   `Hosted::Scan::File::Parsed` cache and its content digest through the
//!   persistent stamp-validated file-digest owner, so an unchanged certificate
//!   needs no JSON parse or byte read across runs.
//! - `Machine::Check` and `Drift::Check_Artifacts` share `Compare_Outputs`, so
//!   engine checks and generator gates use the same byte comparison.
//! - `MUST NOT` write files, rows or certificates; gates stay read-only.
//!
//! ## Limits
//!
//! - Does not run semantic invariants or derive outputs: the owning domain
//!   still computes its typed value, invariants and error findings; pass those
//!   error findings through `Declaration::With_Findings` for uniform reporting.
//! - `Verify_Rows` compares caller-supplied expected/actual maps; reading
//!   `Target/Knowledge.redb` stays with `Store::Derived::Read` in the caller.
//! - `Certificate::Fresh` re-hashes `File`/`Directory`/`Glob`/`Section` rows;
//!   `Symbolic` rows are skipped by design.

/// One closed class of drift finding.
#[derive(
	Clone,
	Copy,
	Debug,
	PartialEq,
	Eq,
	PartialOrd,
	Ord,
	Hash,
	Serialize,
	Deserialize,
)]
pub enum Kind {
	StaleInput,
	MissingInput,
	ExtraInput,
	StaleOutput,
	MissingOutput,
	ExtraOutput,
	StaleRows,
	MissingRows,
	ExtraRows,
	FindingError,
	CertificateProblem,
	CertificateDrift,
}

impl Kind {
	/// Canonical spelling of the finding class.
	pub fn As_Str(&self) -> &'static str {
		match self {
			Kind::StaleInput => "StaleInput",

			Kind::MissingInput => "MissingInput",

			Kind::ExtraInput => "ExtraInput",

			Kind::StaleOutput => "StaleOutput",

			Kind::MissingOutput => "MissingOutput",

			Kind::ExtraOutput => "ExtraOutput",

			Kind::StaleRows => "StaleRows",

			Kind::MissingRows => "MissingRows",

			Kind::ExtraRows => "ExtraRows",

			Kind::FindingError => "FindingError",

			Kind::CertificateProblem => "CertificateProblem",

			Kind::CertificateDrift => "CertificateDrift",
		}
	}
}

impl fmt::Display for Kind {
	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(self.As_Str())
	}
}

/// One stale, missing, extra or invalid drift item. Every finding is
/// error-severity and fails the gate; warnings stay in the derivation's own
/// `Outcome.Findings` and are not drift findings.
#[derive(
	Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
pub struct Finding {
	/// Closed drift class.
	pub Kind:Kind,

	/// Repository-relative path, `Table#Key` row identity, certificate path or
	/// finding subject.
	pub Subject:String,

	/// Human-readable detail with recorded and current values and the exact
	/// regeneration command.
	pub Detail:String,

	/// Exact regeneration command for the owning generator.
	pub Regen:String,
}

impl Finding {
	/// Build one drift finding.
	pub fn New(
		Kind:Kind,

		Subject:impl Into<String>,

		Detail:impl Into<String>,

		Regen:&str,
	) -> Self {
		Finding {
			Kind,
			Subject:Subject.into(),
			Detail:Detail.into(),
			Regen:Regen.to_string(),
		}
	}
}

impl fmt::Display for Finding {
	fn fmt(&self, Formatter:&mut fmt::Formatter<'_>) -> fmt::Result {
		Formatter.write_str(&self.Detail)
	}
}

/// Freshness state of one declared artifact path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
	Fresh,

	Stale { Committed:u64, Fresh:u64 },

	Missing { Reason:String },

	Extra,
}

/// One artifact compared against the bytes on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactState {
	pub Path:PathBuf,

	pub State:State,

	/// `Hosted::Digest::Bytes` of the committed bytes; empty when missing.
	pub Committed_Digest:String,

	/// `Hosted::Digest::Bytes` of the fresh rendered text.
	pub Fresh_Digest:String,
}

/// One declared redb row set: row key -> canonical row text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RowSet {
	/// Logical table or row-set name (for example `DerivedFeatureGraph` or
	/// `DerivedKnowledgeDCEPlan`).
	pub Table:String,

	/// Fresh rows produced by the derivation.
	pub Expected:BBTreeMap<String, String>,

	/// Rows currently stored in `Target/Knowledge.redb`.
	pub Actual:BBTreeMap<String, String>,
}

impl RowSet {
	/// Start one empty row set declaration.
	pub fn New(Table:&str) -> Self {
		RowSet {
			Table:Table.to_string(),
			Expected:BBTreeMap::new(),
			Actual:BBTreeMap::new(),
		}
	}

	/// Declare the fresh expected rows.
	pub fn With_Expected(mut self, Rows:BBTreeMap<String, String>) -> Self {
		self.Expected = Rows;

		self
	}

	/// Declare the rows currently read from the store.
	pub fn With_Actual(mut self, Rows:BBTreeMap<String, String>) -> Self {
		self.Actual = Rows;

		self
	}

	/// Digest one row value through `Hosted::Digest::Bytes`.
	pub fn Digest_Of(Value:&str) -> String { Digest_Text(Value) }

	/// Digest one row map as sorted `Key NUL value-digest LF` rows.
	pub fn Digest(Rows:&BBTreeMap<String, String>) -> String {
		let mut Stream = String::new();

		for (Key, Value) in Rows {
			Stream.push_str(Key);

			Stream.push('\0');

			Stream.push_str(&Digest_Text(Value));

			Stream.push('\n');
		}

		Digest_Text(&Stream)
	}

	/// Digest of the expected fresh rows.
	pub fn Expected_Digest(&self) -> String { Self::Digest(&self.Expected) }

	/// Digest of the rows read from the store.
	pub fn Actual_Digest(&self) -> String { Self::Digest(&self.Actual) }
}

/// What one generator declares about its inputs, outputs, rows and certificate.
#[derive(Clone, Debug)]
pub struct Declaration {
	/// Land root every relative path resolves under.
	pub Root:PathBuf,

	/// Producer identity; `Regen` is the regeneration command on every finding
	/// and `Domain`/`ID` are the certificate authority.
	pub Generator:Generator,

	/// Noun used in artifact findings (for example `asset-table artifact`);
	/// empty means `artifact`.
	pub Label:String,

	/// Fresh rendered artifacts (absolute paths under `Root` + fresh text).
	pub Outputs:Vec<Artifact>,

	/// Root-relative output directories or globs owned by this generator;
	/// files under them that are not declared outputs are `ExtraOutput`.
	pub Scopes:Vec<String>,

	/// Declared input digest rows; re-digested through `Hosted::Digest::Tree`.
	pub Inputs:Vec<DigestRow>,

	/// Declared redb row sets compared with the store rows.
	pub Rows:Vec<RowSet>,

	/// Root-relative committed certificate path to verify structurally and
	/// against `Fresh_Certificate` through `Hosted::Provenance::Emit`.
	pub Certificate:Option<String>,

	/// Fresh engine certificate for the committed certificate comparison.
	pub Fresh_Certificate:Option<Certificate>,

	/// Error-severity findings of the derivation, folded into the report.
	pub Findings:Vec<DerivationFinding>,
}

impl Declaration {
	/// Start one declaration for `Generator` under `Root`.
	pub fn New(Root:&Path, Generator:&Generator) -> Self {
		Declaration {
			Root:Root.to_path_buf(),
			Generator:Generator.clone(),
			Label:String::new(),
			Outputs:Vec::new(),
			Scopes:Vec::new(),
			Inputs:Vec::new(),
			Rows:Vec::new(),
			Certificate:None,
			Fresh_Certificate:None,
			Findings:Vec::new(),
		}
	}

	/// Set the artifact noun used in findings.
	pub fn With_Label(mut self, Label:&str) -> Self {
		self.Label = Label.to_string();

		self
	}

	/// Declare the fresh rendered artifacts.
	pub fn With_Outputs(mut self, Outputs:Vec<Artifact>) -> Self {
		self.Outputs = Outputs;

		self
	}

	/// Declare owned output directories or globs for extra detection.
	pub fn With_Scopes(mut self, Scopes:&[&str]) -> Self {
		self.Scopes = Scopes.iter().map(|Each| (*Each).to_string()).collect();

		self
	}

	/// Declare input digest rows.
	pub fn With_Inputs(mut self, Inputs:Vec<DigestRow>) -> Self {
		self.Inputs = Inputs;

		self
	}

	/// Declare redb row sets.
	pub fn With_Rows(mut self, Rows:Vec<RowSet>) -> Self {
		self.Rows = Rows;

		self
	}

	/// Declare the root-relative committed certificate artifact.
	pub fn With_Certificate(mut self, Relative:&str) -> Self {
		self.Certificate = Some(Relative.to_string());

		self
	}

	/// Supply the fresh engine certificate for the certificate check.
	pub fn With_Fresh_Certificate(mut self, Fresh:Certificate) -> Self {
		self.Fresh_Certificate = Some(Fresh);

		self
	}

	/// Fold the derivation's error findings into the drift report.
	pub fn With_Findings(mut self, Findings:&[DerivationFinding]) -> Self {
		self.Findings = Findings.to_vec();

		self
	}
}

/// The result of one drift verification.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
	/// Every stale/missing/extra/certificate finding in deterministic order.
	pub Findings:Vec<Finding>,

	/// One state per declared output artifact.
	pub Artifacts:Vec<ArtifactState>,

	/// The declared redb row sets with their expected/actual digests.
	pub Rows:Vec<RowSet>,
}

impl Report {
	/// True when every declared item is fresh and valid.
	pub fn Is_Fresh(&self) -> bool { self.Findings.is_empty() }

	/// The detail text of every finding.
	pub fn Messages(&self) -> Vec<String> {
		self.Findings.iter().map(|Each| Each.Detail.clone()).collect()
	}

	/// Convert the report into the `Result<(), String>` gate convention.
	pub fn Into_Result(self) -> Result<(), String> {
		if self.Findings.is_empty() {
			return Ok(());
		}

		Err(self.Messages().join("; "))
	}
}

/// Lowercase SHA-256 of raw bytes through `Hosted::Digest::Bytes`.
pub fn Digest_Bytes(Bytes:&[u8]) -> String { crate::Digest::Bytes::Fn(Bytes) }

/// Lowercase SHA-256 of UTF-8 text through `Hosted::Digest::Bytes`.
pub fn Digest_Text(Text:&str) -> String { Digest_Bytes(Text.as_bytes()) }

/// SHA-256 and byte length of one file through `Hosted::Digest::Tree::File`.
///
/// # Errors
///
/// Returns the `Hosted::Digest::Tree` message when the file cannot be read.
pub fn Digest_Path(Path:&Path) -> Result<(String, u64), String> {
	crate::Digest::Tree::File(Path)
}

/// Recompute one declared digest row below `Root` through `Hosted::Digest`.
/// Returns `Ok(None)` when the row's path is missing, `Ok(Some((SHA, Bytes)))`
/// when it is present, and `Err(message)` when it is unreadable.
///
/// # Errors
///
/// Returns a message naming the unreadable path.
pub fn Digest_Row(
	Root:&Path,

	Row:&DigestRow,
) -> Result<Option<(String, u64)>, String> {
	match Row.Kind.as_str() {
		"Symbolic" => Ok(None),

		"Missing" => Ok(None),

		"File" | "Section" => {
			let At = Root.join(Row_Path(Row));

			if !At.exists() {
				return Ok(None);
			}

			crate::Digest::Tree::File(&At).map(Some)
		},

		"Directory" => {
			let At = Root.join(&Row.Path);

			if !At.is_dir() {
				return Ok(None);
			}

			crate::Digest::Tree::Directory(&At).map(Some)
		},

		"Glob" => {
			match crate::Digest::Tree::Glob(Root, &Row.Path)? {
				(SHA, Bytes) if SHA.is_empty() => Ok(None),

				Value => Ok(Some(Value)),
			}
		},

		_ => Ok(None),
	}
}

fn Row_Path(Row:&DigestRow) -> &str {
	if Row.Kind == "Section" {
		Row.Path
			.split_once('#')
			.map(|(Path, _)| Path)
			.unwrap_or(Row.Path.as_str())
	} else {
		Row.Path.as_str()
	}
}

fn Normalize(Text:&str) -> String { Text.replace('\\', "/") }

fn Relative_Path(Root:&Path, Path:&Path) -> Option<String> {
	let Relative = Path.strip_prefix(Root).ok()?;

	let Parts:Vec<String> = Relative
		.components()
		.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
		.collect();

	Some(Parts.join("/"))
}

fn Display_Path(Root:&Path, Path:&Path) -> String {
	match Relative_Path(Root, Path) {
		Some(Relative) => Relative,

		None => Normalize(&Path.display().to_string()),
	}
}

fn Collect_Files(At:&Path, Out:&mut Vec<PathBuf>) {
	let Entries = match std::fs::read_dir(At) {
		Ok(Entries) => Entries,

		Err(_) => return,
	};

	let mut Paths:Vec<PathBuf> = Entries
		.filter_map(|Each| Each.ok().map(|Entry| Entry.path()))
		.collect();

	Paths.sort();

	for Path in Paths {
		let Meta = match std::fs::symlink_metadata(&Path) {
			Ok(Meta) => Meta,

			Err(_) => continue,
		};

		if Meta.file_type().is_symlink() {
			continue;
		}

		if Meta.is_dir() {
			Collect_Files(&Path, Out);
		} else if Meta.is_file() {
			Out.push(Path);
		}
	}
}

fn Scope_Files(Root:&Path, Scope:&str) -> Vec<String> {
	let Has_Glob =
		Scope.contains('*') || Scope.contains('?') || Scope.contains('[');

	if !Has_Glob {
		let Base = Root.join(Scope);

		if !Base.is_dir() {
			return Vec::new();
		}

		let mut Files:Vec<PathBuf> = Vec::new();

		Collect_Files(&Base, &mut Files);

		let mut Out:Vec<String> =
			Files.iter().filter_map(|Path| Relative_Path(Root, Path)).collect();

		Out.sort();

		return Out;
	}

	let Glob = match globset::Glob::new(Scope) {
		Ok(Glob) => Glob,

		Err(_) => return Vec::new(),
	};

	let Matcher = Glob.compile_matcher();

	let Prefix = Scope.split(['*', '?', '[']).next().unwrap_or("");

	let Base_Relative = match Prefix.rfind('/') {
		Some(At) => &Prefix[..At],

		None => "",
	};

	let Base = match Base_Relative.is_empty() {
		true => Root.to_path_buf(),

		false => Root.join(Base_Relative),
	};

	if !Base.is_dir() {
		return Vec::new();
	}

	let mut Files:Vec<PathBuf> = Vec::new();

	Collect_Files(&Base, &mut Files);

	let mut Out:Vec<String> = Files
		.iter()
		.filter_map(|Path| Relative_Path(Root, Path))
		.filter(|Relative| Matcher.is_match(Relative.as_str()))
		.collect();

	Out.sort();

	Out
}

/// Compare one fresh rendered artifact with the bytes on disk.
fn Compare_One(Each:&Artifact) -> ArtifactState {
	let Fresh_Digest = Digest_Text(&Each.Text);

	match crate::Digest::Stream::Read(&Each.Path) {
		Ok((Committed_Digest, Committed_Bytes)) => {
			let State = match crate::File::Same::Fn(
				&Each.Path,
				Each.Text.as_bytes(),
			) {
				true => State::Fresh,

				false => {
					State::Stale {
						Committed:Committed_Bytes,

						Fresh:Each.Text.len() as u64,
					}
				},
			};

			ArtifactState {
				Path:Each.Path.clone(),
				State,
				Committed_Digest,
				Fresh_Digest,
			}
		},

		Err(Why) => {
			ArtifactState {
				Path:Each.Path.clone(),

				State:State::Missing { Reason:Why.to_string() },

				Committed_Digest:String::new(),

				Fresh_Digest,
			}
		},
	}
}

/// Compare fresh rendered artifacts with the bytes on disk.
pub fn Compare_Outputs(Artifacts:&[Artifact]) -> Vec<ArtifactState> {
	#[cfg(not(target_family = "wasm"))]
	{
		return crate::Execution::Rayon::Map(Artifacts, Compare_One);
	}

	#[cfg(target_family = "wasm")]
	{
		Artifacts.iter().map(Compare_One).collect()
	}
}

/// `Machine::Check` projection: one `Emitted` row per artifact with
/// `Changed: true` when the file is missing or stale.
pub fn Check_Artifacts(Artifacts:&[Artifact]) -> Vec<Emitted> {
	Compare_Outputs(Artifacts)
		.into_iter()
		.map(|Each| {
			Emitted { Path:Each.Path, Changed:Each.State != State::Fresh }
		})
		.collect()
}

/// Compare already-read committed text with fresh text: `None` when equal,
/// `Some(Finding)` (`Kind::StaleOutput`) when the committed bytes are stale.
/// Callers that hold committed text instead of a path (for example a producer
/// check that receives the committed artifact from its caller) use this one
/// comparison instead of spelling their own stale message.
pub fn Verify_Text(
	Subject:&str,

	Committed:&str,

	Fresh:&str,

	Regen:&str,
) -> Option<Finding> {
	if Committed == Fresh {
		return None;
	}

	Some(Finding::New(
		Kind::StaleOutput,
		Subject,
		format!(
			"artifact {Subject} is stale ({} committed bytes, {} fresh \
			 bytes); regenerate with: {Regen}",
			Committed.len(),
			Fresh.len()
		),
		Regen,
	))
}

fn Artifact_Label<'a>(Declaration:&'a Declaration) -> &'a str {
	match Declaration.Label.is_empty() {
		true => "artifact",

		false => Declaration.Label.as_str(),
	}
}

/// Verify only declared outputs and owned scopes.
pub fn Verify_Outputs(
	Root:&Path,

	Outputs:&[Artifact],

	Scopes:&[String],

	Label:&str,

	Regen:&str,
) -> Vec<Finding> {
	let mut Findings:Vec<Finding> = Vec::new();

	let mut Declared:BBTreeSet<String> = BBTreeSet::new();

	for Each in Outputs {
		Declared.insert(Normalize(&Display_Path(Root, &Each.Path)));
	}

	let Label = match Label.is_empty() {
		true => "artifact",

		false => Label,
	};

	for Each in Compare_Outputs(Outputs) {
		let Display = Display_Path(Root, &Each.Path);

		match &Each.State {
			State::Fresh => {},

			State::Missing { Reason } => {
				Findings.push(Finding::New(
					Kind::MissingOutput,
					Display.clone(),
					format!(
						"{Label} {Display} is missing ({Reason}); regenerate \
					 with: {Regen}"
					),
					Regen,
				))
			},

			State::Stale { Committed, Fresh } => {
				Findings.push(Finding::New(
					Kind::StaleOutput,
					Display.clone(),
					format!(
						"{Label} {Display} is stale ({Committed} committed \
						 bytes, {Fresh} fresh bytes); regenerate with: \
						 {Regen}"
					),
					Regen,
				))
			},

			State::Extra => {},
		}
	}

	// Each owned scope's file walk is independent; walk the scopes
	// concurrently and fold in scope order below.
	#[cfg(not(target_family = "wasm"))]
	let Scope_Files_By_Scope:Vec<Vec<String>> =
		crate::Execution::Rayon::Map(Scopes, |Scope| Scope_Files(Root, Scope));

	#[cfg(target_family = "wasm")]
	let Scope_Files_By_Scope:Vec<Vec<String>> =
		Scopes.iter().map(|Scope| Scope_Files(Root, Scope)).collect();

	for Files in Scope_Files_By_Scope {
		for Relative in Files {
			if !Declared.contains(&Normalize(&Relative)) {
				Findings.push(Finding::New(
					Kind::ExtraOutput,
					Relative.clone(),
					format!(
						"{Label} {Relative} is not declared by the fresh \
						 derivation; regenerate with: {Regen} or remove it"
					),
					Regen,
				));
			}
		}
	}

	Findings.sort();

	Findings.dedup();

	Findings
}

/// Re-digest declared input rows through `Hosted::Digest::Tree` and report
/// missing, unreadable, changed and unexpectedly present inputs.
pub fn Verify_Inputs(
	Root:&Path,

	Inputs:&[DigestRow],

	Regen:&str,
) -> Vec<Finding> {
	Verify_Inputs_With(Root, Inputs, Regen, |_, _| None)
}

/// `Verify_Inputs` with a caller-supplied digest resolver for rows whose
/// digest convention is owned by the generator instead of
/// `Hosted::Digest::Tree`; it has the same shape as
/// `Verify_Certificate_With`.
pub fn Verify_Inputs_With<F>(
	Root:&Path,

	Inputs:&[DigestRow],

	Regen:&str,

	Resolve:F,
) -> Vec<Finding>
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {
	let mut Findings:Vec<Finding> = Vec::new();

	// Each row's digest verification reads only its own declared input, so the
	// rows verify concurrently and fold below; findings are sorted and
	// deduplicated after the fold.
	let Check_Row = |Row:&DigestRow| -> Vec<Finding> {
		let mut Local:Vec<Finding> = Vec::new();

		match Row.Kind.as_str() {
			"Symbolic" => {},

			"Missing" => {
				let At = Root.join(Row_Path(Row));

				if At.exists() {
					Local.push(Finding::New(
						Kind::ExtraInput,
						Row.Path.clone(),
						format!(
							"input `{}` was recorded missing but now exists; \
							 regenerate with: {Regen}",
							Row.Path
						),
						Regen,
					));
				}
			},

			"File" | "Section" | "Directory" | "Glob" => {
				let Current = match Resolve(Row, Root) {
					Some(Value) => Some(Value),

					None => {
						match Digest_Row(Root, Row) {
							Ok(Some((SHA, Bytes))) => Some(Ok((SHA, Bytes))),

							Ok(None) => None,

							Err(Why) => Some(Err(Why)),
						}
					},
				};

				match Current {
					None => {
						Local.push(Finding::New(
							Kind::MissingInput,
							Row.Path.clone(),
							format!(
								"input `{}` is missing; regenerate with: {Regen}",
								Row.Path
							),
							Regen,
						))
					},

					Some(Ok((SHA, Bytes))) => {
						let Same = SHA == Row.SHA256
							&& (Row.Bytes == 0 || Row.Bytes == Bytes);

						if !Same {
							Local.push(Finding::New(
								Kind::StaleInput,
								Row.Path.clone(),
								format!(
									"input `{}`: recorded {} ({} bytes) now \
									 {} ({} bytes); regenerate with: {Regen}",
									Row.Path, Row.SHA256, Row.Bytes, SHA, Bytes
								),
								Regen,
							));
						}
					},

					Some(Err(Why)) => {
						Local.push(Finding::New(
							Kind::StaleInput,
							Row.Path.clone(),
							format!(
								"input `{}` is unreadable: {Why}; regenerate \
							 with: {Regen}",
								Row.Path
							),
							Regen,
						))
					},
				}
			},

			_ => {},
		}


		Local
	};

	#[cfg(not(target_family = "wasm"))]
	let Per_Row:Vec<Vec<Finding>> =
		crate::Execution::Rayon::Map(Inputs, |Row| Check_Row(Row));

	#[cfg(target_family = "wasm")]
	let Per_Row:Vec<Vec<Finding>> =
		Inputs.iter().map(|Row| Check_Row(Row)).collect();

	for Local in Per_Row {
		Findings.extend(Local);
	}

	Findings.sort();

	Findings.dedup();

	Findings
}

/// Compare one declared redb row set against the store rows.
fn Verify_Row_Set(Set:&RowSet, Regen:&str) -> Vec<Finding> {
	let mut Findings:Vec<Finding> = Vec::new();

	for (Key, Expected) in &Set.Expected {
		let Expected_Digest = Digest_Text(Expected);

		let Subject = format!("{}#{}", Set.Table, Key);

		match Set.Actual.get(Key) {
			None => {
				Findings.push(Finding::New(
					Kind::MissingRows,
					Subject,
					format!(
						"row `{Key}` in `{}` is missing from \
						 Target/Knowledge.redb; regenerate with: {Regen}",
						Set.Table
					),
					Regen,
				))
			},

			Some(Actual) => {
				let Actual_Digest = Digest_Text(Actual);

				if Actual_Digest != Expected_Digest {
					Findings.push(Finding::New(
						Kind::StaleRows,
						Subject,
						format!(
							"row `{Key}` in `{}` is stale: recorded {} \
							 now {}; regenerate with: {Regen}",
							Set.Table, Expected_Digest, Actual_Digest
						),
						Regen,
					));
				}
			},
		}
	}

	for Key in Set.Actual.keys() {
		if !Set.Expected.contains_key(Key) {
			Findings.push(Finding::New(
				Kind::ExtraRows,
				format!("{}#{}", Set.Table, Key),
				format!(
					"row `{Key}` in `{}` is not produced by the fresh \
					 derivation; regenerate with: {Regen}",
					Set.Table
				),
				Regen,
			));
		}
	}

	Findings
}

/// Compare declared redb row sets against the store rows: missing keys,
/// stale values and extra store keys.
pub fn Verify_Rows(Rows:&[RowSet], Regen:&str) -> Vec<Finding> {
	// Each row set's expected/actual digest comparison is independent; compare
	// sets concurrently on the shared Hosted Rayon pool (wasm sequential) and
	// fold below before the existing deterministic sort/dedup.
	#[cfg(not(target_family = "wasm"))]
	let Per_Set:Vec<Vec<Finding>> =
		crate::Execution::Rayon::Map(Rows, |Set| Verify_Row_Set(Set, Regen));

	#[cfg(target_family = "wasm")]
	let Per_Set:Vec<Vec<Finding>> =
		Rows.iter().map(|Set| Verify_Row_Set(Set, Regen)).collect();

	let mut Findings:Vec<Finding> = Vec::new();

	for Local in Per_Set {
		Findings.extend(Local);
	}

	Findings.sort();

	Findings.dedup();

	Findings
}

/// Verify one committed certificate artifact: structural `Verify`, digest
/// `Fresh`, generator/domain `Verify_Authority`, and canonical-byte equality
/// with `Fresh` rendered through `Hosted::Provenance::Emit::JSON`.
pub fn Verify_Certificate(
	Root:&Path,

	Relative:&str,

	Fresh:&Certificate,

	Generator:&Generator,
) -> Vec<Finding> {
	Verify_Certificate_With(Root, Relative, Fresh, Generator, |_, _| None)
}

/// `Verify_Certificate` with a caller-supplied digest resolver for rows whose
/// digest convention is owned by the generator instead of
/// `Hosted::Digest::Tree`; it has the same shape as
/// `Hosted::Certificate::Fresh_With`.
pub fn Verify_Certificate_With<F>(
	Root:&Path,

	Relative:&str,

	Fresh:&Certificate,

	Generator:&Generator,

	Resolve:F,
) -> Vec<Finding>
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {
	let Regen = Generator.Regen.as_str();

	let mut Findings:Vec<Finding> = Vec::new();

	let Committed = match crate::Certificate::Read(Root, Relative) {
		Ok(Committed) => Committed,

		Err(Why) => {
			Findings.push(Finding::New(
				Kind::CertificateProblem,
				Relative,
				format!(
					"certificate {Relative} cannot be read: {Why}; \
					 regenerate with: {Regen}"
				),
				Regen,
			));

			return Findings;
		},
	};

	let Push = |Findings:&mut Vec<Finding>, Problem:Problem| {
		let Subject = match Problem.Path.is_empty() {
			true => Relative.to_string(),

			false => Problem.Path.clone(),
		};

		Findings.push(Finding::New(
			Kind::CertificateProblem,
			Subject,
			format!(
				"certificate {Relative}: {}: {}; regenerate with: {Regen}",
				Problem.Code, Problem.Detail
			),
			Regen,
		));
	};

	for Problem in crate::Certificate::Verify(&Committed) {
		Push(&mut Findings, Problem);
	}

	for Problem in crate::Certificate::Fresh_With(&Committed, Root, Resolve) {
		Push(&mut Findings, Problem);
	}

	let Authority = Authority::New(&Generator.Domain, &Generator.ID);

	for Problem in crate::Certificate::Verify_Authority(&Committed, &Authority)
	{
		Push(&mut Findings, Problem);
	}

	let Expected = crate::Provenance::Emit::JSON(Fresh);

	let Actual = crate::Provenance::Emit::JSON(&Committed);

	match (Actual, Expected) {
		(Ok(Actual), Ok(Expected)) => {
			if Actual != Expected {
				Findings.push(Finding::New(
					Kind::CertificateDrift,
					Relative,
					format!(
						"certificate {Relative} differs from the fresh \
						 engine certificate rendered by \
						 Hosted::Provenance::Emit; regenerate with: {Regen}"
					),
					Regen,
				));
			}
		},

		(Err(Why), _) | (_, Err(Why)) => {
			Findings.push(Finding::New(
				Kind::CertificateProblem,
				Relative,
				format!(
					"certificate {Relative} cannot be rendered through \
					 Hosted::Provenance::Emit: {Why}; regenerate with: \
					 {Regen}"
				),
				Regen,
			));
		},
	}

	Findings.sort();

	Findings.dedup();

	Findings
}

/// Caller-supplied pass-outcome cache for one certificate verification.
///
/// The shared verification ledger (`Validate::Incremental` in Maintain)
/// implements this trait; Hosted never owns a second cache.
pub trait Certificate_Outcome_Cache {
	/// Whether a prior passing verification exists for `Identity`.
	fn Probe(&self, Identity:&str) -> bool;

	/// Record one passing verification for `Identity`.
	fn Record(&self, Identity:&str);
}

fn Persistent_File_Digest(Root:&Path, At:&Path) -> Option<(String, u64)> {
	if crate::Cache::Enabled::Fn() {
		let Policy = crate::Derivation::Incremental::Policy::With_Root(
			crate::Cache::Layout::Resolve(Root, crate::Cache::Layout::Kind::Scan),
		);

		crate::Derivation::Incremental::File_Digest_With(&Policy, At).ok()
	} else {
		crate::Scan::File::Digest(At).ok()
	}
}

/// Semantic identity of one certificate verification: committed certificate
/// content, the fresh certificate's canonical emitted bytes, the current
/// input/output section roots through
/// `Hosted::Certificate::Current_Section_Root` and the authority/policy
/// vocabulary. `None` when the committed certificate cannot be read/parsed or
/// the fresh certificate cannot be emitted, so those failures always run
/// uncached.
pub fn Certificate_Verification_Identity<F>(
	Root:&Path,

	Relative:&str,

	Fresh:&Certificate,

	Generator:&Generator,

	Resolve:&F,
) -> Option<String>
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync,
{
	let At = Root.join(Relative);

	// Cross-run content digest through the persistent stamp-validated
	// file-digest owner rooted at the shared scan-cache family directory.
	let (Content, _) = Persistent_File_Digest(Root, &At)?;

	// Cross-run parsed certificate through the shared persistent scan cache:
	// an unchanged certificate stamp returns the parsed rows without reading
	// or parsing the JSON again.
	let Parsed = crate::Scan::File::Parsed::<Option<crate::Derivation::Certificate>>(
		"provenance.certificate",
		&At,
		|Text| crate::Certificate::Parse(Text).ok(),
	)
	.ok()?;

	let Committed = Parsed.as_ref().clone()?;

	let Fresh_Text = crate::Provenance::Emit::JSON(Fresh).ok()?;

	let Fresh_Digest = Digest_Text(&Fresh_Text);

	let Inputs =
		crate::Certificate::Current_Section_Root(Root, &Committed.Inputs, Resolve);

	let Outputs = crate::Certificate::Current_Section_Root(
		Root,

		&Committed.Outputs,

		Resolve,
	);

	let Parts:Vec<&str> = vec![
		"land.certificate-verification/1",
		crate::Certificate::Schema,
		crate::Derivation::MachineVersion,
		crate::Certificate::Digest_Algorithm,
		Relative,
		Content.as_str(),
		Fresh_Digest.as_str(),
		Inputs.as_str(),
		Outputs.as_str(),
		Generator.Domain.as_str(),
		Generator.ID.as_str(),
		Generator.Version.as_str(),
		Generator.Schema.as_str(),
		Generator.Regen.as_str(),
		Generator.Policy.as_str(),
	];

	Some(crate::Stage::Digest_Parts(&Parts))
}

/// `Verify_Certificate_With` with one caller-supplied pass-outcome cache: a
/// hit returns no finding (the prior pass on the exact same identity proved
/// readability, structure, freshness, authority and canonical equality); a
/// miss runs the existing verifier and records only a zero-finding result.
pub fn Verify_Certificate_Cached<F, C>(
	Root:&Path,

	Relative:&str,

	Fresh:&Certificate,

	Generator:&Generator,

	Resolve:F,

	Cache:&C,
) -> Vec<Finding>
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync,
	C: Certificate_Outcome_Cache + ?Sized,
{
	match Certificate_Verification_Identity(
		Root, Relative, Fresh, Generator, &Resolve,
	) {
		Some(Identity) if Cache.Probe(&Identity) => Vec::new(),

		Some(Identity) => {
			let Findings = Verify_Certificate_With(
				Root, Relative, Fresh, Generator, Resolve,
			);

			if Findings.is_empty() {
				Cache.Record(&Identity);
			}

			Findings
		},

		None => {
			Verify_Certificate_With(Root, Relative, Fresh, Generator, Resolve)
		},
	}
}

/// Verify one full declaration: outputs and scopes, declared inputs, redb row
/// sets, derivation error findings and the committed certificate.
pub fn Verify(Declaration:&Declaration) -> Report {
	Verify_With(Declaration, |_, _| None)
}

/// Verify every non-certificate part of one declaration into `Findings`.
fn Verify_Pre_Certificate<F>(
	Declaration:&Declaration,

	Resolve:&F,
) -> Vec<Finding>
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync,
{
	let Regen = Declaration.Generator.Regen.as_str();

	let Label = Artifact_Label(Declaration);

	let mut Findings:Vec<Finding> = Vec::new();

	Findings.extend(Verify_Outputs(
		&Declaration.Root,

		&Declaration.Outputs,

		&Declaration.Scopes,

		Label,

		Regen,
	));

	Findings.extend(Verify_Inputs_With(
		&Declaration.Root,

		&Declaration.Inputs,

		Regen,

		Resolve,
	));

	Findings.extend(Verify_Rows(&Declaration.Rows, Regen));

	for Each in &Declaration.Findings {
		if Each.Severity == Severity::Error {
			Findings.push(Finding::New(
				Kind::FindingError,

				Each.Subject.clone().unwrap_or_default(),

				format!(
					"{Label} finding {}: {}; regenerate with: {Regen}",
					Each.Code, Each.Message
				),

				Regen,
			));
		}
	}

	Findings
}

/// `Verify` with a caller-supplied digest resolver for rows whose digest
/// convention is owned by the generator instead of `Hosted::Digest::Tree`
/// (for example `Target/Knowledge.redb#<Section>` certificate inputs); the
/// resolver is applied to declared input rows and the committed certificate.
pub fn Verify_With<F>(Declaration:&Declaration, Resolve:F) -> Report
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {
	let mut Findings = Verify_Pre_Certificate(Declaration, &Resolve);

	if let (Some(Relative), Some(Fresh)) =
		(&Declaration.Certificate, &Declaration.Fresh_Certificate)
	{
		Findings.extend(Verify_Certificate_With(
			&Declaration.Root,
			Relative,
			Fresh,
			&Declaration.Generator,
			&Resolve,
		));
	}

	Findings.sort();

	Findings.dedup();

	Report {
		Findings,
		Artifacts:Compare_Outputs(&Declaration.Outputs),
		Rows:Declaration.Rows.clone(),
	}
}

/// `Verify_With` with one caller-supplied pass-outcome cache for the
/// certificate check; outputs, inputs, rows and derivation findings keep the
/// existing uncached verification.
pub fn Verify_With_Cached<F, C>(
	Declaration:&Declaration,

	Resolve:F,

	Cache:&C,
) -> Report
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync,
	C: Certificate_Outcome_Cache + ?Sized,
{
	let mut Findings = Verify_Pre_Certificate(Declaration, &Resolve);

	if let (Some(Relative), Some(Fresh)) =
		(&Declaration.Certificate, &Declaration.Fresh_Certificate)
	{
		Findings.extend(Verify_Certificate_Cached(
			&Declaration.Root,
			Relative,
			Fresh,
			&Declaration.Generator,
			&Resolve,
			Cache,
		));
	}

	Findings.sort();

	Findings.dedup();

	Report {
		Findings,
		Artifacts:Compare_Outputs(&Declaration.Outputs),
		Rows:Declaration.Rows.clone(),
	}
}

/// `Verify` with one caller-supplied pass-outcome cache for the certificate
/// check and the canonical tree resolver.
pub fn Verify_Cached<C>(Declaration:&Declaration, Cache:&C) -> Report
where
	C: Certificate_Outcome_Cache + ?Sized,
{
	Verify_With_Cached(Declaration, |_, _| None, Cache)
}

#[cfg(test)]
mod Test {
	use super::*;

	fn Scratch(Name:&str) -> PathBuf {
		let Root = std::env::temp_dir()
			.join(format!("hosted-drift-{}-{Name}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("create scratch root");

		Root
	}

	fn Sample() -> Generator {
		Generator::New(
			"Maintain Test",
			"test/1",
			"Maintain.Test",
			"Maintain Test",
		)
	}

	#[test]
	fn Digest_Delegates_To_Hosted_Digest() {
		assert_eq!(Digest_Text("abc"), crate::Digest::Bytes::Fn(b"abc"));

		assert_eq!(
			Digest_Bytes(b"abc"),
			"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
		);
	}

	#[test]
	fn Verify_Reports_Fresh_Stale_Missing_And_Extra_Outputs() {
		let Root = Scratch("outputs");

		let Directory = Root.join("Generated");

		std::fs::create_dir_all(&Directory).expect("create generated");

		let Fresh_Path = Directory.join("Fresh.txt");

		std::fs::write(&Fresh_Path, "fresh\n").expect("write fresh");

		let Stale_Path = Directory.join("Stale.txt");

		std::fs::write(&Stale_Path, "old\n").expect("write stale");

		let Missing_Path = Directory.join("Missing.txt");

		std::fs::write(Directory.join("Extra.txt"), "extra\n")
			.expect("write extra");

		let Outputs = vec![
			Artifact::New(&Fresh_Path, "fresh\n"),
			Artifact::New(&Stale_Path, "new\n"),
			Artifact::New(&Missing_Path, "missing\n"),
		];

		let Generator = Sample();

		let Report = Verify(
			&Declaration::New(&Root, &Generator)
				.With_Outputs(Outputs)
				.With_Scopes(&["Generated"]),
		);

		let Kinds:Vec<Kind> =
			Report.Findings.iter().map(|Each| Each.Kind).collect();

		assert!(Kinds.contains(&Kind::StaleOutput));

		assert!(Kinds.contains(&Kind::MissingOutput));

		assert!(Kinds.contains(&Kind::ExtraOutput));

		assert_eq!(
			Report
				.Findings
				.iter()
				.filter(|Each| Each.Kind == Kind::StaleOutput)
				.count(),
			1
		);

		let Fresh_State = Report
			.Artifacts
			.iter()
			.find(|Each| Each.Path == Fresh_Path)
			.map(|Each| &Each.State);

		assert_eq!(Fresh_State, Some(&State::Fresh));

		assert!(
			Report.Findings.iter().all(|Each| Each.Regen == "Maintain Test")
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[test]
	fn Verify_Reports_Stale_Missing_And_Extra_Rows() {
		let mut Expected = BBTreeMap::new();

		Expected.insert(String::from("Fresh"), String::from("a"));

		Expected.insert(String::from("Stale"), String::from("b"));

		Expected.insert(String::from("Missing"), String::from("c"));

		let mut Actual = BBTreeMap::new();

		Actual.insert(String::from("Fresh"), String::from("a"));

		Actual.insert(String::from("Stale"), String::from("changed"));

		Actual.insert(String::from("Extra"), String::from("d"));

		let Set = RowSet::New("DerivedTest")
			.With_Expected(Expected)
			.With_Actual(Actual);

		assert_ne!(Set.Expected_Digest(), Set.Actual_Digest());

		let Findings = Verify_Rows(&[Set], "Maintain Test");

		let Kinds:Vec<Kind> = Findings.iter().map(|Each| Each.Kind).collect();

		assert!(Kinds.contains(&Kind::StaleRows));

		assert!(Kinds.contains(&Kind::MissingRows));

		assert!(Kinds.contains(&Kind::ExtraRows));

		assert!(Findings.iter().all(|Each| Each.Regen == "Maintain Test"));
	}

	#[test]
	fn Verify_Reports_Stale_And_Missing_Inputs() {
		let Root = Scratch("inputs");

		std::fs::write(Root.join("Input.txt"), "one\n").expect("write input");

		let Recorded =
			DigestRow::From_File(&Root, "Input.txt").expect("digest input");

		let Fresh = Verify_Inputs(&Root, &[Recorded.clone()], "Maintain Test");

		assert!(Fresh.is_empty(), "{Fresh:?}");

		std::fs::write(Root.join("Input.txt"), "two\n").expect("change input");

		let Stale = Verify_Inputs(&Root, &[Recorded], "Maintain Test");

		assert_eq!(Stale.len(), 1);

		assert_eq!(Stale[0].Kind, Kind::StaleInput);

		let Missing = DigestRow {
			Path:String::from("Absent.txt"),

			Kind:String::from("File"),

			SHA256:Digest_Text("x"),

			Bytes:1,

			Policy:String::new(),
		};

		let Gone = Verify_Inputs(&Root, &[Missing], "Maintain Test");

		assert_eq!(Gone.len(), 1);

		assert_eq!(Gone[0].Kind, Kind::MissingInput);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[test]
	fn Verify_Certificate_Accepts_Fresh_Emit_And_Reports_Drift() {
		let Root = Scratch("certificate");

		let Generator = Sample();

		let Key = crate::Derivation::Key::Of(&[b"hosted-drift-test"]);

		let mut Certificate =
			crate::Provenance::Emit::Draft(&Generator, &Key, &[]);

		let Output_Path = Root.join("Out.txt");

		std::fs::write(&Output_Path, "out\n").expect("write output");

		Certificate.Outputs = vec![
			DigestRow::From_Text("Out.txt", "out\n").With_Policy("CheckedIn"),
		];

		Certificate.Invariants = vec![crate::Certificate::Invariant {
			ID:String::from("ok"),

			Ok:true,

			Detail:String::from("ok"),
		}];

		let Text = crate::Provenance::Emit::JSON(&Certificate)
			.expect("render certificate");

		let Relative = "Certificate.json";

		std::fs::write(Root.join(Relative), &Text).expect("write certificate");

		let Fresh =
			Verify_Certificate(&Root, Relative, &Certificate, &Generator);

		assert!(Fresh.is_empty(), "{Fresh:?}");

		let mut Other = Certificate.clone();

		Other
			.Metadata
			.insert(String::from("Changed"), serde_json::Value::Bool(true));

		let Drifted_Fresh =
			Verify_Certificate(&Root, Relative, &Other, &Generator);

		assert!(
			Drifted_Fresh
				.iter()
				.any(|Each| Each.Kind == Kind::CertificateDrift),
			"{Drifted_Fresh:?}"
		);

		std::fs::write(&Output_Path, "drifted\n").expect("drift output");

		let Drifted =
			Verify_Certificate(&Root, Relative, &Certificate, &Generator);

		assert!(
			Drifted.iter().any(|Each| Each.Kind == Kind::CertificateProblem),
			"{Drifted:?}"
		);

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[test]
	fn Verify_With_Resolves_Section_Certificate_And_Input_Rows() {
		let Root = Scratch("resolver");

		let Generator = Sample();

		let Key = crate::Derivation::Key::Of(&[b"hosted-drift-resolver-test"]);

		let Section = String::from("Target/Knowledge.redb#commands");

		let Resolved_Bytes = b"resolved-section-bytes";

		let SHA = Digest_Bytes(Resolved_Bytes);

		let Row = DigestRow {
			Path:Section.clone(),

			Kind:String::from("File"),

			SHA256:SHA.clone(),

			Bytes:0,

			Policy:String::new(),
		};

		let mut Certificate =
			crate::Provenance::Emit::Draft(&Generator, &Key, &[]);

		Certificate.Inputs = vec![Row.clone()];

		Certificate.Invariants = vec![crate::Certificate::Invariant {
			ID:String::from("ok"),

			Ok:true,

			Detail:String::from("ok"),
		}];

		let Text = crate::Provenance::Emit::JSON(&Certificate)
			.expect("render certificate");

		let Relative = "Certificate.json";

		std::fs::write(Root.join(Relative), &Text).expect("write certificate");

		let Declaration = Declaration::New(&Root, &Generator)
			.With_Certificate(Relative)
			.With_Fresh_Certificate(Certificate.clone());

		let Canonical = Verify(&Declaration);

		assert!(
			Canonical.Findings.iter().any(|Each| {
				Each.Kind == Kind::CertificateProblem
					&& Each.Detail.contains("MissingInput")
			}),
			"without a resolver a section row is a missing file: {:?}",
			Canonical.Findings
		);

		let Resolved =
			Verify_With(&Declaration, |Candidate:&DigestRow, _:&Path| {
				match Candidate.Path == Section {
					true => {
						Some(Ok((SHA.clone(), Resolved_Bytes.len() as u64)))
					},

					false => None,
				}
			});

		assert!(Resolved.Is_Fresh(), "{:?}", Resolved.Findings);

		let Wrong = Verify_With(&Declaration, |_, _| {
			Some(Ok((Digest_Text("wrong"), 5)))
		});

		assert!(
			Wrong.Findings.iter().any(|Each| {
				Each.Kind == Kind::CertificateProblem
					&& Each.Detail.contains("StaleInput")
			}),
			"{:?}",
			Wrong.Findings
		);

		let Unreadable = Verify_With(&Declaration, |_, _| {
			Some(Err(String::from("contribution fact is absent")))
		});

		assert!(
			Unreadable.Findings.iter().any(|Each| {
				Each.Kind == Kind::CertificateProblem
					&& Each.Detail.contains("UnreadableInput")
					&& Each.Detail.contains("contribution fact is absent")
			}),
			"{:?}",
			Unreadable.Findings
		);

		let Input_Only =
			Declaration::New(&Root, &Generator).With_Inputs(vec![Row]);

		let Canonical_Input = Verify(&Input_Only);

		assert!(
			Canonical_Input
				.Findings
				.iter()
				.any(|Each| Each.Kind == Kind::MissingInput),
			"{:?}",
			Canonical_Input.Findings
		);

		let Resolved_Input =
			Verify_With(&Input_Only, |Candidate:&DigestRow, _:&Path| {
				match Candidate.Path == Section {
					true => {
						Some(Ok((SHA.clone(), Resolved_Bytes.len() as u64)))
					},

					false => None,
				}
			});

		assert!(Resolved_Input.Is_Fresh(), "{:?}", Resolved_Input.Findings);

		let _ = std::fs::remove_dir_all(&Root);
	}

	struct Memory_Cache {
		Passes:std::sync::Mutex<Vec<String>>,
	}

	impl Memory_Cache {
		fn New() -> Self {
			Memory_Cache { Passes:std::sync::Mutex::new(Vec::new()) }
		}

		fn Count(&self) -> usize {
			self.Passes.lock().expect("cache lock").len()
		}
	}

	impl Certificate_Outcome_Cache for Memory_Cache {
		fn Probe(&self, Identity:&str) -> bool {
			self.Passes
				.lock()
				.expect("cache lock")
				.iter()
				.any(|Each| Each == Identity)
		}

		fn Record(&self, Identity:&str) {
			self.Passes
				.lock()
				.expect("cache lock")
				.push(Identity.to_string());
		}
	}

	#[test]
	fn CachedCertificateVerificationReusesPassAndNeverRecordsFailure() {
		let Root = Scratch("cached-certificate");

		std::fs::write(Root.join("Input.txt"), "one\n").expect("write input");

		let Row = DigestRow::From_File(&Root, "Input.txt").expect("input row");

		let Input_Key = crate::Derivation::Key::Of(&[b"drift-cache-test".as_slice()]);

		let Key = crate::Derivation::Machine::Fold_Key(&Input_Key, &[]);

		let Fresh = Certificate {
			Schema:crate::Certificate::Schema.to_string(),

			Machine:crate::Derivation::MachineVersion.to_string(),

			Domain:String::from("Maintain.Test"),

			Generator:String::from("Maintain Test"),

			Version:String::from("test/1"),

			Input:Input_Key,

			Key,

			Dependencies:Vec::new(),

			Stages:Vec::new(),

			Inputs:vec![Row],

			Outputs:Vec::new(),

			Findings:Vec::new(),

			Invariants:Vec::new(),

			Regen:String::from("Maintain Test"),

			Policy:String::from("CheckedIn"),

			Metadata:Default::default(),
		};

		let Text = crate::Certificate::JSON(&Fresh).expect("render certificate");

		std::fs::write(Root.join("Cert.json"), &Text).expect("write certificate");

		let Generator =
			Generator::New("Maintain Test", "test/1", "Maintain.Test", "Maintain Test");

		let Resolve = |_:&DigestRow, _:&Path| -> Option<
			Result<(String, u64), String>,
		> { None };

		let Cache = Memory_Cache::New();

		let Check = || {
			Verify_Certificate_Cached(
				&Root,
				"Cert.json",
				&Fresh,
				&Generator,
				Resolve,
				&Cache,
			)
		};

		assert!(Check().is_empty());

		assert_eq!(Cache.Count(), 1);

		assert!(Check().is_empty());

		assert_eq!(Cache.Count(), 1);

		// A changed input row misses and never records a failing outcome.
		std::fs::write(Root.join("Input.txt"), "changed\n").expect("change input");

		assert!(!Check().is_empty());

		assert_eq!(Cache.Count(), 1);

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use std::{
	fmt,
	path::{Path, PathBuf},
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use serde::{Deserialize, Serialize};

use crate::{
	Certificate::{Authority, DigestRow, Problem},
	Derivation::{
		Artifact,
		Certificate,
		Emitted,
		Finding as DerivationFinding,
		Severity,
	},
	Provenance::Emit::Generator,
};
