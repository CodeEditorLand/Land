//! # Hosted::FactSnapshot: the content-addressed manifest of a derived fact tree
//!
//! ## Contract
//!
//! - `Manifest` records one fact tree as `Tables` (file name → row count and
//!   lowercase SHA-256 of the exact file bytes), `Inputs` (root-relative input
//!   path → SHA-256) and `Upstream` (source root, commit, scanned/skipped
//!   coverage). It is written last, after every table, as the commit marker of
//!   a fact generation.
//! - `Manifest::Read(Dir)` parses `<Dir>/manifest.json`; a missing or malformed
//!   manifest is an `Err` naming the path.
//! - `Manifest::Write(Dir)` writes `<Dir>/manifest.json` through
//!   `Hosted::File::WriteChangedAtomic` (unique sibling temporary + rename,
//!   skipped when the existing bytes already match), so a reader never observes
//!   a half-written manifest and an unchanged manifest keeps its mtime for
//!   downstream content-addressed caches.
//! - `Check(Dir, Root, Sources)` is read-only and returns every freshness
//!   problem instead of stopping at the first: missing/invalid manifest, table
//!   digest drift or missing table, upstream commit drift, input digest drift,
//!   and per-row `SourceSHA256` drift against the current upstream source for
//!   the tables named in `Sources.Tables`.
//! - `MUST` compare digests over raw bytes; no line-ending or whitespace
//!   normalisation.
//! - `MUST NOT` write, rename or delete anything; verification is a pure read
//!   of the tree, the manifest, the inputs and the upstream source files.
//!
//! ## Limits
//!
//! - Multi-file replacement is atomic per file (rename) and all-or-nothing by
//!   protocol: the manifest is committed last and every table digest must match
//!   it, so a crash between table renames leaves a manifest mismatch that the
//!   next freshness check reports as stale and regenerates. It cannot make an
//!   arbitrary set of renames one filesystem transaction.
//! - The upstream commit check runs `git -C <Upstream.Root> rev-parse HEAD` and
//!   is skipped when `Upstream.Commit` is empty or git cannot answer; the
//!   per-row `SourceSHA256` check remains authoritative for row-bearing files.
//! - Source rows without `SourceSHA256` (declared rows) are not digest-checked;
//!   tables not named in `Sources.Tables` are covered by their table digest
//!   only. New upstream files that contribute no row to an existing table are
//!   caught by the commit check when committed, not by per-row hashes.
//! - `Check` does not validate the JSON schema of each table beyond "array of
//!   objects with optional string Module/SourceSHA256"; typed consumers own
//!   their own decode errors.

use std::{
	collections::{BTreeMap, HashMap},
	path::{Path, PathBuf},
	process::Command,
};

use serde::{Deserialize, Serialize};

/// Schema tag of a fact snapshot manifest.
pub const Schema:&str = "land.fact-snapshot/1";

/// File name of the manifest inside a fact tree.
pub const File_Name:&str = "manifest.json";

/// One table file recorded in a manifest.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {
	/// Number of rows the writer emitted (informational; the digest is the
	/// authority).
	#[serde(default)]
	pub Rows:usize,

	/// Lowercase SHA-256 of the exact file bytes.
	pub SHA256:String,
}

/// The upstream source a fact tree was derived from.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Upstream {
	/// Upstream root relative to the Land root (for example
	/// `Dependency/Microsoft/Dependency/Editor`).
	#[serde(default)]
	pub Root:String,

	/// Upstream git HEAD when known; empty when the source is not a checkout.
	#[serde(default)]
	pub Commit:String,

	/// Candidate files the scan read and parsed.
	#[serde(default)]
	pub Scanned:usize,

	/// Candidate files the scan skipped because the read or parse failed.
	#[serde(default)]
	pub Skipped:usize,
}

