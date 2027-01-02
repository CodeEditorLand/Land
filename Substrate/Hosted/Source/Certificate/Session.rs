//! # Hosted::Certificate::Session: one run's memoized certificate/declared digest session
//!
//! ## Contract
//!
//! - `Struct<'a, R: Resolver>`: one read-only session over `Root` with one
//!   owning `Resolver`. `New(Root, Resolver)` binds the shared `Hosted::Scan`
//!   persistent cache to `Root` and chooses the opt-in persistent file-digest
//!   policy rooted at the shared `Cache::Layout::Kind::Scan` family directory
//!   when `Hosted::Cache::Enabled::Fn` is on.
//! - Memo maps: declared inputs (by cleaned path), declared outputs (by declared
//!   string), files (by lossy full path), directories, globs, sections (by
//!   selector) and certificate rows, each computed at most once per session and
//!   shared across the bounded parallel verification pools (`Sync`). Maps
//!   persist nothing, so a changed byte is always observed by the next session.
//! - `File_Digest`: memoized file digest through the persistent policy
//!   (`Derivation::Incremental::File_Digest_With`) when bound, otherwise the
//!   canonical `Hosted::Digest::Tree::File`; `Directory_Digest`/`Glob_Digest`
//!   memoize `Digest::Tree::{Directory, Glob}`.
//! - `Section_Digest(Selector)`: memoized section digest answered by
//!   `Resolver::Resolve` on one synthetic `Section` row.
//! - `Certificate_Row(Certificate, Row)`: memoized owning-generator resolver for
//!   one certificate row: composite `Glob` rows owned by the resolver resolve
//!   through `Resolver::Resolve_Row`; non-composite globs, existing files,
//!   directories and sections resolve through the session maps; every other row
//!   returns `None` so `Fresh`'s canonical verifier handles it.
//! - `Certificate_Row_State(Certificate, Row, Error_Digest)`: classify one
//!   certificate row for Merkle state rows: the resolver/memo answer first,
//!   then missing/unreadable/empty/recorded errors under the caller's
//!   `Row_State::Error_Digest` convention; `Section_Rows` builds the canonical
//!   `<Kind>\u{1f}<State>` rows for the caller's Merkle fold.
//! - `Declared_Input`/`Declared_Output(Vocabulary, Declared)`: memoized
//!   `Declared::{Input, Output}` row construction over this session as the
//!   declared-row `Source`.
//! - `Fresh_With_Session(Certificate)`: `Fresh::With_Session` over this
//!   session's root; `Session_Resolver(Session)` is the `Resolver` view that
//!   routes every certificate row through `Certificate_Row`.
//! - `MUST` stay `Sync` for the parallel verification pools and `MUST` return
//!   `None` rather than invent a digest for a row no owner resolved.
//!
//! ## Limits
//!
//! - Advisory process cache only: clearing the process maps or starting a new
//!   process never changes a digest. Domain policy (KnowledgeDCE composite
//!   globs, derived sections) stays with the caller's `Resolver`; this module
//!   never reads `Store::Derived`.

use std::{
	path::Path,
	sync::{Mutex, MutexGuard},
};

use bbtree::unsync::BBTreeMap;

use crate::Derivation::Certificate;

use super::{Declared, DigestRow, Resolver::Resolver, Row_State};

fn Lock<T>(Value: &Mutex<T>) -> MutexGuard<'_, T> {
	Value.lock().unwrap_or_else(|Each| Each.into_inner())
}

/// One run's memoized certificate and declared-row digest session.
pub struct Struct<'a, R: Resolver> {
	Root: &'a Path,

	Resolver: R,

	Persistent: Option<crate::Derivation::Incremental::Policy>,

	Inputs: Mutex<BBTreeMap<String, DigestRow>>,

	Outputs: Mutex<BBTreeMap<String, DigestRow>>,

	Files: Mutex<BBTreeMap<String, Option<(String, u64)>>>,

	Directories: Mutex<BBTreeMap<String, Option<(String, u64)>>>,

	Globs: Mutex<BBTreeMap<String, Option<(String, u64)>>>,

	Sections: Mutex<BBTreeMap<String, Option<Result<(String, u64), String>>>>,

	Certificate_Rows: Mutex<
		BBTreeMap<String, Option<Result<(String, u64), String>>>,
	>,
}

