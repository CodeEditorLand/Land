//! # Hosted::FactSnapshot: the content-addressed manifest of a derived fact tree
//!
//! ## Contract
//!
//! - `Manifest` records one fact snapshot as `Tables` (file name → row count
//!   and lowercase SHA-256 of the exact file bytes), `Inputs` (root-relative
//!   input path → SHA-256) and `Upstream` (source root, commit, scanned/skipped
//!   coverage). The typed `Store::Upstream::FactSnapshot` row is the single
//!   stored form; this module owns the value type and its verification only,
//!   and reads/writes no JSON file.
//! - `Check_Manifest(&Manifest, Dir, Root, Sources)` is read-only and returns
//!   every freshness problem instead of stopping at the first: table digest
//!   drift or missing table, upstream commit drift, input digest drift, and
//!   per-row `SourceSHA256` drift against the current upstream source for the
//!   tables named in `Sources.Tables`.
//! - `Verify_Tables` and `Verify_Inputs` hash every recorded file concurrently
//!   on native targets through `Hosted::Execution::Rayon::Map` (wasm keeps the
//!   sequential loop) and report problems in BBTreeMap key order, identical to
//!   a sequential pass.
//! - `MUST` compare digests over raw bytes; no line-ending or whitespace
//!   normalisation. `Add_Table_File` and `Add_Input_File` stream one file's
//!   digest through `Hosted::Digest::Stream::Read` without loading it whole;
//!   `Verify_Sources` parses a table straight from a buffered file reader.
//! - `MUST NOT` write, rename or delete anything; verification is a pure read
//!   of the tree, the manifest, the inputs and the upstream source files.
//!
//! ## Limits
//!
//! - The caller owns the store read/write of the typed snapshot row; this
//!   module verifies the manifest value it is given.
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
	path::{Path, PathBuf},
	process::Command,
};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde::{Deserialize, Serialize};

/// Schema tag of a fact snapshot manifest.
pub const Schema: &str = "land.fact-snapshot/1";

/// One table file recorded in a manifest.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Table {

	/// Number of rows the writer emitted (informational; the digest is the
	/// authority).
	#[serde(default)]
	pub Rows: usize,

	/// Lowercase SHA-256 of the exact file bytes.
	pub SHA256: String,
}

/// The upstream source a fact tree was derived from.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Upstream {

	/// Upstream root relative to the Land root (for example
	/// `Dependency/Microsoft/Dependency/Editor`).
	#[serde(default)]
	pub Root: String,

	/// Upstream product version from `<root>/package.json`; empty when
	/// unknown.
	#[serde(default)]
	pub Version: String,

	/// Upstream git HEAD when known; empty when the source is not a checkout.
	#[serde(default)]
	pub Commit: String,

	/// SHA-256 tree digest of `<root>/src`; empty when unknown.
	#[serde(default)]
	pub Digest: String,

	/// Candidate files the scan read and parsed.
	#[serde(default)]
	pub Scanned: usize,

	/// Candidate files the scan skipped because the read or parse failed.
	#[serde(default)]
	pub Skipped: usize,
}

/// The content-addressed snapshot of one generated fact tree.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {

	/// `Schema` tag.
	pub Schema: String,

	/// Generator name (for example `Rest Fact`).
	pub Generator: String,

	/// Generator version.
	pub Version: String,

	/// Upstream source identity.
	#[serde(default)]
	pub Upstream: Upstream,

	/// File name → row count and digest for every table the generator wrote.
	#[serde(default)]
	pub Tables: BBTreeMap<String, Table>,

	/// Root-relative input path → SHA-256 for side-pass inputs outside the
	/// scanned source tree.
	#[serde(default)]
	pub Inputs: BBTreeMap<String, String>,
}

/// One freshness finding.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Problem {

	/// Stable machine-readable code.
	pub Code: String,

	/// Human-readable detail naming the affected table, row or path.
	pub Detail: String,
}

impl Problem {

	/// Build one problem.
	pub fn New(Code: &str, Detail: impl Into<String>) -> Self {
		Problem { Code: Code.to_string(), Detail: Detail.into() }
	}
}

/// The result of a read-only freshness check.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Freshness {

	/// True exactly when no problem was found.
	pub Fresh: bool,

	/// Every problem found, in deterministic order.
	pub Problems: Vec<Problem>,

	/// The parsed manifest when it was readable.
	pub Manifest: Option<Manifest>,

	/// Table digests checked.
	pub Tables: usize,

	/// Source rows checked.
	pub Rows: usize,

	/// Distinct upstream files hashed.
	pub Files: usize,
}

