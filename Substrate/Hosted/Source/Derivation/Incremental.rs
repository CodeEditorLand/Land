//! # Hosted::Derivation::Incremental: metadata-validated incremental fingerprint and file-digest cache
//!
//! ## Contract
//!
//! - **Opt-in gate.** `LAND_DERIVER_CACHE` selects the mode: unset, `off`, `0`,
//!   `false` or any unknown value is `Off` (the default: every helper behaves
//!   exactly like the uncached raw path); `auto`/`on`/`1`/`true` enables the
//!   metadata-validated caches; `verify` recomputes the raw fingerprint/digest
//!   on every call and compares it with the cached value (no speedup, an audit
//!   mode that reports and repairs drift). `LAND_DERIVER_CACHE_DIR` overrides
//!   the cache root (default: `<OS temp>/land-deriver-cache-v1`).
//!   `LAND_DERIVER_WORKERS` overrides the bounded worker count (clamped to CPU
//!   parallelism; default memory-aware adaptive sizing for the Derivation
//!   workload through `Hosted::Execution::Worker`).
//! - **Raw-byte key parity.** `Fingerprint_Of`/`Fingerprint_With` build the
//!   exact length-prefixed byte sequence of `Fingerprint::Bytes`/`Text`/`Path`
//!   for the given ordered `Part` list. On a metadata hit they return a
//!   `Fingerprint` carrying the previously computed base key
//!   `SHA-256(length-prefixed(MachineVersion, Domain, Version, fingerprint
//!   bytes))` and no bytes are read; on a miss the raw bytes are built (in
//!   parallel, deterministically ordered) and the key is computed once. The
//!   key, certificate rows and domain outputs are therefore unchanged.
//! - **Base-key cache.** A process-local `Hosted::Cache::Bounded` memo and one
//!   persistent `Hosted::Cache::Manager` entry per `(MachineVersion, Domain,
//!   Version, Descriptor)` (namespace `derivation-key`, name = slot, producer =
//!   `KEY_RECORD_SCHEMA`, source = signature) store `(signature, key)`. The
//!   signature is a SHA-256 over the literal fingerprint parts and, for every
//!   file part, its label, path and metadata stamp (`Stamp`: size, mtime,
//!   change/ctime, creation time, file id/inode, volume/device, attributes).
//!   Any content, metadata, option, part-order, version or machine-version
//!   change alters the signature and forces a raw rebuild; the entry is then
//!   replaced. No bespoke `keys/*.json` file is written.
//! - **File-digest engine.** `File_Digest_IO(Path)` returns `(lowercase SHA-256
//!   hex, byte length)` of one file's raw bytes. The one metadata-validated
//!   engine is `Hosted::Scan::File::{Digest_With, Digest_For_Root}`: in `Auto`
//!   a process-local `Hosted::Cache::Bounded` memo and one persistent
//!   `Hosted::Cache::Manager` entry per normalized path (namespace
//!   `derivation-digest`, name = path, producer = `DIGEST_RECORD_SCHEMA`, source
//!   = path digest) are consulted after stamping the file; a matching stamp
//!   returns the cached digest without reading the file. On a miss the file is
//!   streamed in bounded chunks through `Hosted::Digest::Stream::Read` and both
//!   caches are updated through the shared owner. No bespoke `digests/*.json`
//!   shard file is written; `Flush()` is retained as a no-op because every
//!   persistent write commits through the manager on insert.
//! - **Owner views.** The metadata trust stamp is `Hosted::Scan::Stamp`
//!   (`Incremental::Stamp` is a retained thin alias for the existing anchor ID),
//!   the one metadata-validated file-digest engine is `Hosted::Scan::File` (the
//!   `Policy`/`Mode` fields and the `File_Digest_{IO,With,File}` views stay here
//!   for the derivation policy), and the deterministic parallel helpers live in
//!   `Hosted::Execution::Parallel`; `Incremental::Map_Outcome` is re-exported for
//!   the existing anchor ID and worker counts come from
//!   `Hosted::Execution::Worker::Derivation_Workers`.
//! - **Streaming raw digest.** The engine raw path (`Scan::File` raw digest)
//!   behind every digest cache miss, `Off` mode, untrusted stamp and `Verify`
//!   audit hashes the
//!   file in bounded 64 KiB chunks through `Hosted::Digest::Stream::Read`; no
//!   whole-file buffer is allocated, and the digest and byte length are
//!   identical to `Digest::Bytes` over the same raw bytes with the same
//!   `io::Result<(String, u64)>` error contract.
//! - **Trust model.** The fast path trusts the filesystem's metadata change
//!   signals. On Unix the stamp includes `ctime`, which the kernel updates on
//!   every write, truncate, rename, chmod or timestamp change, so rewriting
//!   content and restoring `mtime` (and keeping size) still invalidates. On
//!   Windows the stamp includes the NTFS file index, volume serial, creation
//!   time, attributes, size, last-write time **and** the change time read
//!   through `GetFileInformationByHandleEx(FileBasicInfo)`; a handle whose
//!   change time cannot be read is marked untrusted and never cached. Other
//!   platforms are untrusted. Filesystems with coarse timestamp granularity can
//!   coalesce two same-size writes into one tick; a writer that can forge every
//!   metadata field the OS exposes (kernel-level tampering, filesystem
//!   snapshots rolled back without metadata change) can still defeat any
//!   metadata cache: use `verify` (recompute and compare) or `off` for
//!   untrusted trees.
//! - **Deterministic parallelism.** `Hosted::Execution::Parallel` owns
//!   `Parallel_Map`/`Parallel_Try_Map`/`Walk_Files`: they run at most the worker
//!   count scoped threads over an index cursor and reassemble results by item
//!   index, so aggregation order never depends on scheduling; `Parallel_Try_Map`
//!   stops taking new items after the first error and returns the lowest-index
//!   error, and `Cancel` stops admission and yields `Map_Outcome::Cancelled` when
//!   no error was recorded. This module uses `Parallel_Map` directly for raw
//!   fingerprint reads and no longer re-exports the helpers (except the
//!   `Map_Outcome` type alias for the existing anchor ID).
//! - **Bounds and failure policy.** Both process-local memos are
//!   `Hosted::Cache::Bounded` memos: the key memo holds at most 1024 entries
//!   and the digest memo at most 262144 entries. Persistent key records are
//!   pruned to 256 entries (oldest by manager `Updated` time) after a write;
//!   persistent digest records are one manager entry per path. Every cache read
//!   is advisory: a corrupt, undecodable, truncated or missing manager entry is
//!   a miss. Every cache write is best effort: an unwritable cache root never
//!   fails a derivation or a digest and degrades to the process-local memo
//!   only. The shared `Hosted::Cache::Manager` owns the persistent records
//!   under the cache root (`LAND_DERIVER_CACHE_DIR`, default `<OS
//!   temp>/land-deriver-cache-v1`), never inside the repository, so a
//!   `Machine::Check` with the cache enabled still writes no repository
//!   artifact and no bespoke key/digest JSON file exists.
//! - **No stale reuse on failure.** Missing/unreadable/non-regular files are
//!   never served from the key cache; `Fingerprint_Of` falls back to the raw
//!   path so the caller receives the same `Input` error as `Fingerprint::Path`.
//!
//! ## Limits
//!
//! - The key cache is only consulted inside a `Machine` fingerprint scope
//!   (`Machine::Key_Of`/`Derive`); calling a domain fingerprint helper directly
//!   always returns the raw bytes.
//! - A `Fingerprint` returned from a cache hit carries no raw bytes
//!   (`As_Bytes()` is empty); callers must not append to it after the helper
//!   returns (any `Bytes`/`Text` call clears the precomputed key).
//! - Persistent records are `Hosted::Cache::Manager` entries (its atomic
//!   temporary-sibling replace); concurrent writers may replace each other's
//!   advisory entries (recomputed on the next miss), never a derivation result.
//!   Key pruning uses the manager's guarded eviction.
//! - The digest cache keys on the lexically absolute path as supplied; a
//!   different spelling of the same file is a separate entry, not a wrong hit.
//! - No benchmark or test code runs during a normal build; tests live in the
//!   dedicated test targets and never touch repository artifacts.