impl<'a, R: Resolver> Struct<'a, R> {
	/// Start one session over `Root` with one owning `Resolver`.
	pub fn New(Root: &'a Path, Resolver: R) -> Self {
		crate::Scan::Cache::Bind(Root);

		let Persistent = match crate::Cache::Enabled::Fn() {
			true => Some(crate::Derivation::Incremental::Policy::With_Root(
				crate::Cache::Layout::Resolve(
					Root,
					crate::Cache::Layout::Kind::Scan,
				),
			)),

			false => None,
		};

		Struct {
			Root,

			Resolver,

			Persistent,

			Inputs: Mutex::new(BBTreeMap::new()),

			Outputs: Mutex::new(BBTreeMap::new()),

			Files: Mutex::new(BBTreeMap::new()),

			Directories: Mutex::new(BBTreeMap::new()),

			Globs: Mutex::new(BBTreeMap::new()),

			Sections: Mutex::new(BBTreeMap::new()),

			Certificate_Rows: Mutex::new(BBTreeMap::new()),
		}
	}

	/// The root this session reads.
	pub fn Root(&self) -> &Path { self.Root }

	/// The owning resolver.
	pub fn Resolver(&self) -> &R { &self.Resolver }

	/// Memoized digest of one file through the session's persistent policy or
	/// the canonical tree owner.
	pub fn File_Digest(&self, Full: &Path) -> Option<(String, u64)> {
		let Key = Full.to_string_lossy().into_owned();

		if let Some(Found) = Lock(&self.Files).get(&Key) {
			return Found.clone();
		}

		let Value = match &self.Persistent {
			Some(Policy) => {
				crate::Derivation::Incremental::File_Digest_With(Policy, Full)
					.ok()
			},

			None => match crate::Digest::Tree::File(Full) {
				Ok((SHA, Bytes)) => Some((SHA, Bytes)),

				Err(_) => None,
			},
		};

		Lock(&self.Files).insert(Key, Value.clone());

		Value
	}

	/// Memoized digest of one directory tree.
	pub fn Directory_Digest(&self, Full: &Path) -> Option<(String, u64)> {
		let Key = Full.to_string_lossy().into_owned();

		if let Some(Found) = Lock(&self.Directories).get(&Key) {
			return Found.clone();
		}

		let Value = match crate::Digest::Tree::Directory(Full) {
			Ok((SHA, Bytes)) => Some((SHA, Bytes)),

			Err(_) => None,
		};

		Lock(&self.Directories).insert(Key, Value.clone());

		Value
	}

	/// Memoized digest of one root-relative glob pattern.
	pub fn Glob_Digest(&self, Pattern: &str) -> Option<(String, u64)> {
		if let Some(Found) = Lock(&self.Globs).get(Pattern) {
			return Found.clone();
		}

		let Value = match crate::Digest::Tree::Glob(self.Root, Pattern) {
			Ok((SHA, Bytes)) => Some((SHA, Bytes)),

			Err(_) => None,
		};

		Lock(&self.Globs).insert(Pattern.to_string(), Value.clone());

		Value
	}

	/// Memoized section digest answered by the owning resolver.
	pub fn Section_Digest(&self, Selector: &str) -> Option<Result<(String, u64), String>> {
		if let Some(Found) = Lock(&self.Sections).get(Selector) {
			return Found.clone();
		}

		let Value = self
			.Resolver
			.Resolve(&Row_State::Section_Row(Selector), self.Root);

		Lock(&self.Sections).insert(Selector.to_string(), Value.clone());

		Value
	}