/// How `Check` resolves and digests row-bearing upstream source files.
pub struct Sources<'a> {

	/// Fact table names whose rows carry `Module` + `SourceSHA256`.
	pub Tables: &'a [&'a str],

	/// Map a row `Module` (relative to the upstream source root) to a path.
	pub Resolve: &'a dyn Fn(&str) -> Option<PathBuf>,

	/// Digest one file's bytes; injectable so tests do not need a real source
	/// tree.
	pub Digest: &'a dyn Fn(&Path) -> Result<String, String>,
}

impl Manifest {

	/// Start an empty manifest for one generator.
	pub fn New(Generator: &str, Version: &str) -> Self {
		Manifest {
			Schema: Schema.to_string(),

			Generator: Generator.to_string(),

			Version: Version.to_string(),

			Upstream: Upstream::default(),

			Tables: BBTreeMap::new(),

			Inputs: BBTreeMap::new(),
		}
	}

	/// Record one table's bytes and row count.
	pub fn Add_Table(&mut self, Name: &str, Rows: usize, Bytes: &[u8]) {
		self.Tables.insert(
			Name.to_string(),

			Table { Rows, SHA256: crate::Digest::Bytes::Fn(Bytes) },
		);
	}

	/// Record one table file's streaming digest and row count without loading
	/// the file into memory.
	///
	/// # Errors
	///
	/// Returns the underlying I/O error when the file cannot be opened or read.
	pub fn Add_Table_File(
		&mut self,

		Name: &str,

		Rows: usize,

		Path: &Path,
	) -> std::io::Result<()> {
		let (SHA256, _) = crate::Digest::Stream::Read(Path)?;

		self.Tables.insert(Name.to_string(), Table { Rows, SHA256 });

		Ok(())
	}

	/// Record one input's bytes under its root-relative path.
	pub fn Add_Input(&mut self, Relative: &str, Bytes: &[u8]) {
		self.Inputs
			.insert(Relative.to_string(), crate::Digest::Bytes::Fn(Bytes));
	}

	/// Record one input file's streaming digest under its root-relative path
	/// without loading the file into memory.
	///
	/// # Errors
	///
	/// Returns the underlying I/O error when the file cannot be opened or read.
	pub fn Add_Input_File(
		&mut self,

		Relative: &str,

		Path: &Path,
	) -> std::io::Result<()> {
		let (SHA256, _) = crate::Digest::Stream::Read(Path)?;

		self.Inputs.insert(Relative.to_string(), SHA256);

		Ok(())
	}

	/// Check every recorded table against its recorded digest.
	pub fn Verify_Tables(&self, Dir: &Path) -> (Vec<Problem>, usize) {
		let Check_Table = |Name: &String, Table: &Table| -> Option<Problem> {
			let Path = Dir.join(Name);

			match crate::Derivation::Incremental::File_Digest_IO(&Path) {
				Ok((Actual, _)) => {
					if Actual.eq_ignore_ascii_case(&Table.SHA256) {
						None
					} else {
						Some(Problem::New(
							"table-digest",

							format!(
								"{Name}: manifest={} actual={Actual}",

								Table.SHA256
							),
						))
					}
				},

				Err(Why) => {
					Some(Problem::New(
						"table-missing",

						format!("{Name}: {Why}"),
					))
				},
			}
		};

		let Entries: Vec<(&String, &Table)> =
			(&self.Tables).into_iter().collect();

		// Every table file is read and digested independently; native targets
		// hash them concurrently on the shared Hosted Rayon pool and the wasm
		// fallback keeps the sequential pass. Results are folded in BBTreeMap
		// key order so the problem order is identical to the sequential pass.
		#[cfg(not(target_family = "wasm"))]
		let Found: Vec<Option<Problem>> =
			crate::Execution::Rayon::Map(&Entries, |Each| {
				Check_Table(Each.0, Each.1)
			});

		#[cfg(target_family = "wasm")]
		let Found: Vec<Option<Problem>> =
			Entries.iter().map(|Each| Check_Table(Each.0, Each.1)).collect();

		let Problems: Vec<Problem> = Found.into_iter().flatten().collect();

		(Problems, self.Tables.len())
	}