use std::{
	cell::RefCell,
	io,
	path::{Path, PathBuf},
	sync::{Mutex, MutexGuard, OnceLock},
};

use serde::{Deserialize, Serialize};

use super::{Error, Fingerprint, Key};

use crate::Execution::Parallel::Parallel_Map;

pub use crate::Execution::Parallel::Map_Outcome;

pub use crate::Scan::Stamp::Stamp;

use crate::Scan::Stamp::{Feed, Feed_Stamp};

/// Environment variable selecting the incremental cache mode (`off` default).
pub const CACHE_ENV: &str = "LAND_DERIVER_CACHE";

/// Environment variable overriding the persistent cache root.
pub const CACHE_DIR_ENV: &str = "LAND_DERIVER_CACHE_DIR";

/// Environment variable overriding the bounded worker count.
pub const WORKERS_ENV: &str = "LAND_DERIVER_WORKERS";

/// Schema tag of one persistent base-key record (owned by `Cache::Family`).
pub const KEY_RECORD_SCHEMA: &str = crate::Cache::Family::DERIVATION_KEY_SCHEMA;

/// Schema tag of one persistent digest record (owned by `Cache::Family`).
pub const DIGEST_RECORD_SCHEMA: &str =
	crate::Cache::Family::DERIVATION_DIGEST_SCHEMA;

