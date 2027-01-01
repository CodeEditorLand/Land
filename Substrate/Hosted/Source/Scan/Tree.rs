//! # Hosted::Scan::Tree: deterministic incremental SHA-256 of files, trees and globs
//!
//! ## Contract
//!
//! - `File(Path) -> Result<(String, u64), String>`: SHA-256 of the raw file
//!   bytes and the byte length through `Hosted::Scan::File::Digest`.
//! - `Directory(Dir) -> Result<(String, u64), String>`: SHA-256 over the sorted
//!   `<relative-path> NUL <file-sha256> LF` rows of every regular file below
//!   `Dir`; `Bytes` is the total file-byte count. The exact manifest bytes are
//!   cached by directory fingerprint (sorted `(relative-path, Stamp)` rows) so
//!   an unchanged tree returns the cached digest/manifest and a changed tree
//!   re-hashes only the changed files (the per-file stamp cache serves the
//!   rest).
//! - `Manifest(Dir) -> Result<Vec<u8>, String>`: the exact canonical row bytes
//!   `Directory` hashes, from the same cached directory record.
//! - `Glob(Root, Pattern) -> Result<(String, u64), String>`: the same canonical
//!   rows over every file matching `Pattern`, relative to `Root`; empty `("",
//!   0)` when nothing matches or the pattern's base directory is absent;
//!   per-file hashes are served by the stamp cache.
//! - `MUST` sort rows by forward-slashed relative path and aggregate strictly
//!   in that order so the digest is independent of scheduling and worker count.
//! - `MUST` skip symbolic links and prune build/cache directory names
//!   (`Target`, `target`, `node_modules`, `.git`, `bin`, `obj`, `dist`, `out`).
//! - `MUST` keep every digest text and manifest byte identical to the raw
//!   `Hosted::Digest::Bytes` computation over the same rows; `Build` streams
//!   each row into the SHA-256 hasher while filling the manifest buffer, so the
//!   manifest is hashed in one pass.
//!
//! ## Limits
//!
//! - Walks regular files only; directory entries themselves are not hashed.
//! - Directory reuse still stats every regular file to detect content changes;
//!   it skips reading, hashing and re-encoding unchanged files.
//! - Glob patterns use `globset` syntax (character classes, brace alternation,
//!   `**`), not `Hosted::Glob`'s reduced matcher.
//! - A tree with no files digests the empty byte string; an empty glob result
//!   is reported as the empty digest `("", 0)` rather than the digest of empty
//!   bytes, matching the owning generation ledger's missing-glob convention.

use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use crate::Derivation::Incremental::{
	Map_Outcome,
	Parallel_Try_Map,
	Stamp,
	Workers,
};

const SKIP_DIRECTORIES: &[&str] =
	&["Target", "target", "node_modules", ".git", "bin", "obj", "dist", "out"];

#[derive(serde::Serialize, serde::Deserialize)]
struct Directory_Payload {
	Manifest: String,

	SHA256: String,

	Bytes: u64,
}

fn Count(Counter: &AtomicU64) { Counter.fetch_add(1, Ordering::Relaxed); }

/// SHA-256 and byte length of one file.
pub fn File(Path: &Path) -> Result<(String, u64), String> {
	super::File::Digest(Path)
		.map_err(|Why| format!("{}: {Why}", Path.display()))
}

fn Files_Of(Base: &Path) -> Result<Vec<(String, PathBuf)>, String> {
	let Options = super::Options::ScanOptionsRow {
		Extensions: &[],

		Suffixes: &[],

		Skip_Directories: SKIP_DIRECTORIES,

		Skip_Directory_Prefix: &[],

		Skip_File: None,

		Excluded: &[],

		Root: None,

		Max_Bytes: None,

		Follow_Links: false,

		Refuse_Errors: true,
	};

	let Paths = super::Files::Try(Base, &Options)?;

	let mut Out: Vec<(String, PathBuf)> = Vec::with_capacity(Paths.len());

	for Path in Paths {
		let Relative = Path
			.strip_prefix(Base)
			.map_err(|Why| format!("{}: {Why}", Path.display()))?;

		let Parts: Vec<String> = Relative
			.components()
			.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
			.collect();

		Out.push((Parts.join("/"), Path));
	}

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Ok(Out)
}