	/// Check every recorded side-pass input against its recorded digest.
	pub fn Verify_Inputs(&self, Root: &Path) -> Vec<Problem> {
		let Check_Input =
			|Relative: &String, Recorded: &String| -> Option<Problem> {
				let Path = Root.join(Relative);

				match crate::Derivation::Incremental::File_Digest_IO(&Path) {
					Ok((Actual, _)) => {
						if Actual.eq_ignore_ascii_case(Recorded) {
							None
						} else {
							Some(Problem::New(
								"input-digest",

								format!(
									"{Relative}: manifest={Recorded} actual={Actual}"
								),
							))
						}
					},

					Err(Why) => {
						Some(Problem::New(
							"input-missing",

							format!("{Relative}: {Why}"),
						))
					},
				}
			};

		let Entries: Vec<(&String, &String)> =
			(&self.Inputs).into_iter().collect();

		// Every input file is read and digested independently; native targets
		// hash them concurrently on the shared Hosted Rayon pool and the wasm
		// fallback keeps the sequential pass. Results are folded in BBTreeMap
		// key order so the problem order is identical to the sequential pass.
		#[cfg(not(target_family = "wasm"))]
		let Found: Vec<Option<Problem>> =
			crate::Execution::Rayon::Map(&Entries, |Each| {
				Check_Input(Each.0, Each.1)
			});

		#[cfg(target_family = "wasm")]
		let Found: Vec<Option<Problem>> =
			Entries.iter().map(|Each| Check_Input(Each.0, Each.1)).collect();

		Found.into_iter().flatten().collect()
	}