/// Shared-cache namespace of persistent base-key entries (owned by
/// `Cache::Family`).
pub const KEY_CACHE_NAMESPACE: &str =
	crate::Cache::Family::DERIVATION_KEY_NAMESPACE;

/// Shared-cache namespace of persistent file-digest entries (owned by
/// `Cache::Family`).
pub const DIGEST_CACHE_NAMESPACE: &str =
	crate::Cache::Family::DERIVATION_DIGEST_NAMESPACE;

/// Maximum entries kept in the process-local base-key memo.
const KEY_MEMO_BOUND: usize = 1024;

/// Maximum persistent base-key entries kept before oldest-first pruning.
const KEY_FILES_BOUND: usize = 256;

/// Files read per bounded parallel batch while building a raw fingerprint.
const READ_CHUNK: usize = 64;

fn Lock<T>(Value: &Mutex<T>) -> MutexGuard<'_, T> {
	Value.lock().unwrap_or_else(crate::Poison::Recover::Fn)
}

/// Incremental-cache mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
	/// No cache is read or written; the raw path runs unchanged.
	Off,

	/// Metadata-validated reuse of cached base keys and file digests.
	Auto,

	/// Recompute the raw value on every call and compare/repair the cache.
	Verify,
}

impl Mode {
	/// Parse `LAND_DERIVER_CACHE`; anything unrecognised is `Off`.
	pub fn From_Env() -> Mode {
		match crate::Environment::Read::String(CACHE_ENV) {
			Some(Value) => {
				match Value.trim().to_ascii_lowercase().as_str() {
					"auto" | "on" | "1" | "true" | "yes" => Mode::Auto,

					"verify" | "check" => Mode::Verify,

					_ => Mode::Off,
				}
			},

			None => Mode::Off,
		}
	}
}

/// Whether the incremental cache is enabled at all (`Auto` or `Verify`).
pub fn Enabled() -> bool { Mode::From_Env() != Mode::Off }

/// One resolved cache configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
	/// Cache mode.
	pub Mode: Mode,

	/// Persistent cache root; `None` keeps caches process-local.
	pub Root: Option<PathBuf>,

	/// Maximum scoped workers (bounded by `MAX_WORKER_THREADS`).
	pub Workers: usize,
}

impl Policy {
	/// The uncached raw path.
	pub fn Off() -> Self { Policy { Mode: Mode::Off, Root: None, Workers: 1 } }