/// The content-addressed snapshot of one generated fact tree.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
	/// `Schema` tag.
	pub Schema:String,

	/// Generator name (for example `Rest Fact`).
	pub Generator:String,

	/// Generator version.
	pub Version:String,

	/// Upstream source identity.
	#[serde(default)]
	pub Upstream:Upstream,

	/// File name → row count and digest for every table the generator wrote.
	#[serde(default)]
	pub Tables:BTreeMap<String, Table>,

	/// Root-relative input path → SHA-256 for side-pass inputs outside the
	/// scanned source tree.
	#[serde(default)]
	pub Inputs:BTreeMap<String, String>,
}

/// One freshness finding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {
	/// Stable machine-readable code.
	pub Code:String,

	/// Human-readable detail naming the affected table, row or path.
	pub Detail:String,
}

impl Problem {
	/// Build one problem.
	pub fn New(Code:&str, Detail:impl Into<String>) -> Self {
		Problem { Code:Code.to_string(), Detail:Detail.into() }
	}
}

/// The result of a read-only freshness check.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Freshness {
	/// True exactly when no problem was found.
	pub Fresh:bool,

	/// Every problem found, in deterministic order.
	pub Problems:Vec<Problem>,

	/// The parsed manifest when it was readable.
	pub Manifest:Option<Manifest>,

	/// Table digests checked.
	pub Tables:usize,

	/// Source rows checked.
	pub Rows:usize,

	/// Distinct upstream files hashed.
	pub Files:usize,
}

/// How `Check` resolves and digests row-bearing upstream source files.
pub struct Sources<'a> {
	/// Fact table names whose rows carry `Module` + `SourceSHA256`.
	pub Tables:&'a [&'a str],

	/// Map a row `Module` (relative to the upstream source root) to a path.
	pub Resolve:&'a dyn Fn(&str) -> Option<PathBuf>,

	/// Digest one file's bytes; injectable so tests do not need a real source
	/// tree.
	pub Digest:&'a dyn Fn(&Path) -> Result<String, String>,
}

impl Manifest {
	/// Start an empty manifest for one generator.
	pub fn New(Generator:&str, Version:&str) -> Self {
		Manifest {
			Schema:Schema.to_string(),

			Generator:Generator.to_string(),

			Version:Version.to_string(),

			Upstream:Upstream::default(),

			Tables:BTreeMap::new(),

			Inputs:BTreeMap::new(),
		}
	}

	/// Record one table's bytes and row count.
	pub fn Add_Table(&mut self, Name:&str, Rows:usize, Bytes:&[u8]) {
		self.Tables.insert(
			Name.to_string(),
			Table { Rows, SHA256:crate::Digest::Bytes::Fn(Bytes) },
		);
	}

	/// Record one input's bytes under its root-relative path.
	pub fn Add_Input(&mut self, Relative:&str, Bytes:&[u8]) {
		self.Inputs
			.insert(Relative.to_string(), crate::Digest::Bytes::Fn(Bytes));
	}

	/// Parse `<Dir>/manifest.json`.
	///
	/// # Errors
	///
	/// Returns a message naming the manifest path when it is missing,
	/// unreadable or not a valid manifest.
	pub fn Read(Dir:&Path) -> Result<Manifest, String> {
		let Path = Dir.join(File_Name);

		let Text = std::fs::read_to_string(&Path).map_err(|Why| {
			format!(
				"fact manifest {}: {Why} (regenerate: run `Maintain Facts`, or \
				 `Rest.exe Fact` from Element/Rest)",
				Path.display()
			)
		})?;

		let Manifest:Manifest = serde_json::from_str(&Text).map_err(|Why| {
			format!("fact manifest {}: {Why}", Path.display())
		})?;

		if Manifest.Schema != Schema {
			return Err(format!(
				"fact manifest {}: schema `{}` is not `{Schema}`",
				Path.display(),
				Manifest.Schema
			));
		}

		Ok(Manifest)
	}

