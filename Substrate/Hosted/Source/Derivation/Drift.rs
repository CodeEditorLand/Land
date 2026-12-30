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
//!   convention (for example `Target/Knowledge.redb#<Section>` rows) pass
//!   their resolver through `Verify_With`.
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
	pub Expected:BTreeMap<String, String>,

	/// Rows currently stored in `Target/Knowledge.redb`.
	pub Actual:BTreeMap<String, String>,
}

impl RowSet {
	/// Start one empty row set declaration.
	pub fn New(Table:&str) -> Self {
		RowSet {
			Table:Table.to_string(),
			Expected:BTreeMap::new(),
			Actual:BTreeMap::new(),
		}
	}

	/// Declare the fresh expected rows.
	pub fn With_Expected(mut self, Rows:BTreeMap<String, String>) -> Self {
		self.Expected = Rows;

		self
	}

	/// Declare the rows currently read from the store.
	pub fn With_Actual(mut self, Rows:BTreeMap<String, String>) -> Self {
		self.Actual = Rows;

		self
	}

	/// Digest one row value through `Hosted::Digest::Bytes`.
	pub fn Digest_Of(Value:&str) -> String { Digest_Text(Value) }

	/// Digest one row map as sorted `Key NUL value-digest LF` rows.
	pub fn Digest(Rows:&BTreeMap<String, String>) -> String {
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

/// Compare fresh rendered artifacts with the bytes on disk.
pub fn Compare_Outputs(Artifacts:&[Artifact]) -> Vec<ArtifactState> {
	Artifacts
		.iter()
		.map(|Each| {
			let Fresh_Digest = Digest_Text(&Each.Text);

			match std::fs::read(&Each.Path) {
				Ok(Bytes) => {
					let Committed_Digest = Digest_Bytes(&Bytes);

					let State = match Bytes.as_slice() == Each.Text.as_bytes() {
						true => State::Fresh,

						false => {
							State::Stale {
								Committed:Bytes.len() as u64,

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
		})
		.collect()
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

	let mut Declared:BTreeSet<String> = BTreeSet::new();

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

	for Scope in Scopes {
		for Relative in Scope_Files(Root, Scope) {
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

	for Row in Inputs {
		match Row.Kind.as_str() {
			"Symbolic" => {},

			"Missing" => {
				let At = Root.join(Row_Path(Row));

				if At.exists() {
					Findings.push(Finding::New(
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

					None => match Digest_Row(Root, Row) {
						Ok(Some((SHA, Bytes))) => Some(Ok((SHA, Bytes))),

						Ok(None) => None,

						Err(Why) => Some(Err(Why)),
					},
				};

				match Current {
					None => {
						Findings.push(Finding::New(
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
							Findings.push(Finding::New(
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
						Findings.push(Finding::New(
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
	}

	Findings.sort();

	Findings.dedup();

	Findings
}

/// Compare declared redb row sets against the store rows: missing keys,
/// stale values and extra store keys.
pub fn Verify_Rows(Rows:&[RowSet], Regen:&str) -> Vec<Finding> {
	let mut Findings:Vec<Finding> = Vec::new();

	for Set in Rows {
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

/// Verify one full declaration: outputs and scopes, declared inputs, redb row
/// sets, derivation error findings and the committed certificate.
pub fn Verify(Declaration:&Declaration) -> Report {
	Verify_With(Declaration, |_, _| None)
}

/// `Verify` with a caller-supplied digest resolver for rows whose digest
/// convention is owned by the generator instead of `Hosted::Digest::Tree`
/// (for example `Target/Knowledge.redb#<Section>` certificate inputs); the
/// resolver is applied to declared input rows and the committed certificate.
pub fn Verify_With<F>(Declaration:&Declaration, Resolve:F) -> Report
where
	F: Fn(&DigestRow, &Path) -> Option<Result<(String, u64), String>> + Sync, {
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
		&Resolve,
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
		let mut Expected = BTreeMap::new();

		Expected.insert(String::from("Fresh"), String::from("a"));

		Expected.insert(String::from("Stale"), String::from("b"));

		Expected.insert(String::from("Missing"), String::from("c"));

		let mut Actual = BTreeMap::new();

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

		let Resolved = Verify_With(&Declaration, |Candidate:&DigestRow, _:&Path| {
			match Candidate.Path == Section {
				true => Some(Ok((SHA.clone(), Resolved_Bytes.len() as u64))),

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

		let Input_Only = Declaration::New(&Root, &Generator)
			.With_Inputs(vec![Row]);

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

		assert!(
			Resolved_Input.Is_Fresh(),

			"{:?}",

			Resolved_Input.Findings
		);

		let _ = std::fs::remove_dir_all(&Root);
	}
}

use std::{
	collections::{BTreeMap, BTreeSet},
	fmt,
	path::{Path, PathBuf},
};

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