	/// Read the mode, cache root and worker count from the environment.
	pub fn From_Env() -> Self {
		let Root = match crate::Environment::Read::OS(CACHE_DIR_ENV) {
			Some(Value) if !Value.is_empty() => Some(PathBuf::from(Value)),

			_ => Some(std::env::temp_dir().join("land-deriver-cache-v1")),
		};

		Policy { Mode: Mode::From_Env(), Root, Workers: crate::Execution::Worker::Derivation_Workers() }
	}

	/// An `Auto` policy rooted at `Root` (used by tests and explicit callers).
	pub fn With_Root(Root: impl Into<PathBuf>) -> Self {
		Policy { Mode: Mode::Auto, Root: Some(Root.into()), Workers: crate::Execution::Worker::Derivation_Workers() }
	}

	/// A `Verify` policy rooted at `Root` (audit mode: no speedup).
	pub fn Verify_With_Root(Root: impl Into<PathBuf>) -> Self {
		Policy {
			Mode: Mode::Verify,

			Root: Some(Root.into()),

			Workers: crate::Execution::Worker::Derivation_Workers(),
		}
	}
}

thread_local! {
	static MACHINE_VERSION:RefCell<Option<String>> = const { RefCell::new(None) };
}

/// RAII guard restoring the enclosing machine version when a fingerprint ends.
pub(super) struct Machine_Scope {
	Previous: Option<String>,
}

impl Drop for Machine_Scope {
	fn drop(&mut self) {
		let Previous = self.Previous.take();

		let _ = MACHINE_VERSION.try_with(|Slot| {
			*Slot.borrow_mut() = Previous;
		});
	}
}

/// Enter a machine fingerprint scope for `Version`; the base-key cache is
/// only consulted while a scope is active.
pub(super) fn Enter_Machine(Version: &str) -> Machine_Scope {
	let Previous = MACHINE_VERSION
		.with(|Slot| Slot.borrow_mut().replace(Version.to_string()));

	Machine_Scope { Previous }
}

fn Current_Machine() -> Option<String> {
	MACHINE_VERSION.with(|Slot| Slot.borrow().clone())
}

/// One ordered part of a raw-byte fingerprint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
	/// Literal bytes appended as one length-prefixed part
	/// (`Fingerprint::Bytes`).
	Bytes(Vec<u8>),

	/// One file: an optional label appended as one length-prefixed text part
	/// (`Fingerprint::Text`) followed by the file's raw bytes as one
	/// length-prefixed part (`Fingerprint::Path`).
	File { Label: Option<String>, Path: PathBuf },
}

impl Part {
	/// One length-prefixed UTF-8 text part (`Fingerprint::Text`).
	pub fn Text(Text: &str) -> Self { Part::Bytes(Text.as_bytes().to_vec()) }

	/// One length-prefixed raw byte part (`Fingerprint::Bytes`).
	pub fn Raw(Bytes: &[u8]) -> Self { Part::Bytes(Bytes.to_vec()) }

	/// One little-endian 64-bit integer part (`Fingerprint::U64`).
	pub fn U64(Value: u64) -> Self { Part::Bytes(Value.to_le_bytes().to_vec()) }

	/// One `usize` part as 64 bits (`Fingerprint::Usize`).
	pub fn Usize(Value: usize) -> Self { Part::U64(Value as u64) }

	/// One boolean part as 64 bits (`Fingerprint::Bool`).
	pub fn Bool(Value: bool) -> Self { Part::U64(u64::from(Value)) }

	/// A labelled file: `Text(Label)` then the raw file bytes.
	pub fn Labeled(Label: impl Into<String>, Path: impl Into<PathBuf>) -> Self {
		Part::File { Label: Some(Label.into()), Path: Path.into() }
	}

	/// An unlabelled file: only the raw file bytes.
	pub fn Bare(Path: impl Into<PathBuf>) -> Self {
		Part::File { Label: None, Path: Path.into() }
	}
}