	/// Memoized owning-generator resolver for one certificate row.
	pub fn Certificate_Row(
		&self,

		Certificate: &Certificate,

		Row: &DigestRow,
	) -> Option<Result<(String, u64), String>> {
		let DCE = self.Resolver.Owns_Globs(Certificate);

		let Key = format!(
			"{}\u{1f}{}\u{1f}{}",
			if DCE { "dce" } else { "canonical" },
			Row.Kind,
			Row.Path
		);

		if let Some(Found) = Lock(&self.Certificate_Rows).get(&Key) {
			return Found.clone();
		}

		let Value = self.Compute_Certificate_Row(Certificate, DCE, Row);

		Lock(&self.Certificate_Rows).insert(Key, Value.clone());

		Value
	}

	fn Compute_Certificate_Row(
		&self,

		Certificate: &Certificate,

		DCE: bool,

		Row: &DigestRow,
	) -> Option<Result<(String, u64), String>> {
		if Row.Kind == "Glob" {
			if let Some(Custom) = self.Resolver.Resolve_Row(Certificate, Row, self.Root) {
				return Some(Custom);
			}

			if DCE {
				return None;
			}

			return match self.Glob_Digest(&Row.Path) {
				Some((SHA, Bytes)) if !SHA.is_empty() => Some(Ok((SHA, Bytes))),

				_ => None,
			};
		}

		if Row.Kind == "File" || Row.Kind == "Section" {
			if let Some(Value) = self.Section_Digest(&Row.Path) {
				return Some(Value);
			}

			if Row.Kind == "File" {
				let Full = self.Root.join(&Row.Path);

				if Full.is_file() {
					return self.File_Digest(&Full).map(Ok);
				}
			}

			return None;
		}

		if Row.Kind == "Directory" {
			let Full = self.Root.join(&Row.Path);

			if Full.is_dir() {
				return self.Directory_Digest(&Full).map(Ok);
			}

			return None;
		}

		None
	}

	/// Classify one certificate row for Merkle state rows: the resolver/memo
	/// answer first, then missing/unreadable/empty/recorded errors under
	/// `Error_Digest`.
	pub fn Certificate_Row_State(
		&self,

		Certificate: &Certificate,

		Row: &DigestRow,

		Error_Digest: Row_State::Error_Digest,
	) -> (&'static str, String, u64) {
		let Current = if let Some(Custom) = self.Certificate_Row(Certificate, Row) {
			match Custom {
				Ok((SHA, Bytes)) => Row_State::Current_Row::Digest {
					SHA,

					Bytes,

					Label: Row.Kind.to_ascii_lowercase(),
				},

				Err(Why) => Row_State::Current_Row::Unreadable(Why),
			}
		} else {
			match Row.Kind.as_str() {
				"File" | "Section" => {
					let Full = self.Root.join(Row_State::Row_Path(Row));

					match std::fs::metadata(&Full) {
						Err(Why)
							if Why.kind() == std::io::ErrorKind::NotFound =>
						{
							Row_State::Current_Row::Missing { Label: "file" }
						},

						_ => match self.File_Digest(&Full) {
							Some((SHA, Bytes)) => Row_State::Current_Row::Digest {
								SHA,

								Bytes,

								Label: String::from("file"),
							},

							None => Row_State::Current_Row::Unreadable(
								Full.to_string_lossy().into_owned(),
							),
						},
					}
				},

				"Directory" => {
					let Full = self.Root.join(&Row.Path);

					if !Full.is_dir() {
						Row_State::Current_Row::Missing { Label: "directory" }
					} else {
						match self.Directory_Digest(&Full) {
							Some((SHA, Bytes)) => Row_State::Current_Row::Digest {
								SHA,

								Bytes,

								Label: String::from("directory"),
							},

							None => Row_State::Current_Row::Unreadable(
								Full.to_string_lossy().into_owned(),
							),
						}
					}
				},

				"Glob" => match self.Glob_Digest(&Row.Path) {
					Some((SHA, _)) if SHA.is_empty() => {
						Row_State::Current_Row::Glob_Empty
					},

					Some((SHA, Bytes)) => Row_State::Current_Row::Digest {
						SHA,

						Bytes,

						Label: String::from("glob"),
					},

					None => {
						Row_State::Current_Row::Unreadable(Row.Path.clone())
					},
				},

				_ => Row_State::Current_Row::Skipped,
			}
		};

		Row_State::State_Tuple(Row, &Current, Error_Digest)
	}