/// The directory fingerprint digest over sorted `(relative-path, Stamp)` rows,
/// or `None` when a stamp is untrusted.
pub fn Fingerprint_Of(Directory: &Path) -> Result<Option<String>, String> {
	let Files = Files_Of(Directory)?;

	Fingerprint(&Files)
}

/// The digest of every `(relative-path, Stamp)` row, or `None` when a stamp is
/// untrusted (then the directory result is never cached).
fn Fingerprint(Files: &[(String, PathBuf)]) -> Result<Option<String>, String> {
	let mut Builder = crate::Digest::Stream::DigestStream::New();

	for (Relative, Path) in Files {
		let Stamp = Stamp::Read(Path)
			.map_err(|Why| format!("{}: {Why}", Path.display()))?;

		if !Stamp.Is_File || !Stamp.Trusted {
			return Ok(None);
		}

		let Row =
			crate::FactScan::Digest::JSON::Fn(&(Relative.as_str(), &Stamp))
				.unwrap_or_default();

		Builder.Update(Row.as_bytes());

		Builder.Update(b"\n");
	}

	Ok(Some(Builder.Finish()))
}

fn Build(
	Files: &[(String, PathBuf)],
) -> Result<super::Cache::Directory_Record, String> {
	let Digests =
		match Parallel_Try_Map(Files, Workers(), |_, Each| File(&Each.1), None)
		{
			Map_Outcome::Completed(Values) => Values,

			Map_Outcome::Failed(Why) => return Err(Why),

			Map_Outcome::Cancelled => {
				return Err(String::from("file digest cancelled"));
			},
		};

	let mut Buffer: Vec<u8> = Vec::new();

	let mut Stream = crate::Digest::Stream::DigestStream::New();

	let mut Total: u64 = 0;

	for ((Relative, _), (SHA, Bytes)) in Files.iter().zip(Digests) {
		Buffer.extend_from_slice(Relative.as_bytes());

		Stream.Update(Relative.as_bytes());

		Buffer.push(0);

		Stream.Update(&[0u8]);

		Buffer.extend_from_slice(SHA.as_bytes());

		Stream.Update(SHA.as_bytes());

		Buffer.push(b'\n');

		Stream.Update(b"\n");

		Total += Bytes;
	}

	let SHA256 = Stream.Finish();

	Ok(super::Cache::Directory_Record {
		Fingerprint: String::new(),

		Manifest: Arc::new(Buffer),

		SHA256,

		Bytes: Total,
	})
}

fn Rows(Files: &[(String, PathBuf)]) -> Result<(String, u64), String> {
	let Record = Build(Files)?;

	Ok((Record.SHA256, Record.Bytes))
}