/// Lowercase SHA-256 hex and byte length of one file's raw bytes.
///
/// # Errors
///
/// Returns the underlying I/O error when the file cannot be read.
pub fn File_Digest_IO(Path: &Path) -> io::Result<(String, u64)> {
	File_Digest_Policy(&Policy::From_Env(), Path)
}

/// Lowercase SHA-256 hex and byte length through an explicit policy.
///
/// # Errors
///
/// Returns the underlying I/O error when the file cannot be read.
pub fn File_Digest_With(
	Policy: &Policy,

	Path: &Path,
) -> io::Result<(String, u64)> {
	File_Digest_Policy(Policy, Path)
}

/// `File_Digest_IO` with the `read <path>: <error>` message spelling.
///
/// # Errors
///
/// Returns `read <path>: <error>` when the file cannot be read.
pub fn File_Digest(Path: &Path) -> Result<(String, u64), String> {
	File_Digest_IO(Path)
		.map_err(|Why| format!("read {}: {Why}", Path.display()))
}

/// Retained for callers: persistent records commit through the shared manager
/// on insert, so there are no dirty shards to flush.
pub fn Flush() {}

/// Drop every in-memory entry and remove the persistent cache below `Root`.
///
/// Persistent records live in the shared `Hosted::Cache::Manager` under
/// `Root`; clearing the manager and then the root directory matches the old
/// whole-cache removal while keeping process memos empty.
pub fn Clear(Root: &Path) {
	crate::Scan::File::Clear_Digest_Memo();

	Lock(Key_Memo()).Clear();

	if Root.is_dir() {
		let _ = crate::Scan::File::Persistent_Manager(Root).Clear();
	}

	let _ = std::fs::remove_dir_all(Root);
}

/// The one `Hosted::Scan::File::Digest_Policy` for this module's policy view.
fn Digest_Policy_Of(Policy: &Policy) -> crate::Scan::File::Digest_Policy {
	crate::Scan::File::Digest_Policy {
		Mode: match Policy.Mode {
			Mode::Off => crate::Scan::File::Digest_Mode::Off,

			Mode::Auto => crate::Scan::File::Digest_Mode::Auto,

			Mode::Verify => crate::Scan::File::Digest_Mode::Verify,
		},

		Root: Policy.Root.clone(),
	}
}

fn File_Digest_Policy(
	Policy: &Policy,

	Path: &Path,
) -> io::Result<(String, u64)> {
	crate::Scan::File::Digest_With(&Digest_Policy_Of(Policy), Path)
}

#[derive(Serialize, Deserialize)]
struct Key_Record {
	Schema: String,

	Machine: String,

	Domain: String,

	Version: String,

	Signature: String,

	Key: String,
}

fn Key_Memo() -> &'static Mutex<crate::Cache::Bounded::CacheBounded<String, Key>>
{
	static MEMO: OnceLock<
		Mutex<crate::Cache::Bounded::CacheBounded<String, Key>>,
	> = OnceLock::new();

	MEMO.get_or_init(|| {
		Mutex::new(crate::Cache::Bounded::CacheBounded::New(KEY_MEMO_BOUND))
	})
}

fn Key_Memo_Get(Slot: &String) -> Option<Key> { Lock(Key_Memo()).Get(Slot) }

fn Key_Memo_Put(Slot: String, Value: Key) { Lock(Key_Memo()).Put(Slot, Value); }

fn Slot_Of(
	Machine: &str,

	Domain: &str,

	Version: &str,

	Descriptor: &str,
) -> String {
	format!("{Machine}\u{1f}{Domain}\u{1f}{Version}\u{1f}{Descriptor}")
}

