//! # Hosted::Certificate::Row_State: one certificate-row classification and state engine
//!
//! ## Contract
//!
//! - `Same_Row(Row, SHA, Bytes)`: the freshness authority is the SHA-256 text;
//!   `Bytes` is auxiliary and a recorded `0` stays compatible with any current
//!   byte count (legacy glob rows), while a non-zero recorded count must match.
//! - `Current_Row`: the closed classification of one recorded certificate row:
//!   `Digest { SHA, Bytes, Label }` (current digest), `Missing { Label }`,
//!   `Glob_Empty` (a glob that matches nothing), `Unreadable(Why)` or
//!   `Skipped` (`Symbolic`, `Missing`, unknown kinds and every other
//!   non-digest row).
//! - `Resolve_Current(Row, Root, Resolver)`: classify one row through the
//!   caller's `Resolver`, then the canonical `Hosted::Digest::Tree` fallback:
//!   `File`/`Section` through `Hosted::Scan::File::Digest_For_Root` on the path
//!   before `#` (missing file is `Missing`), `Directory` through
//!   `Digest::Tree::Directory` (a non-directory is `Missing`), `Glob` through
//!   `Digest::Tree::Glob` (an empty digest is `Glob_Empty`).
//! - `Resolve_Current_Row(Certificate, Row, Root, Resolver)`: the same with
//!   certificate context, calling `Resolver::Resolve_Row` so composite rows
//!   keep their owning certificate convention.
//! - `State_Tuple`/`State_Row`: the canonical Merkle state row of one recorded
//!   row: recorded identity plus the current digest, or the deterministic
//!   `Current`/`Missing`/`Empty`/`Unreadable`/`Recorded` state string in
//!   `Kind` after a unit separator (`<Kind>\u{1f}<State>`) and its correlated
//!   digest. `Error_Digest` selects the exact unreadable spelling:
//!   `Error_Digest::Bytes` hashes the error text with `Hosted::Digest::Bytes`
//!   (canonical `Current_Section_Root` identities), while
//!   `Error_Digest::Certificate_Error` folds
//!   `Digest::Parts(["land.provenance-certificate-error/1", Why])` (provenance
//!   certificate state rows).
//! - `MUST` preserve both unreadable-digest conventions, the state strings, the
//!   `Same_Row` zero-byte compatibility and the `Skipped`/`Missing`/`BuildOnly`
//!   classification; no section root identity may drift.
//!
//! ## Limits
//!
//! - Classification and state-row shape only; freshness finding codes and
//!   messages stay with `Fresh`, and the section-root fold stays with
//!   `Current_Section_Root` (`Digest::Certificate_Rows`) or the caller's
//!   Merkle fold.

use std::path::Path;

use super::{DigestRow, Resolver::Resolver};

/// Which unreadable digest spelling a state row records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error_Digest {
	/// `Hosted::Digest::Bytes` of the error text (canonical section identity).
	Bytes,

	/// `Hosted::Digest::Parts(["land.provenance-certificate-error/1", Why])`.
	Certificate_Error,
}

impl Error_Digest {
	/// Digest one unreadable error text under this convention.
	pub fn Digest(&self, Why: &str) -> String {
		match self {
			Error_Digest::Bytes => {
				crate::Digest::Bytes::Fn(Why.as_bytes())
			},

			Error_Digest::Certificate_Error => crate::Digest::Parts::Fn(&[
				"land.provenance-certificate-error/1",
				Why,
			]),
		}
	}
}

/// Current classification of one recorded certificate digest row.
pub enum Current_Row {
	/// The row resolved to one current digest and byte count.
	Digest {
		SHA: String,

		Bytes: u64,

		Label: String,
	},

	/// The row's path is absent.
	Missing {
		Label: &'static str,
	},

	/// A `Glob` row matched nothing.
	Glob_Empty,

	/// The row could not be computed; the text is the error message.
	Unreadable(String),