	/// Write `<Dir>/manifest.json` atomically (temporary sibling + rename)
	/// when its bytes differ from the existing manifest.
	///
	/// # Errors
	///
	/// Returns the write or serialisation error naming the manifest.
	pub fn Write(&self, Dir:&Path) -> Result<(), String> {
		let Text = serde_json::to_string_pretty(self)
			.map_err(|Why| format!("fact manifest: {Why}"))?;

		crate::File::WriteChangedAtomic::Fn(&Dir.join(File_Name), &Text)
			.map(|_Changed| ())
	}

	/// Check every recorded table against its recorded digest.
	pub fn Verify_Tables(&self, Dir:&Path) -> (Vec<Problem>, usize) {
		let mut Problems:Vec<Problem> = Vec::new();

		let mut Checked = 0usize;

		for (Name, Table) in &self.Tables {
			Checked += 1;

			let Path = Dir.join(Name);

			match crate::Derivation::Incremental::File_Digest_IO(&Path) {
				Ok((Actual, _)) => {
					if !Actual.eq_ignore_ascii_case(&Table.SHA256) {
						Problems.push(Problem::New(
							"table-digest",
							format!(
								"{Name}: manifest={} actual={Actual}",
								Table.SHA256
							),
						));
					}
				},

				Err(Why) => {
					Problems.push(Problem::New(
						"table-missing",
						format!("{Name}: {Why}"),
					))
				},
			}
		}

		(Problems, Checked)
	}

	/// Check every recorded side-pass input against its recorded digest.
	pub fn Verify_Inputs(&self, Root:&Path) -> Vec<Problem> {
		let mut Problems:Vec<Problem> = Vec::new();

		for (Relative, Recorded) in &self.Inputs {
			let Path = Root.join(Relative);

			match crate::Derivation::Incremental::File_Digest_IO(&Path) {
				Ok((Actual, _)) => {
					if !Actual.eq_ignore_ascii_case(Recorded) {
						Problems.push(Problem::New(
							"input-digest",
							format!(
								"{Relative}: manifest={Recorded} actual={Actual}"
							),
						));
					}
				},

				Err(Why) => {
					Problems.push(Problem::New(
						"input-missing",
						format!("{Relative}: {Why}"),
					))
				},
			}
		}

		Problems
	}

	/// Check the upstream commit recorded in the manifest against the current
	/// checkout, when both are known.
	pub fn Verify_Upstream(&self, Root:&Path) -> Vec<Problem> {
		let mut Problems:Vec<Problem> = Vec::new();

		if self.Upstream.Commit.is_empty() || self.Upstream.Root.is_empty() {
			return Problems;
		}

		let Upstream = Root.join(&self.Upstream.Root);

		match Command::new("git")
			.arg("-C")
			.arg(&Upstream)
			.args(["rev-parse", "HEAD"])
			.output()
		{
			Ok(Output) if Output.status.success() => {
				let Current =
					String::from_utf8_lossy(&Output.stdout).trim().to_string();

				if !Current.is_empty()
					&& !Current.eq_ignore_ascii_case(&self.Upstream.Commit)
				{
					Problems.push(Problem::New(
						"upstream-commit",
						format!(
							"{}: manifest={} current={Current}",
							self.Upstream.Root, self.Upstream.Commit
						),
					));
				}
			},

			// Not a checkout or git is unavailable: per-row source hashes stay
			// the authoritative check.
			_ => {},
		}

		Problems
	}