fn Read_Key_Record(
	Root: &Path,

	Slot: &str,

	Machine: &str,

	Domain: &str,

	Version: &str,

	Signature: &str,
) -> Option<Key> {
	let Manager_Key =
		crate::Cache::Family::Derivation_Key(Slot, Signature).ok()?;

	let Record = match crate::Scan::File::Persistent_Manager(Root)
		.Read::<Key_Record>(&Manager_Key)
	{
		crate::Cache::Manager::Read::Hit(Record) => Record,

		_ => return None,
	};

	if Record.Schema != KEY_RECORD_SCHEMA
		|| Record.Machine != Machine
		|| Record.Domain != Domain
		|| Record.Version != Version
		|| Record.Signature != Signature
	{
		return None;
	}

	let Cache_Key = Key(Record.Key);

	match Cache_Key.Is_Canonical() {
		true => Some(Cache_Key),

		false => None,
	}
}

fn Write_Key_Record(
	Root: &Path,

	Slot: &str,

	Machine: &str,

	Domain: &str,

	Version: &str,

	Signature: &str,

	Value: &Key,
) {
	let Ok(Manager_Key) = crate::Cache::Family::Derivation_Key(Slot, Signature)
	else {
		return;
	};

	let Record = Key_Record {
		Schema: KEY_RECORD_SCHEMA.to_string(),

		Machine: Machine.to_string(),

		Domain: Domain.to_string(),

		Version: Version.to_string(),

		Signature: Signature.to_string(),

		Key: Value.As_Str().to_string(),
	};

	let Manager = crate::Scan::File::Persistent_Manager(Root);

	if Manager.Write(&Manager_Key, &Record).is_ok() {
		Prune_Key_Entries(&Manager);
	}
}

/// Keep the persistent base-key entries bounded: when more than
/// `KEY_FILES_BOUND` records exist, evict the oldest manager entries (by
/// `Updated`, name as tie-break) through the shared manager's guarded eviction.
fn Prune_Key_Entries(Manager: &crate::Cache::Manager::Manager) {
	let mut Records: Vec<crate::Cache::Entry::Entry> = Manager
		.Entries()
		.into_iter()
		.filter(|Each| Each.Namespace == KEY_CACHE_NAMESPACE)
		.collect();

	if Records.len() <= KEY_FILES_BOUND {
		return;
	}

	Records.sort_by(|Left, Right| {
		Left.Updated
			.cmp(&Right.Updated)
			.then_with(|| Left.Name.cmp(&Right.Name))
	});

	let Excess = Records.len() - KEY_FILES_BOUND;

	for Each in Records.into_iter().take(Excess) {
		if let Ok(Manager_Key) = Each.Key() {
			let _ = Manager.Evict(&Manager_Key);
		}
	}
}

fn Signature_Of(
	Machine: &str,

	Domain: &str,

	Version: &str,

	Descriptor: &str,

	Parts: &[Part],

	Stamps: &[Stamp],
) -> String {
	let mut Stream = crate::Digest::Stream::DigestStream::New();

	Feed(&mut Stream, b"land.derivation-fingerprint-signature/1");

	Feed(&mut Stream, Machine.as_bytes());

	Feed(&mut Stream, Domain.as_bytes());

	Feed(&mut Stream, Version.as_bytes());

	Feed(&mut Stream, Descriptor.as_bytes());

	Stream.Update(&[u8::from(cfg!(windows))]);

	let mut Ordinal = 0usize;

	for Part in Parts {
		match Part {
			Part::Bytes(Bytes) => {
				Stream.Update(&[0]);

				Feed(&mut Stream, Bytes);
			},

			Part::File { Label, Path } => {
				Stream.Update(&[1]);

				match Label {
					Some(Label) => {
						Stream.Update(&[1]);

						Feed(&mut Stream, Label.as_bytes());
					},

					None => {
						Stream.Update(&[0]);
					},
				}

				Feed(&mut Stream, Path.to_string_lossy().as_bytes());

				if let Some(Stamp) = Stamps.get(Ordinal) {
					Feed_Stamp(&mut Stream, Stamp);
				}

				Ordinal += 1;
			},
		}
	}

	Stream.Finish()
}