	/// Check the upstream commit recorded in the manifest against the current
	/// checkout, when both are known.
	pub fn Verify_Upstream(&self, Root: &Path) -> Vec<Problem> {
		let mut Problems: Vec<Problem> = Vec::new();

		if self.Upstream.Root.is_empty() {
			return Problems;
		}

		let Upstream = Root.join(&self.Upstream.Root);

		if !self.Upstream.Commit.is_empty() {
			match Command::new("git")
				.arg("-C")
				.arg(&Upstream)
				.args(["rev-parse", "HEAD"])
				.output()

			{
				Ok(Output) if Output.status.success() => {
					let Current = String::from_utf8_lossy(&Output.stdout)
						.trim()
						.to_string();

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

				// Not a checkout or git is unavailable: per-row source hashes
				// stay the authoritative check.
				_ => {},
			}
		}

		if !self.Upstream.Version.is_empty() {
			let Package = Upstream.join("package.json");

			if let Ok(Text) = std::fs::read_to_string(&Package) {
				let Version = serde_json::from_str::<serde_json::Value>(&Text)
					.ok()
					.and_then(|Value| {
						Value
							.get("version")
							.and_then(|Each| Each.as_str())
							.map(str::to_string)
					})
					.unwrap_or_default();

				if !Version.is_empty()

					&& !Version.eq_ignore_ascii_case(&self.Upstream.Version)

				{
					Problems.push(Problem::New(
						"upstream-version",

						format!(
							"{}: manifest={} current={Version}",

							self.Upstream.Root, self.Upstream.Version
						),
					));
				}
			}
		}

		if !self.Upstream.Digest.is_empty() {
			match crate::Digest::Tree::Directory(&Upstream.join("src")) {
				Ok((Current, _Bytes)) => {
					if !Current.eq_ignore_ascii_case(&self.Upstream.Digest) {
						Problems.push(Problem::New(
							"upstream-digest",

							format!(
								"{}: manifest={} current={Current}",

								self.Upstream.Root, self.Upstream.Digest
							),
						));
					}
				},

				Err(_) => {
					Problems.push(Problem::New(
						"upstream-missing",

						format!("{}/src is missing", self.Upstream.Root),
					))
				},
			}
		}

		Problems
	}

	/// Check every row's `SourceSHA256` in the named tables against the current
	/// upstream source file. Returns `(problems, rows_checked, files_hashed)`.
	pub fn Verify_Sources(
		&self,

		Dir: &Path,

		Sources: &Sources<'_>,
	) -> (Vec<Problem>, usize, usize) {
		let mut Problems: Vec<Problem> = Vec::new();

		let mut Rows_Checked = 0usize;

		let mut Cache: BBTreeMap<String, Option<String>> = BBTreeMap::new();

		for Name in Sources.Tables {
			let Path = Dir.join(format!("{Name}.json"));

			let File = match std::fs::File::open(&Path) {
				Ok(File) => File,

				Err(Why) => {
					Problems.push(Problem::New(
						"source-table-missing",

						format!("{Name}.json: {Why}"),
					));

					continue;
				},
			};

			let Value: serde_json::Value =
				match serde_json::from_reader(std::io::BufReader::new(File)) {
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

			let mut Reported: BBTreeSet<String> = BBTreeSet::new();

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

/// Run the full read-only freshness check over one fact snapshot value.
pub fn Check_Manifest(
	Manifest: &Manifest,

	Dir: &Path,

	Root: &Path,

	Sources: &Sources<'_>,
) -> Freshness {

	let mut Problems: Vec<Problem> = Vec::new();

	if Manifest.Schema != Schema {
		Problems.push(Problem::New(
			"manifest",

			format!(
				"fact snapshot schema `{}` is not `{Schema}`",

				Manifest.Schema
			),
		));

		return Freshness {
			Fresh: false,

			Problems,

			Manifest: None,

			Tables: 0,

			Rows: 0,

			Files: 0,
		};
	}

	let (Table_Problems, Tables) = Manifest.Verify_Tables(Dir);

	Problems.extend(Table_Problems);

	Problems.extend(Manifest.Verify_Inputs(Root));

	Problems.extend(Manifest.Verify_Upstream(Root));

	let (Source_Problems, Rows, Files) = Manifest.Verify_Sources(Dir, Sources);

	Problems.extend(Source_Problems);

	let Fresh = Problems.is_empty();

	Freshness {
		Fresh,

		Problems,

		Manifest: Some((*Manifest).clone()),

		Tables,

		Rows,

		Files,
	}
}

#[cfg(test)]
mod Tests {
	use super::{Manifest, Upstream};

	#[test]
	fn Report_Upstream_Version_And_Digest_Drift() {
		let Root = std::env::temp_dir().join(format!(
			"land-hosted-fact-snapshot-upstream-{}",

			std::process::id()
		));

		let _ = std::fs::remove_dir_all(&Root);

		let Upstream_Dir = Root.join("Upstream");

		std::fs::create_dir_all(Upstream_Dir.join("src"))
			.expect("temp upstream");

		std::fs::write(
			Upstream_Dir.join("package.json"),

			"{\"version\":\"1.80.0\"}",
		)
		.expect("package.json");

		std::fs::write(Upstream_Dir.join("src/a.ts"), "export const A = 1;\n")
			.expect("src file");

		let (Digest, _Bytes) =
			crate::Digest::Tree::Directory(&Upstream_Dir.join("src"))
				.expect("src digest");

		let mut Snapshot = Manifest::New("Rest Fact", "1");

		Snapshot.Upstream = Upstream {
			Root: String::from("Upstream"),

			Version: String::from("1.80.0"),

			Commit: String::new(),

			Digest,

			Scanned: 0,

			Skipped: 0,
		};

		assert!(Snapshot.Verify_Upstream(&Root).is_empty());

		std::fs::write(
			Upstream_Dir.join("package.json"),

			"{\"version\":\"1.81.0\"}",
		)
		.expect("package.json update");

		std::fs::write(Upstream_Dir.join("src/a.ts"), "export const A = 2;\n")
			.expect("src update");

		let Problems = Snapshot.Verify_Upstream(&Root);

		assert!(Problems.iter().any(|Each| Each.Code == "upstream-version"));

		assert!(Problems.iter().any(|Each| Each.Code == "upstream-digest"));

		let _ = std::fs::remove_dir_all(&Root);
	}

	#[test]
	fn Stream_Table_And_Input_Files_Equivalently_To_In_Memory() {
		let Root = std::env::temp_dir()
			.join(format!("land-hosted-fact-snapshot-{}", std::process::id()));

		let _ = std::fs::remove_dir_all(&Root);

		std::fs::create_dir_all(&Root).expect("temp root");

		let File = Root.join("large.json");

		let Bytes: Vec<u8> =
			(0..200_000usize).map(|Index| ((Index * 19) % 251) as u8).collect();

		std::fs::write(&File, &Bytes).expect("large write");

		let mut Streamed = Manifest::New("Rest Fact", "1");

		Streamed
			.Add_Table_File("large.json", 3, &File)
			.expect("streamed table");

		Streamed.Add_Input_File("large.json", &File).expect("streamed input");

		let mut In_Memory = Manifest::New("Rest Fact", "1");

		In_Memory.Add_Table("large.json", 3, &Bytes);

		In_Memory.Add_Input("large.json", &Bytes);

		assert_eq!(Streamed.Tables, In_Memory.Tables);

		assert_eq!(Streamed.Inputs, In_Memory.Inputs);

		assert_eq!(
			Streamed.Tables["large.json"].SHA256,

			crate::Digest::Bytes::Fn(&Bytes)
		);

		let _ = std::fs::remove_dir_all(&Root);
	}
}