fn Record(Dir: &Path) -> Result<super::Cache::Directory_Record, String> {
	let Files = Files_Of(Dir)?;

	let Fingerprint = match Fingerprint(&Files)? {
		Some(Fingerprint) => Fingerprint,

		None => {
			Count(&super::Metrics::Shared().Directory_Misses);

			return Build(&Files);
		},
	};

	{
		let State = super::Cache::Lock();

		if let Some(Record) = State.Directories.get(Dir) {
			if Record.Fingerprint == Fingerprint {
				Count(&super::Metrics::Shared().Directory_Hits);

				return Ok(super::Cache::Directory_Record {
					Fingerprint: Fingerprint.clone(),

					Manifest: Record.Manifest.clone(),

					SHA256: Record.SHA256.clone(),

					Bytes: Record.Bytes,
				});
			}
		}
	}

	Count(&super::Metrics::Shared().Directory_Misses);

	super::Cache::Ensure_Bound(Dir);

	let Persistent = super::Cache::Persistent();

	let Persistent_Key = match &Persistent {
		Some(_) => {
			let Name = format!("directory|{}", Dir.to_string_lossy());

			match crate::Cache::Key::Key::Of(
				super::Cache::Namespace,
				&Name,
				super::Cache::Directory_Producer,
				&Fingerprint,
			) {
				Ok(Key) => Some(Key),

				Err(_) => {
					Count(&super::Metrics::Shared().Directory_Errors);

					None
				},
			}
		},

		None => None,
	};

	if let (Some(Manager), Some(Key)) = (&Persistent, &Persistent_Key) {
		match Manager.Read::<Directory_Payload>(Key) {
			crate::Cache::Manager::Read::Hit(Payload) => {
				Count(&super::Metrics::Shared().Directory_Persisted_Hits);

				let Record = super::Cache::Directory_Record {
					Fingerprint: Fingerprint.clone(),

					Manifest: Arc::new(Payload.Manifest.into_bytes()),

					SHA256: Payload.SHA256,

					Bytes: Payload.Bytes,
				};

				let mut State = super::Cache::Lock();

				super::Cache::Put_Directory(
					&mut State,
					Dir.to_path_buf(),
					super::Cache::Directory_Record {
						Fingerprint: Record.Fingerprint.clone(),

						Manifest: Record.Manifest.clone(),

						SHA256: Record.SHA256.clone(),

						Bytes: Record.Bytes,
					},
				);

				return Ok(Record);
			},

			crate::Cache::Manager::Read::Miss
			| crate::Cache::Manager::Read::Stale
			| crate::Cache::Manager::Read::Corrupt => {
				Count(&super::Metrics::Shared().Directory_Persisted_Misses);
			},
		}
	}

	let Record = Build(&Files)?;

	{
		let mut State = super::Cache::Lock();

		super::Cache::Put_Directory(
			&mut State,
			Dir.to_path_buf(),
			super::Cache::Directory_Record {
				Fingerprint: Fingerprint.clone(),

				Manifest: Record.Manifest.clone(),

				SHA256: Record.SHA256.clone(),

				Bytes: Record.Bytes,
			},
		);
	}

	if let (Some(Manager), Some(Key)) = (&Persistent, &Persistent_Key) {
		let Payload = Directory_Payload {
			Manifest: String::from_utf8_lossy(Record.Manifest.as_slice())
				.into_owned(),

			SHA256: Record.SHA256.clone(),

			Bytes: Record.Bytes,
		};

		match Manager.Write(Key, &Payload) {
			Ok(()) => Count(&super::Metrics::Shared().Directory_Writes),

			Err(_) => Count(&super::Metrics::Shared().Directory_Errors),
		}
	}

	Ok(Record)
}

/// Digest one directory tree.
pub fn Directory(Dir: &Path) -> Result<(String, u64), String> {
	let Record = Record(Dir)?;

	Ok((Record.SHA256, Record.Bytes))
}

/// The canonical manifest bytes of one directory tree: the exact bytes
/// `Directory` hashes.
pub fn Manifest(Dir: &Path) -> Result<Vec<u8>, String> {
	let Record = Record(Dir)?;

	Ok(Record.Manifest.as_ref().clone())
}

/// Digest the files matched by one root-relative glob pattern.
pub fn Glob(Root: &Path, Pattern: &str) -> Result<(String, u64), String> {
	let Glob = globset::Glob::new(Pattern)
		.map_err(|Why| format!("glob `{Pattern}`: {Why}"))?;

	let Matcher = Glob.compile_matcher();

	let Prefix = Pattern.split(['*', '?', '[']).next().unwrap_or("");

	let Base_Relative = match Prefix.rfind('/') {
		Some(At) => &Prefix[..At],

		None => "",
	};

	let Base = match Base_Relative.is_empty() {
		true => Root.to_path_buf(),

		false => Root.join(Base_Relative),
	};

	if !Base.is_dir() {
		return Ok((String::new(), 0));
	}

	let mut Matched: Vec<(String, PathBuf)> = Vec::new();

	for (Relative, Path) in Files_Of(&Base)? {
		let Full = match Base_Relative.is_empty() {
			true => Relative,

			false => format!("{Base_Relative}/{Relative}"),
		};

		if Matcher.is_match(Full.as_str()) {
			Matched.push((Full, Path));
		}
	}

	Matched.sort_by(|A, B| A.0.cmp(&B.0));

	if Matched.is_empty() {
		return Ok((String::new(), 0));
	}

	Rows(&Matched)
}