/// Build the exact raw fingerprint for `Parts`, reading files in bounded
/// parallel batches and appending them in part order.
fn Build_Raw(
	Parts: &[Part],

	Workers: usize,

	Seed: Option<(&Policy, &[Stamp])>,
) -> Result<Fingerprint, Error> {
	let Total_Files =
		Parts.iter().filter(|Each| matches!(Each, Part::File { .. })).count();

	let Workers =
		Workers.clamp(1, crate::Execution::Topology::MAX_WORKER_THREADS);

	let mut Fp = Fingerprint::New();

	if Total_Files == 0 || Workers <= 1 || Total_Files < 4 {
		let mut Ordinal = 0usize;

		for Part in Parts {
			match Part {
				Part::Bytes(Bytes) => {
					Fp.Bytes(Bytes);
				},

				Part::File { Label, Path } => {
					if let Some(Label) = Label {
						Fp.Text(Label);
					}

					let Bytes = std::fs::read(Path).map_err(|Why| {
						Error::Input(
							"Fingerprint",
							format!("{}: {Why}", Path.display()),
						)
					})?;

					if let Some((Policy, Stamps)) = Seed {
						if let Some(Stamp) = Stamps.get(Ordinal) {
							crate::Scan::File::Seed_Digest(&Digest_Policy_Of(Policy), Path, Stamp, &Bytes);
						}
					}

					Fp.Bytes(&Bytes);

					Ordinal += 1;
				},
			}
		}

		return Ok(Fp);
	}

	let File_Paths: Vec<&PathBuf> = Parts
		.iter()
		.filter_map(|Each| {
			match Each {
				Part::File { Path, .. } => Some(Path),

				_ => None,
			}
		})
		.collect();

	let mut Chunk_Start = 0usize;

	let mut Chunk_End = 0usize;

	let mut Chunk_Reads: Vec<Option<io::Result<Vec<u8>>>> = Vec::new();

	let mut Ordinal = 0usize;

	for Part in Parts {
		match Part {
			Part::Bytes(Bytes) => {
				Fp.Bytes(Bytes);
			},

			Part::File { Label, Path } => {
				if Ordinal >= Chunk_End {
					Chunk_Start = Ordinal;

					Chunk_End = (Ordinal + READ_CHUNK).min(File_Paths.len());

					let Slice = &File_Paths[Chunk_Start..Chunk_End];

					Chunk_Reads = Parallel_Map(Slice, Workers, |_, Each| {
						Some(std::fs::read(Each.as_path()))
					});
				}

				let Read = match Chunk_Reads
					.get_mut(Ordinal - Chunk_Start)
					.and_then(Option::take)
				{
					Some(Read) => Read,

					None => std::fs::read(Path),
				};

				let Bytes = Read.map_err(|Why| {
					Error::Input(
						"Fingerprint",
						format!("{}: {Why}", Path.display()),
					)
				})?;

				if let Some(Label) = Label {
					Fp.Text(Label);
				}

				if let Some((Policy, Stamps)) = Seed {
					if let Some(Stamp) = Stamps.get(Ordinal) {
						crate::Scan::File::Seed_Digest(&Digest_Policy_Of(Policy), Path, Stamp, &Bytes);
					}
				}

				Fp.Bytes(&Bytes);

				Ordinal += 1;
			},
		}
	}

	Ok(Fp)
}

/// Compute (or reuse) the base key of an ordered raw-byte fingerprint using
/// the environment-configured policy.
///
/// # Errors
///
/// Returns the same `Input` error as `Fingerprint::Path` when a file cannot
/// be read.
pub fn Fingerprint_Of(
	Domain: &str,

	Version: &str,

	Descriptor: &str,

	Parts: &[Part],
) -> Result<Fingerprint, Error> {
	Fingerprint_With(&Policy::From_Env(), Domain, Version, Descriptor, Parts)
}