	/// The canonical Merkle state rows of one certificate section under
	/// `Error_Digest`; the caller folds them with its own Merkle owner.
	pub fn Section_Rows(
		&self,

		Certificate: &Certificate,

		Rows: &[DigestRow],

		Error_Digest: Row_State::Error_Digest,
	) -> Vec<DigestRow> {
		Rows.iter()
			.map(|Row| {
				let (State, SHA256, Bytes) =
					self.Certificate_Row_State(Certificate, Row, Error_Digest);

				DigestRow {
					Path: Row.Path.clone(),

					Kind: format!("{}\u{1f}{State}", Row.Kind),

					SHA256,

					Bytes,

					Policy: Row.Policy.clone(),
				}
			})
			.collect()
	}

	/// Classify and digest one declared input, memoized by cleaned path.
	pub fn Declared_Input(
		&self,

		Vocabulary: &dyn Declared::Vocabulary,

		Declared: &str,
	) -> DigestRow {
		let Path = Vocabulary.Clean(Declared);

		if let Some(Found) = Lock(&self.Inputs).get(&Path) {
			return Found.clone();
		}

		let Row = Declared::Input(self.Root, self, Vocabulary, &Path);

		Lock(&self.Inputs).insert(Path, Row.clone());

		Row
	}

	/// Classify and digest one declared output, memoized by declared string.
	pub fn Declared_Output(
		&self,

		Vocabulary: &dyn Declared::Vocabulary,

		Declared: &str,
	) -> DigestRow {
		if let Some(Found) = Lock(&self.Outputs).get(Declared) {
			return Found.clone();
		}

		let Row = Declared::Output(self.Root, self, Vocabulary, Declared);

		Lock(&self.Outputs).insert(Declared.to_string(), Row.clone());

		Row
	}

	/// Freshness verification of one certificate over this session and its root.
	pub fn Fresh_With_Session(
		&self,

		Certificate: &Certificate,
	) -> Vec<super::Problem> {
		super::Fresh::With_Session(Certificate, self.Root, self)
	}
}

impl<'a, R: Resolver> Declared::Source for Struct<'a, R> {
	fn File(&self, Full: &Path) -> Option<(String, u64)> { self.File_Digest(Full) }

	fn Directory(&self, Full: &Path) -> Option<(String, u64)> {
		self.Directory_Digest(Full)
	}

	fn Glob(&self, _Root: &Path, Pattern: &str) -> Option<(String, u64)> {
		self.Glob_Digest(Pattern)
	}

	fn Section(
		&self,

		_Root: &Path,

		Selector: &str,
	) -> Option<Result<(String, u64), String>> {
		self.Section_Digest(Selector)
	}
}

/// `Resolver` view over one session: routes every certificate row through the
/// session memo (`Certificate_Row`).
pub struct Session_Resolver<'s, 'a, R: Resolver>(pub &'s Struct<'a, R>);

impl<'s, 'a, R: Resolver> Resolver for Session_Resolver<'s, 'a, R> {
	fn Resolve(
		&self,

		Row: &DigestRow,

		Root: &Path,
	) -> Option<Result<(String, u64), String>> {
		self.0.Resolver.Resolve(Row, Root)
	}

	fn Resolve_Row(
		&self,

		Certificate: &Certificate,

		Row: &DigestRow,

		_Root: &Path,
	) -> Option<Result<(String, u64), String>> {
		self.0.Certificate_Row(Certificate, Row)
	}

	fn Owns_Globs(&self, Certificate: &Certificate) -> bool {
		self.0.Resolver.Owns_Globs(Certificate)
	}
}