	/// The row kind is not verified (`Symbolic`, `Missing`, unknown).
	Skipped,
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

/// One synthetic section row naming one section selector for a resolver.
pub fn Section_Row(Selector: &str) -> DigestRow {
	DigestRow {
		Path: Selector.to_string(),

		Kind: String::from("Section"),

		SHA256: String::new(),

		Bytes: 0,

		Policy: String::new(),
	}
}

fn Read_Path(
	Root: &Path,

	Path_Text: &str,
) -> Result<Option<(String, u64)>, String> {
	let At = Root.join(Path_Text);

	// Metadata-validated SHA-256 of the raw file bytes through the one
	// `Hosted::Scan::File::Digest_For_Root` engine: the persistent file-digest
	// owner rooted at the scan-cache family directory when the shared cache is
	// enabled, and the process stamp cache otherwise. Both return the identical
	// digest and error contract; the persistent record lets an unchanged
	// certificate row reuse its digest across runs without reading the file
	// again.
	let Digest = crate::Scan::File::Digest_For_Root(Root, &At);

	match Digest {
		Ok((SHA, Bytes)) => Ok(Some((SHA, Bytes))),

		Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => Ok(None),

		Err(Why) => Err(format!("{Path_Text}: {Why}")),
	}
}

/// Whether the recorded row matches the current digest and byte count; zero
/// recorded bytes stay compatible with any current count.
pub fn Same_Row(Row: &DigestRow, SHA: &str, Bytes: u64) -> bool {
	// The SHA-256 digest is the freshness authority. `Bytes` is auxiliary
	// metadata: legacy glob rows recorded `0` as an unspecified byte count, so
	// zero stays compatible while a non-zero recorded count must match.
	Row.SHA256 == SHA && (Row.Bytes == 0 || Row.Bytes == Bytes)
}

/// Classify one row with an already-resolved custom digest result.
pub fn Resolve_With(
	Row: &DigestRow,

	Root: &Path,

	Custom: Option<Result<(String, u64), String>>,
) -> Current_Row {
	if !matches!(Row.Kind.as_str(), "File" | "Section" | "Directory" | "Glob") {
		return Current_Row::Skipped;
	}

	if let Some(Custom) = Custom {
		return match Custom {
			Ok((SHA, Bytes)) => Current_Row::Digest {
				SHA,

				Bytes,

				Label: Row.Kind.to_ascii_lowercase(),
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
				Ok((SHA, _Bytes)) if SHA.is_empty() => Current_Row::Glob_Empty,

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

/// Classify one row through `Resolver::Resolve` and the canonical fallback.
pub fn Resolve_Current(
	Row: &DigestRow,

	Root: &Path,

	Resolver: &dyn Resolver,
) -> Current_Row {
	if !matches!(Row.Kind.as_str(), "File" | "Section" | "Directory" | "Glob") {
		return Current_Row::Skipped;
	}

	// A generator may own a digest convention that is not the canonical tree
	// row stream (for example a composite JSON digest over selected files).
	// The caller's resolver answers those rows; `None` falls through to the
	// canonical `Hosted::Digest::Tree` verification below.
	Resolve_With(Row, Root, Resolver.Resolve(Row, Root))
}

/// Classify one row through `Resolver::Resolve_Row` with its certificate context
/// and the canonical fallback.
pub fn Resolve_Current_Row(
	Certificate: &crate::Derivation::Certificate,

	Row: &DigestRow,

	Root: &Path,

	Resolver: &dyn Resolver,
) -> Current_Row {
	if !matches!(Row.Kind.as_str(), "File" | "Section" | "Directory" | "Glob") {
		return Current_Row::Skipped;
	}

	Resolve_With(Row, Root, Resolver.Resolve_Row(Certificate, Row, Root))
}

/// The deterministic state label, correlated digest and byte count of one
/// classified row under the chosen unreadable-digest convention.
pub fn State_Tuple(
	Row: &DigestRow,

	Current: &Current_Row,

	Error_Digest: Error_Digest,
) -> (&'static str, String, u64) {
	match Current {
		Current_Row::Digest { SHA, Bytes, .. } => ("Current", SHA.clone(), *Bytes),

		Current_Row::Missing { .. } => ("Missing", String::new(), 0),

		Current_Row::Glob_Empty => ("Empty", String::new(), 0),

		Current_Row::Unreadable(Why) => {
			("Unreadable", Error_Digest.Digest(Why.as_str()), 0)
		},

		Current_Row::Skipped => ("Recorded", Row.SHA256.clone(), Row.Bytes),
	}
}

/// The canonical Merkle state row of one recorded certificate row for the
/// chosen unreadable-digest convention: `<Kind>\u{1f}<State>` with the state
/// digest and byte count.
pub fn State_Row(
	Row: &DigestRow,

	Current: &Current_Row,

	Error_Digest: Error_Digest,
) -> DigestRow {
	let (State, SHA256, Bytes) = State_Tuple(Row, Current, Error_Digest);

	DigestRow {
		Path: Row.Path.clone(),

		Kind: format!("{}\u{1f}{State}", Row.Kind),

		SHA256,

		Bytes,

		Policy: Row.Policy.clone(),
	}
}