/// Compute (or reuse) the base key of an ordered raw-byte fingerprint.
///
/// `Descriptor` identifies the input/options for cache addressing only and
/// never enters the key or the fingerprint bytes. Inside an active `Machine`
/// fingerprint scope with a non-`Off` policy, a metadata hit returns a
/// `Fingerprint` carrying the cached base key and no bytes; otherwise the raw
/// bytes are built exactly as `Fingerprint::Bytes`/`Text`/`Path` would.
///
/// # Errors
///
/// Returns the same `Input` error as `Fingerprint::Path` when a file cannot
/// be read.
pub fn Fingerprint_With(
	Policy: &Policy,

	Domain: &str,

	Version: &str,

	Descriptor: &str,

	Parts: &[Part],
) -> Result<Fingerprint, Error> {
	let Machine = Current_Machine();

	let Machine = match Machine.as_deref() {
		Some(Value) => Value,

		None => {
			return Build_Raw(Parts, Policy.Workers, None);
		},
	};

	if Policy.Mode == Mode::Off {
		return Build_Raw(Parts, Policy.Workers, None);
	}

	let File_Paths: Vec<&PathBuf> = Parts
		.iter()
		.filter_map(|Each| {
			match Each {
				Part::File { Path, .. } => Some(Path),

				_ => None,
			}
		})
		.collect();

	// Stamp every file; any untrusted or unreadable stamp falls back to the
	// raw path so errors and non-regular inputs behave exactly as uncached.
	let Stamps: Vec<Stamp> = if File_Paths.is_empty() {
		Vec::new()
	} else if Policy.Workers > 1 && File_Paths.len() >= 4 {
		let Collected = Parallel_Map(&File_Paths, Policy.Workers, |_, Each| {
			Stamp::Read(Each.as_path())
		});

		let mut Stamps: Vec<Stamp> = Vec::with_capacity(Collected.len());

		for Each in Collected {
			match Each {
				Ok(Stamp) if Stamp.Is_File && Stamp.Trusted => {
					Stamps.push(Stamp);
				},

				_ => {
					return Build_Raw(Parts, Policy.Workers, None);
				},
			}
		}

		Stamps
	} else {
		let mut Stamps: Vec<Stamp> = Vec::with_capacity(File_Paths.len());

		for Path in &File_Paths {
			match Stamp::Read(Path.as_path()) {
				Ok(Stamp) if Stamp.Is_File && Stamp.Trusted => {
					Stamps.push(Stamp);
				},

				_ => {
					return Build_Raw(Parts, Policy.Workers, None);
				},
			}
		}

		Stamps
	};

	let Signature =
		Signature_Of(Machine, Domain, Version, Descriptor, Parts, &Stamps);

	let Slot = Slot_Of(Machine, Domain, Version, Descriptor);

	let Memo_Slot = format!("{Slot}\u{1f}{Signature}");

	if Policy.Mode == Mode::Auto {
		if let Some(Cached_Key) = Key_Memo_Get(&Memo_Slot) {
			return Ok(Fingerprint {
				Bytes: Vec::new(),

				Precomputed: Some(Cached_Key),
			});
		}

		if let Some(Root) = &Policy.Root {
			if let Some(Cached_Key) = Read_Key_Record(
				Root, &Slot, Machine, Domain, Version, &Signature,
			) {
				Key_Memo_Put(Memo_Slot, Cached_Key.clone());

				return Ok(Fingerprint {
					Bytes: Vec::new(),

					Precomputed: Some(Cached_Key),
				});
			}
		}
	}

	// Miss, or audit mode: build the exact raw fingerprint.
	let mut Fp = Build_Raw(Parts, Policy.Workers, Some((Policy, &Stamps)))?;

	let Raw_Key = Key::Of(&[
		Machine.as_bytes(),
		Domain.as_bytes(),
		Version.as_bytes(),
		Fp.As_Bytes(),
	]);

	Key_Memo_Put(Memo_Slot, Raw_Key.clone());

	if let Some(Root) = &Policy.Root {
		Write_Key_Record(
			Root, &Slot, Machine, Domain, Version, &Signature, &Raw_Key,
		);
	}

	Fp.Precomputed = Some(Raw_Key);

	Ok(Fp)
}