	/// Check every row's `SourceSHA256` in the named tables against the current
	/// upstream source file. Returns `(problems, rows_checked, files_hashed)`.
	pub fn Verify_Sources(
		&self,

		Dir:&Path,

		Sources:&Sources<'_>,
	) -> (Vec<Problem>, usize, usize) {
		let mut Problems:Vec<Problem> = Vec::new();

		let mut Rows_Checked = 0usize;

		let mut Cache:HashMap<String, Option<String>> = HashMap::new();

		for Name in Sources.Tables {
			let Path = Dir.join(format!("{Name}.json"));

			let Text = match std::fs::read_to_string(&Path) {
				Ok(Text) => Text,

				Err(Why) => {
					Problems.push(Problem::New(
						"source-table-missing",
						format!("{Name}.json: {Why}"),
					));

					continue;
				},
			};

			let Value:serde_json::Value = match serde_json::from_str(&Text) {
				Ok(Value) => Value,

				Err(Why) => {
					Problems.push(Problem::New(
						"source-table-invalid",
						format!("{Name}.json: {Why}"),
					));

					continue;
				},
			};

			let Rows = match Value.as_array() {
				Some(Rows) => Rows,

				None => {
					Problems.push(Problem::New(
						"source-table-invalid",
						format!("{Name}.json: top level is not an array"),
					));

					continue;
				},
			};

			if let Some(Table) = self.Tables.get(&format!("{Name}.json")) {
				if Table.Rows != Rows.len() {
					Problems.push(Problem::New(
						"table-rows",
						format!(
							"{Name}.json: manifest={} actual={}",
							Table.Rows,
							Rows.len()
						),
					));
				}
			}

			let mut Reported:std::collections::BTreeSet<String> =
				std::collections::BTreeSet::new();

			for Row in Rows {
				let Some(Recorded) =
					Row.get("SourceSHA256").and_then(|Each| Each.as_str())
				else {
					continue;
				};

				let Module = Row
					.get("Module")
					.and_then(|Each| Each.as_str())
					.unwrap_or("");

				Rows_Checked += 1;

				if Module.is_empty() {
					Problems.push(Problem::New(
						"source-module-missing",
						format!(
							"{Name}.json: a row with SourceSHA256 has no Module"
						),
					));

					continue;
				}

				let Digest = match Cache.get(Module) {
					Some(Value) => Value.clone(),

					None => {
						let Value = match (Sources.Resolve)(Module) {
							Some(Path) => {
								match (Sources.Digest)(&Path) {
									Ok(Text) => Some(Text.to_ascii_lowercase()),

									Err(_) => None,
								}
							},

							None => None,
						};

						Cache.insert(Module.to_string(), Value.clone());

						Value
					},
				};

				match Digest {
					None => {
						let Key = format!("missing:{Module}");

						if Reported.insert(Key) {
							Problems.push(Problem::New(
								"source-missing",
								format!("{Name}.json: {Module} is missing"),
							));
						}
					},

					Some(Actual) => {
						if !Actual.eq_ignore_ascii_case(Recorded) {
							let Key = format!("digest:{Module}");

							if Reported.insert(Key) {
								Problems.push(Problem::New(
									"source-digest",
									format!(
										"{Name}.json: {Module} recorded={Recorded} actual={Actual}"
									),
								));
							}
						}
					},
				}
			}
		}

		let Files = Cache.values().filter(|Each| Each.is_some()).count();

		(Problems, Rows_Checked, Files)
	}
}

/// Run the full read-only freshness check over one fact tree.
pub fn Check(Dir:&Path, Root:&Path, Sources:&Sources<'_>) -> Freshness {
	let mut Problems:Vec<Problem> = Vec::new();

	let Manifest = match Manifest::Read(Dir) {
		Ok(Manifest) => Manifest,

		Err(Why) => {
			Problems.push(Problem::New("manifest", Why));

			return Freshness {
				Fresh:false,

				Problems,

				Manifest:None,

				Tables:0,

				Rows:0,

				Files:0,
			};
		},
	};

	let (Table_Problems, Tables) = Manifest.Verify_Tables(Dir);

	Problems.extend(Table_Problems);

	Problems.extend(Manifest.Verify_Inputs(Root));

	Problems.extend(Manifest.Verify_Upstream(Root));

	let (Source_Problems, Rows, Files) = Manifest.Verify_Sources(Dir, Sources);

	Problems.extend(Source_Problems);

	let Fresh = Problems.is_empty();

	Freshness { Fresh, Problems, Manifest:Some(Manifest), Tables, Rows, Files }
}
