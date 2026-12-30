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
//! - **Base-key cache.** A process-local bounded memo and one persistent record
//!   per `(MachineVersion, Domain, Version, Descriptor)` under
//!   `<root>/keys/<sha256(slot)>.json` store `(signature, key)`. The signature
//!   is a SHA-256 over the literal fingerprint parts and, for every file part,
//!   its label, path and metadata stamp (`Stamp`: size, mtime, change/ctime,
//!   creation time, file id/inode, volume/device, attributes). Any content,
//!   metadata, option, part-order, version or machine-version change alters the
//!   signature and forces a raw rebuild; the record is then replaced.
//! - **File-digest cache.** `File_Digest_IO(Path)` returns `(lowercase SHA-256
//!   hex, byte length)` of one file's raw bytes. In `Auto` a process-local memo
//!   and a persistent sharded digest map under `<root>/digests/<shard>.json`
//!   (64 fixed shards, bounded in file count) are consulted after stamping the
//!   file; a matching stamp returns the cached digest without reading the file.
//!   On a miss the file is read and hashed and both caches are updated (shards
//!   flush every 32 inserts and on `Flush()`/root switch;
//!   `Machine::Derive`/`Key_Of` flush at the end).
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
//! - **Deterministic parallelism.** `Parallel_Map`/`Parallel_Try_Map` run at
//!   most `Workers` scoped threads over an index cursor and reassemble results
//!   by item index, so aggregation order never depends on scheduling.
//!   `Parallel_Try_Map` stops taking new items after the first error and
//!   returns the lowest-index error; `Cancel` stops admission and yields
//!   `Map_Outcome::Cancelled` when no error was recorded. `Walk_Files` walks
//!   roots with a bounded pool and returns sorted absolute file paths.
//! - **Bounds and failure policy.** The key memo holds at most 1024 entries;
//!   the digest memo at most 262144 entries; the key directory is pruned to 256
//!   records (oldest by mtime) after a write; digest storage is 64 fixed
//!   shards. Every cache read is advisory: a corrupt, undecodable, truncated or
//!   missing record is a miss. Every cache write is best effort: an unwritable
//!   cache root never fails a derivation or a digest and degrades to the
//!   process-local memo only. The cache lives under the OS temp directory (or
//!   `LAND_DERIVER_CACHE_DIR`), never inside the repository, so a
//!   `Machine::Check` with the cache enabled still writes no repository
//!   artifact.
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
//! - The persistent caches have no cross-process lock; concurrent writers
//!   atomically replace records and may drop each other's advisory entries
//!   (recomputed on the next miss), never a derivation result.
//! - The digest cache keys on the lexically absolute path as supplied; a
//!   different spelling of the same file is a separate entry, not a wrong hit.
//! - No benchmark or test code runs during a normal build; tests live in the
//!   dedicated test targets and never touch repository artifacts.

use std::{
	cell::RefCell,
	collections::{HashMap, VecDeque},
	io,
	path::{Path, PathBuf},
	sync::{
		Mutex,
		MutexGuard,
		OnceLock,
		atomic::{AtomicBool, AtomicUsize, Ordering},
	},
};

use serde::{Deserialize, Serialize};

use super::{Error, Fingerprint, Key};

/// Environment variable selecting the incremental cache mode (`off` default).
pub const CACHE_ENV:&str = "LAND_DERIVER_CACHE";

/// Environment variable overriding the persistent cache root.
pub const CACHE_DIR_ENV:&str = "LAND_DERIVER_CACHE_DIR";

/// Environment variable overriding the bounded worker count.
pub const WORKERS_ENV:&str = "LAND_DERIVER_WORKERS";

/// Schema tag of one persistent base-key record.
pub const KEY_RECORD_SCHEMA:&str = "land.derivation-key-cache/1";

/// Schema tag of one persistent digest shard.
pub const DIGEST_RECORD_SCHEMA:&str = "land.derivation-digest-cache/1";

/// Maximum entries kept in the process-local base-key memo.
const KEY_MEMO_BOUND:usize = 1024;

/// Maximum records kept under `<root>/keys` before oldest-first pruning.
const KEY_FILES_BOUND:usize = 256;

/// Maximum entries kept in the process-local digest memo.
const DIGEST_MEMO_BOUND:usize = 262_144;

/// Fixed number of persistent digest shards.
const DIGEST_SHARDS:u8 = 64;

/// Inserts into one digest shard before it is flushed to disk.
const SHARD_FLUSH_EVERY:usize = 32;

/// Files read per bounded parallel batch while building a raw fingerprint.
const READ_CHUNK:usize = 64;

fn Lock<T>(Value:&Mutex<T>) -> MutexGuard<'_, T> {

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

/// Bounded worker count for parallel reads, walks and hashing.
pub fn Workers() -> usize {

	crate::Execution::Worker::Resolve_Environment(
		crate::Execution::Worker::Workload::Derivation,

		crate::Environment::Typed::ReadLandDeriverWorkers(),
	)
}

/// One resolved cache configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {

	/// Cache mode.
	pub Mode:Mode,

	/// Persistent cache root; `None` keeps caches process-local.
	pub Root:Option<PathBuf>,

	/// Maximum scoped workers (bounded by `MAX_WORKER_THREADS`).
	pub Workers:usize,
}

impl Policy {

	/// The uncached raw path.
	pub fn Off() -> Self { Policy { Mode:Mode::Off, Root:None, Workers:1 } }

	/// Read the mode, cache root and worker count from the environment.
	pub fn From_Env() -> Self {
		let Root = match crate::Environment::Read::OS(CACHE_DIR_ENV) {
			Some(Value) if !Value.is_empty() => Some(PathBuf::from(Value)),

			_ => Some(std::env::temp_dir().join("land-deriver-cache-v1")),
		};

		Policy { Mode:Mode::From_Env(), Root, Workers:Workers() }
	}

	/// An `Auto` policy rooted at `Root` (used by tests and explicit callers).
	pub fn With_Root(Root:impl Into<PathBuf>) -> Self {
		Policy { Mode:Mode::Auto, Root:Some(Root.into()), Workers:Workers() }
	}

	/// A `Verify` policy rooted at `Root` (audit mode: no speedup).
	pub fn Verify_With_Root(Root:impl Into<PathBuf>) -> Self {
		Policy { Mode:Mode::Verify, Root:Some(Root.into()), Workers:Workers() }
	}
}

thread_local! {
	static MACHINE_VERSION:RefCell<Option<String>> = const { RefCell::new(None) };
}

/// RAII guard restoring the enclosing machine version when a fingerprint ends.
pub(super) struct Machine_Scope {

	Previous:Option<String>,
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
pub(super) fn Enter_Machine(Version:&str) -> Machine_Scope {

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
	File { Label:Option<String>, Path:PathBuf },
}

impl Part {

	/// One length-prefixed UTF-8 text part (`Fingerprint::Text`).
	pub fn Text(Text:&str) -> Self { Part::Bytes(Text.as_bytes().to_vec()) }

	/// One length-prefixed raw byte part (`Fingerprint::Bytes`).
	pub fn Raw(Bytes:&[u8]) -> Self { Part::Bytes(Bytes.to_vec()) }

	/// One little-endian 64-bit integer part (`Fingerprint::U64`).
	pub fn U64(Value:u64) -> Self { Part::Bytes(Value.to_le_bytes().to_vec()) }

	/// One `usize` part as 64 bits (`Fingerprint::Usize`).
	pub fn Usize(Value:usize) -> Self { Part::U64(Value as u64) }

	/// One boolean part as 64 bits (`Fingerprint::Bool`).
	pub fn Bool(Value:bool) -> Self { Part::U64(u64::from(Value)) }

	/// A labelled file: `Text(Label)` then the raw file bytes.
	pub fn Labeled(Label:impl Into<String>, Path:impl Into<PathBuf>) -> Self {
		Part::File { Label:Some(Label.into()), Path:Path.into() }
	}

	/// An unlabelled file: only the raw file bytes.
	pub fn Bare(Path:impl Into<PathBuf>) -> Self {
		Part::File { Label:None, Path:Path.into() }
	}
}

/// One file's metadata stamp; every field participates in the cache signature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stamp {

	/// File size in bytes.
	pub Size:u64,

	/// Modified time: Unix seconds, or Windows FILETIME ticks (100 ns).
	pub Modified:i64,

	/// Modified time nanoseconds (Unix only; zero on Windows).
	pub Modified_Nanos:u32,

	/// Change time: Unix ctime seconds, or Windows change-time FILETIME ticks.
	pub Change:i64,

	/// Change time nanoseconds (Unix only; zero on Windows).
	pub Change_Nanos:u32,

	/// Creation time: Unix seconds when known, or Windows FILETIME ticks.
	pub Created:i64,

	/// Creation time nanoseconds (Unix only; zero on Windows).
	pub Created_Nanos:u32,

	/// Inode number (Unix) or NTFS file index (Windows).
	pub File_ID:u64,

	/// Device id (Unix) or NTFS volume serial (Windows).
	pub Volume:u64,

	/// Mode bits (Unix) or file attributes (Windows).
	pub Attributes:u32,

	/// Whether the path is a regular file.
	pub Is_File:bool,

	/// Whether the change time was read and the stamp may be trusted.
	pub Trusted:bool,
}

/// Read the metadata stamp of one path.
#[cfg(unix)]
fn Stamp_Of(Path:&Path) -> io::Result<Stamp> {

	use std::os::unix::fs::MetadataExt;

	let Meta = std::fs::metadata(Path)?;

	let Is_File = Meta.is_file();

	let Created = Meta
		.created()
		.ok()
		.map(crate::Time::Unix_Millis::Fn)
		.map(|Millis| (Millis / 1000) as i64)
		.unwrap_or(0);

	Ok(Stamp {
		Size:Meta.len(),

		Modified:Meta.mtime(),

		Modified_Nanos:Meta.mtime_nsec().max(0) as u32,

		Change:Meta.ctime(),

		Change_Nanos:Meta.ctime_nsec().max(0) as u32,

		Created,

		Created_Nanos:0,

		File_ID:Meta.ino(),

		Volume:Meta.dev(),

		Attributes:Meta.mode(),

		Is_File,

		Trusted:Is_File,
	})
}

/// Read the Windows change time (FILETIME ticks) of an open file handle.
#[cfg(windows)]
fn Change_Time(File:&std::fs::File) -> Option<i64> {

	use std::os::windows::io::AsRawHandle;

	#[repr(C)]
	struct File_Basic_Info {
		Creation_Time:i64,

		Last_Access_Time:i64,

		Last_Write_Time:i64,

		Change_Time:i64,

		File_Attributes:u32,
	}

	#[link(name = "kernel32")]
	unsafe extern "system" {
		fn GetFileInformationByHandleEx(
			File:*mut std::ffi::c_void,

			Class:u32,

			Buffer:*mut std::ffi::c_void,

			Size:u32,
		) -> i32;
	}

	let mut Info = File_Basic_Info {
		Creation_Time:0,

		Last_Access_Time:0,

		Last_Write_Time:0,

		Change_Time:0,

		File_Attributes:0,
	};

	// FileBasicInfo is class 0 in FILE_INFO_BY_HANDLE_CLASS.
	let Succeeded = unsafe {
		GetFileInformationByHandleEx(
			File.as_raw_handle() as *mut std::ffi::c_void,

			0,

			&mut Info as *mut File_Basic_Info as *mut std::ffi::c_void,

			std::mem::size_of::<File_Basic_Info>() as u32,
		)
	};

	(Succeeded != 0).then_some(Info.Change_Time)
}

/// Read the Windows NTFS file index and volume serial of an open file handle.
#[cfg(windows)]
fn File_Identity(File:&std::fs::File) -> Option<(u64, u64)> {

	use std::os::windows::io::AsRawHandle;

	#[repr(C)]
	struct File_Time {
		Low:u32,

		High:u32,
	}

	#[repr(C)]
	struct By_Handle_File_Information {
		Attributes:u32,

		Creation_Time:File_Time,

		Last_Access_Time:File_Time,

		Last_Write_Time:File_Time,

		Volume_Serial_Number:u32,

		Size_High:u32,

		Size_Low:u32,

		Number_Of_Links:u32,

		File_Index_High:u32,

		File_Index_Low:u32,
	}

	#[link(name = "kernel32")]
	unsafe extern "system" {
		fn GetFileInformationByHandle(
			File:*mut std::ffi::c_void,

			Information:*mut By_Handle_File_Information,
		) -> i32;
	}

	let mut Info = By_Handle_File_Information {
		Attributes:0,

		Creation_Time:File_Time { Low:0, High:0 },

		Last_Access_Time:File_Time { Low:0, High:0 },

		Last_Write_Time:File_Time { Low:0, High:0 },

		Volume_Serial_Number:0,

		Size_High:0,

		Size_Low:0,

		Number_Of_Links:0,

		File_Index_High:0,

		File_Index_Low:0,
	};

	let Succeeded = unsafe {
		GetFileInformationByHandle(
			File.as_raw_handle() as *mut std::ffi::c_void,

			&mut Info,
		)
	};

	(Succeeded != 0).then(|| {
		let File_ID = (u64::from(Info.File_Index_High) << 32)

			| u64::from(Info.File_Index_Low);

		(File_ID, u64::from(Info.Volume_Serial_Number))
	})
}

/// Read the metadata stamp of one path (Windows: includes the NTFS change
/// time and file identity through an open handle).
#[cfg(windows)]
fn Stamp_Of(Path:&Path) -> io::Result<Stamp> {

	use std::os::windows::fs::MetadataExt;

	let Meta = std::fs::metadata(Path)?;

	let Is_File = Meta.is_file();

	let (Change, File_ID, Volume) = if Is_File {
		match std::fs::File::open(Path) {
			Ok(File) => {
				let Change = Change_Time(&File);

				let (File_ID, Volume) = File_Identity(&File).unwrap_or((0, 0));

				(Change, File_ID, Volume)
			},

			Err(_) => (None, 0, 0),
		}
	} else {
		(None, 0, 0)
	};

	Ok(Stamp {
		Size:Meta.file_size(),

		Modified:Meta.last_write_time() as i64,

		Modified_Nanos:0,

		Change:Change.unwrap_or(0),

		Change_Nanos:0,

		Created:Meta.creation_time() as i64,

		Created_Nanos:0,

		File_ID,

		Volume,

		Attributes:Meta.file_attributes(),

		Is_File,

		Trusted:Change.is_some(),
	})
}

/// Read the metadata stamp of one path (other platforms: untrusted).
#[cfg(not(any(unix, windows)))]
fn Stamp_Of(Path:&Path) -> io::Result<Stamp> {

	let Meta = std::fs::metadata(Path)?;

	let (Modified, Modified_Nanos) = Meta
		.modified()
		.ok()
		.map(|Each| {
			let Nanos = crate::Time::Unix_Nanos::Fn(Each);

			((Nanos / 1_000_000_000) as i64, (Nanos % 1_000_000_000) as u32)
		})
		.unwrap_or((0, 0));

	Ok(Stamp {
		Size:Meta.len(),

		Modified,

		Modified_Nanos,

		Change:0,

		Change_Nanos:0,

		Created:0,

		Created_Nanos:0,

		File_ID:0,

		Volume:0,

		Attributes:0,

		Is_File:Meta.is_file(),

		Trusted:false,
	})
}

fn Normalized_Path(Path:&Path) -> PathBuf {

	std::path::absolute(Path).unwrap_or_else(|_| Path.to_path_buf())
}

fn Raw_Digest(Path:&Path) -> io::Result<(String, u64)> {

	let Bytes = std::fs::read(Path)?;

	let SHA = crate::Digest::Bytes::Fn(&Bytes);

	Ok((SHA, Bytes.len() as u64))
}

/// Lowercase SHA-256 hex and byte length of one file's raw bytes.
///
/// # Errors
///
/// Returns the underlying I/O error when the file cannot be read.
pub fn File_Digest_IO(Path:&Path) -> io::Result<(String, u64)> {

	File_Digest_Policy(&Policy::From_Env(), Path)
}

/// Lowercase SHA-256 hex and byte length through an explicit policy.
///
/// # Errors
///
/// Returns the underlying I/O error when the file cannot be read.
pub fn File_Digest_With(
	Policy:&Policy,

	Path:&Path,
) -> io::Result<(String, u64)> {

	File_Digest_Policy(Policy, Path)
}

/// `File_Digest_IO` with the `read <path>: <error>` message spelling.
///
/// # Errors
///
/// Returns `read <path>: <error>` when the file cannot be read.
pub fn File_Digest(Path:&Path) -> Result<(String, u64), String> {

	File_Digest_IO(Path)
		.map_err(|Why| format!("read {}: {Why}", Path.display()))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Digest_Record {

	#[serde(flatten)]
	Stamp:Stamp,

	SHA256:String,

	Bytes:u64,
}

impl Digest_Record {

	fn Of(Stamp:&Stamp, SHA256:&str, Bytes:u64) -> Self {
		Digest_Record { Stamp:*Stamp, SHA256:SHA256.to_string(), Bytes }
	}
}

#[derive(Serialize, Deserialize)]
struct Shard_File {

	Schema:String,

	Entries:HashMap<String, Digest_Record>,
}

#[derive(Serialize)]
struct Shard_Out<'a> {

	Schema:&'a str,

	Entries:&'a HashMap<String, Digest_Record>,
}

struct Shard_State {

	Entries:HashMap<String, Digest_Record>,

	Dirty:usize,
}

struct Digest_Memo {

	Stamp:Stamp,

	SHA256:String,

	Bytes:u64,
}

struct Digest_State {

	Root:Option<PathBuf>,

	Entries:HashMap<PathBuf, Digest_Memo>,

	Shards:HashMap<u8, Shard_State>,
}

impl Digest_State {

	fn Empty() -> Self {
		Digest_State {
			Root:None,

			Entries:HashMap::new(),

			Shards:HashMap::new(),
		}
	}

	/// Switch to `Root`, flushing dirty shards of the previous root first.
	fn Sync_Root(&mut self, Root:Option<&Path>) {
		if self.Root.as_deref() == Root {
			return;
		}

		if let Some(Old) = self.Root.clone() {
			self.Flush_To(&Old);
		}

		self.Root = Root.map(Path::to_path_buf);

		self.Entries.clear();

		self.Shards.clear();
	}

	fn Ensure_Shard(&mut self, Root:&Path, Shard:u8) {
		if self.Shards.contains_key(&Shard) {
			return;
		}

		let Entries = match std::fs::read_to_string(Shard_Path(Root, Shard)) {
			Ok(Text) => {
				match serde_json::from_str::<Shard_File>(&Text) {
					Ok(File) if File.Schema == DIGEST_RECORD_SCHEMA => {
						File.Entries
					},

					_ => HashMap::new(),
				}
			},

			Err(_) => HashMap::new(),
		};

		self.Shards.insert(Shard, Shard_State { Entries, Dirty:0 });
	}

	fn Insert(
		&mut self,

		File_Path:PathBuf,

		Stamp:&Stamp,

		SHA256:&str,

		Bytes:u64,

		Root:Option<&Path>,
	) {
		if self.Entries.len() >= DIGEST_MEMO_BOUND {
			self.Entries.clear();
		}

		self.Entries.insert(
			File_Path.clone(),

			Digest_Memo { Stamp:*Stamp, SHA256:SHA256.to_string(), Bytes },
		);

		let Some(Root) = Root else {
			return;
		};

		let Shard = Shard_Of(&File_Path);

		self.Ensure_Shard(Root, Shard);

		let Path_Key = File_Path.to_string_lossy().into_owned();

		if let Some(State) = self.Shards.get_mut(&Shard) {
			State
				.Entries
				.insert(Path_Key, Digest_Record::Of(Stamp, SHA256, Bytes));

			State.Dirty += 1;

			if State.Dirty >= SHARD_FLUSH_EVERY {
				Flush_Shard(Root, Shard, State);
			}
		}
	}

	fn Flush_To(&mut self, Root:&Path) {
		for (Shard, State) in self.Shards.iter_mut() {
			if State.Dirty > 0 {
				Flush_Shard(Root, *Shard, State);
			}
		}
	}
}

fn Digest_State() -> &'static Mutex<Digest_State> {

	static STATE:OnceLock<Mutex<Digest_State>> = OnceLock::new();

	STATE.get_or_init(|| Mutex::new(Digest_State::Empty()))
}

fn Shard_Of(Path:&Path) -> u8 {

	let Text = Path.to_string_lossy();

	let Hash = crate::Digest::Bytes::Fn(Text.as_bytes());

	u8::from_str_radix(&Hash[..2], 16).unwrap_or(0) % DIGEST_SHARDS
}

fn Shard_Path(Root:&Path, Shard:u8) -> PathBuf {

	Root.join("digests").join(format!("{Shard:02x}.json"))
}

fn Flush_Shard(Root:&Path, Shard:u8, State:&mut Shard_State) {

	let Ok(Text) = serde_json::to_string(&Shard_Out {
		Schema:DIGEST_RECORD_SCHEMA,

		Entries:&State.Entries,
	}) else {
		// A non-serialisable shard can never be written; stop retrying it on
		// every insert (the in-memory memo still serves this process).
		State.Dirty = 0;

		return;
	};

	// Best effort: a failed write (unwritable/read-only cache root) is
	// advisory. Reset the counter so a failed flush is retried only after the
	// next batch of inserts, never on every insert.
	let _ = crate::File::WriteAtomic::Fn(&Shard_Path(Root, Shard), &Text);

	State.Dirty = 0;
}

/// Flush every dirty digest shard of the current cache root (best effort).
pub fn Flush() {

	let mut State = Lock(Digest_State());

	if let Some(Root) = State.Root.clone() {
		State.Flush_To(&Root);
	}
}

/// Drop every in-memory entry and remove the persistent cache below `Root`.
///
/// Dirty digest shards of the current root are flushed first so a concurrent
/// reader/test that shares the process memo does not lose its pending record.
pub fn Clear(Root:&Path) {

	{
		let mut State = Lock(Digest_State());

		if let Some(Current) = State.Root.clone() {
			State.Flush_To(&Current);
		}

		State.Entries.clear();

		State.Shards.clear();

		State.Root = None;
	}

	{
		let mut Memo = Lock(Key_Memo());

		Memo.Entries.clear();

		Memo.Order.clear();
	}

	let _ = std::fs::remove_dir_all(Root);
}

fn File_Digest_Policy(Policy:&Policy, Path:&Path) -> io::Result<(String, u64)> {

	if Policy.Mode == Mode::Off {
		return Raw_Digest(Path);
	}

	let Stamp = Stamp_Of(Path)?;

	if !Stamp.Is_File || !Stamp.Trusted {
		return Raw_Digest(Path);
	}

	let Path_Key = Normalized_Path(Path);

	// Process-local memo first.
	{
		let mut State = Lock(Digest_State());

		State.Sync_Root(Policy.Root.as_deref());

		if let Some(Entry) = State.Entries.get(&Path_Key) {
			if Entry.Stamp == Stamp && Policy.Mode == Mode::Auto {
				return Ok((Entry.SHA256.clone(), Entry.Bytes));
			}
		}
	}

	// Persistent shard record next.
	if let Some(Root) = &Policy.Root {
		let Shard = Shard_Of(&Path_Key);

		let mut State = Lock(Digest_State());

		State.Sync_Root(Some(Root.as_path()));

		State.Ensure_Shard(Root, Shard);

		let Hit = State
			.Shards
			.get(&Shard)
			.and_then(|Each| {
				Each.Entries.get(&Path_Key.to_string_lossy().into_owned())
			})
			.filter(|Record| {
				Record.Stamp == Stamp
					&& crate::Digest::Is_Canonical::Fn(&Record.SHA256)
			})
			.map(|Record| (Record.SHA256.clone(), Record.Bytes));

		if let Some((SHA256, Bytes)) = Hit {
			if State.Entries.len() >= DIGEST_MEMO_BOUND {
				State.Entries.clear();
			}

			State.Entries.insert(
				Path_Key.clone(),

				Digest_Memo { Stamp, SHA256:SHA256.clone(), Bytes },
			);

			if Policy.Mode == Mode::Auto {
				return Ok((SHA256, Bytes));
			}
		}
	}

	// Miss (or audit mode): read and hash the file.
	let (SHA256, Bytes) = Raw_Digest(Path)?;

	{
		let mut State = Lock(Digest_State());

		if Policy.Root.is_some() {
			State.Sync_Root(Policy.Root.as_deref());
		}

		State.Insert(Path_Key, &Stamp, &SHA256, Bytes, Policy.Root.as_deref());
	}

	Ok((SHA256, Bytes))
}

/// Seed the digest cache from bytes already read for a raw fingerprint.
fn Seed_Digest(Policy:&Policy, Path:&Path, Stamp:&Stamp, Bytes:&[u8]) {

	if Policy.Mode == Mode::Off || !Stamp.Is_File || !Stamp.Trusted {
		return;
	}

	let Path_Key = Normalized_Path(Path);

	{
		let State = Lock(Digest_State());

		if let Some(Entry) = State.Entries.get(&Path_Key) {
			if Entry.Stamp == *Stamp {
				return;
			}
		}
	}

	let SHA256 = crate::Digest::Bytes::Fn(Bytes);

	let mut State = Lock(Digest_State());

	if Policy.Root.is_some() {
		State.Sync_Root(Policy.Root.as_deref());
	}

	State.Insert(
		Path_Key,

		Stamp,

		&SHA256,

		Bytes.len() as u64,

		Policy.Root.as_deref(),
	);
}

#[derive(Serialize, Deserialize)]
struct Key_Record {

	Schema:String,

	Machine:String,

	Domain:String,

	Version:String,

	Signature:String,

	Key:String,
}

struct Key_Memo {

	Entries:HashMap<String, Key>,

	Order:VecDeque<String>,
}

fn Key_Memo() -> &'static Mutex<Key_Memo> {

	static MEMO:OnceLock<Mutex<Key_Memo>> = OnceLock::new();

	MEMO.get_or_init(|| {
		Mutex::new(Key_Memo { Entries:HashMap::new(), Order:VecDeque::new() })
	})
}

fn Key_Memo_Get(Slot:&str) -> Option<Key> {

	Lock(Key_Memo()).Entries.get(Slot).cloned()
}

fn Key_Memo_Put(Slot:String, Value:Key) {

	let mut Memo = Lock(Key_Memo());

	if Memo.Entries.contains_key(&Slot) {
		return;
	}

	while Memo.Order.len() >= KEY_MEMO_BOUND {
		match Memo.Order.pop_front() {
			Some(Old) => {
				Memo.Entries.remove(&Old);
			},

			None => break,
		}
	}

	Memo.Order.push_back(Slot.clone());

	Memo.Entries.insert(Slot, Value);
}

fn Slot_Of(Machine:&str, Domain:&str, Version:&str, Descriptor:&str) -> String {

	format!("{Machine}\u{1f}{Domain}\u{1f}{Version}\u{1f}{Descriptor}")
}

fn Key_Record_Path(Root:&Path, Slot:&str) -> PathBuf {

	Root.join("keys")
		.join(format!("{}.json", crate::Digest::Bytes::Fn(Slot.as_bytes())))
}

fn Read_Key_Record(
	Root:&Path,

	Slot:&str,

	Machine:&str,

	Domain:&str,

	Version:&str,

	Signature:&str,
) -> Option<Key> {

	let Text = std::fs::read_to_string(Key_Record_Path(Root, Slot)).ok()?;

	let Record:Key_Record = serde_json::from_str(&Text).ok()?;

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
	Root:&Path,

	Slot:&str,

	Machine:&str,

	Domain:&str,

	Version:&str,

	Signature:&str,

	Value:&Key,
) {

	let Record = Key_Record {
		Schema:KEY_RECORD_SCHEMA.to_string(),

		Machine:Machine.to_string(),

		Domain:Domain.to_string(),

		Version:Version.to_string(),

		Signature:Signature.to_string(),

		Key:Value.As_Str().to_string(),
	};

	let Ok(Text) = serde_json::to_string(&Record) else {
		return;
	};

	if crate::File::WriteAtomic::Fn(&Key_Record_Path(Root, Slot), &Text).is_ok()

	{
		Prune_Key_Dir(&Root.join("keys"));
	}
}

/// Keep the key directory bounded: when it exceeds `KEY_FILES_BOUND` records,
/// delete the oldest files (by mtime) until only the bound remains.
fn Prune_Key_Dir(Directory:&Path) {

	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	let mut Files:Vec<(std::time::SystemTime, PathBuf)> = Vec::new();

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.extension().and_then(|Each| Each.to_str()) != Some("json") {
			continue;
		}

		let Modified = Entry
			.metadata()
			.and_then(|Each| Each.modified())
			.unwrap_or(std::time::UNIX_EPOCH);

		Files.push((Modified, Path));
	}

	if Files.len() <= KEY_FILES_BOUND {
		return;
	}

	Files.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	let Excess = Files.len() - KEY_FILES_BOUND;

	for (_, Path) in Files.into_iter().take(Excess) {
		let _ = std::fs::remove_file(Path);
	}
}

fn Feed(Stream:&mut crate::Digest::Stream::Struct, Bytes:&[u8]) {

	Stream.Update(&(Bytes.len() as u64).to_le_bytes());

	Stream.Update(Bytes);
}

fn Feed_I64(Stream:&mut crate::Digest::Stream::Struct, Value:i64) {

	Stream.Update(&(Value as u64).to_le_bytes());
}

fn Feed_U32(Stream:&mut crate::Digest::Stream::Struct, Value:u32) {

	Stream.Update(&Value.to_le_bytes());
}

fn Feed_Stamp(Stream:&mut crate::Digest::Stream::Struct, Stamp:&Stamp) {

	Stream.Update(&[u8::from(Stamp.Is_File), u8::from(Stamp.Trusted)]);

	Stream.Update(&Stamp.Size.to_le_bytes());

	Feed_I64(Stream, Stamp.Modified);

	Feed_U32(Stream, Stamp.Modified_Nanos);

	Feed_I64(Stream, Stamp.Change);

	Feed_U32(Stream, Stamp.Change_Nanos);

	Feed_I64(Stream, Stamp.Created);

	Feed_U32(Stream, Stamp.Created_Nanos);

	Stream.Update(&Stamp.File_ID.to_le_bytes());

	Stream.Update(&Stamp.Volume.to_le_bytes());

	Feed_U32(Stream, Stamp.Attributes);
}

fn Signature_Of(
	Machine:&str,

	Domain:&str,

	Version:&str,

	Descriptor:&str,

	Parts:&[Part],

	Stamps:&[Stamp],
) -> String {

	let mut Stream = crate::Digest::Stream::Struct::New();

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
	Parts:&[Part],

	Workers:usize,

	Seed:Option<(&Policy, &[Stamp])>,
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
							Seed_Digest(Policy, Path, Stamp, &Bytes);
						}
					}

					Fp.Bytes(&Bytes);

					Ordinal += 1;
				},
			}
		}

		return Ok(Fp);
	}

	let File_Paths:Vec<&PathBuf> = Parts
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

	let mut Chunk_Reads:Vec<Option<io::Result<Vec<u8>>>> = Vec::new();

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
						Seed_Digest(Policy, Path, Stamp, &Bytes);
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
	Domain:&str,

	Version:&str,

	Descriptor:&str,

	Parts:&[Part],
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
	Policy:&Policy,

	Domain:&str,

	Version:&str,

	Descriptor:&str,

	Parts:&[Part],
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

	let File_Paths:Vec<&PathBuf> = Parts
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
	let Stamps:Vec<Stamp> = if File_Paths.is_empty() {
		Vec::new()
	} else if Policy.Workers > 1 && File_Paths.len() >= 4 {
		let Collected = Parallel_Map(&File_Paths, Policy.Workers, |_, Each| {
			Stamp_Of(Each.as_path())
		});

		let mut Stamps:Vec<Stamp> = Vec::with_capacity(Collected.len());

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
		let mut Stamps:Vec<Stamp> = Vec::with_capacity(File_Paths.len());

		for Path in &File_Paths {
			match Stamp_Of(Path.as_path()) {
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
				Bytes:Vec::new(),

				Precomputed:Some(Cached_Key),
			});
		}

		if let Some(Root) = &Policy.Root {
			if let Some(Cached_Key) = Read_Key_Record(
				Root, &Slot, Machine, Domain, Version, &Signature,
			) {
				Key_Memo_Put(Memo_Slot, Cached_Key.clone());

				return Ok(Fingerprint {
					Bytes:Vec::new(),

					Precomputed:Some(Cached_Key),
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

/// Outcome of one cancellable ordered parallel map.
#[derive(Debug)]
pub enum Map_Outcome<R, E> {

	/// Every item produced a value, in item order.
	Completed(Vec<R>),

	/// An item failed; the lowest-index error is returned.
	Failed(E),

	/// Admission was cancelled before every item ran.
	Cancelled,
}

/// Run `Work` over `Items` with at most `Workers` scoped threads; results are
/// returned in item order regardless of scheduling.
pub fn Parallel_Map<T, R>(
	Items:&[T],

	Workers:usize,

	Work:impl Fn(usize, &T) -> R + Sync,
) -> Vec<R>
where
	T: Sync,

	R: Send, {

	let Count = Items.len();

	let Workers = Workers
		.clamp(1, crate::Execution::Topology::MAX_WORKER_THREADS)
		.min(Count.max(1));

	if Workers <= 1 || Count <= 1 {
		return (0..Count).map(|Index| Work(Index, &Items[Index])).collect();
	}

	let Next = AtomicUsize::new(0);

	let Collected:Mutex<Vec<(usize, R)>> =
		Mutex::new(Vec::with_capacity(Count));

	std::thread::scope(|Scope| {
		for _ in 0..Workers {
			Scope.spawn(|| {
				loop {
					let Index = Next.fetch_add(1, Ordering::Relaxed);

					if Index >= Count {
						break;
					}

					let Value = Work(Index, &Items[Index]);

					Lock(&Collected).push((Index, Value));
				}
			});
		}
	});

	let mut Ordered:Vec<Option<R>> = (0..Count).map(|_| None).collect();

	for (Index, Value) in
		Collected.into_inner().unwrap_or_else(|Each| Each.into_inner())

	{
		if let Some(Slot) = Ordered.get_mut(Index) {
			*Slot = Some(Value);
		}
	}

	Ordered
		.into_iter()
		.enumerate()
		.map(|(Index, Value)| {
			match Value {
				Some(Value) => Value,

				None => Work(Index, &Items[Index]),
			}
		})
		.collect()
}

/// Run `Work` over `Items` with at most `Workers` scoped threads, results in
/// item order. The first error (lowest index) stops admission of new items
/// and is returned; `Cancel` stops admission and yields `Cancelled` when no
/// error was recorded.
pub fn Parallel_Try_Map<T, R, E>(
	Items:&[T],

	Workers:usize,

	Work:impl Fn(usize, &T) -> Result<R, E> + Sync,

	Cancel:Option<&AtomicBool>,
) -> Map_Outcome<R, E>
where
	T: Sync,

	R: Send,

	E: Send, {

	let Count = Items.len();

	let Cancelled = || Cancel.is_some_and(|Flag| Flag.load(Ordering::Relaxed));

	if Cancelled() {
		return Map_Outcome::Cancelled;
	}

	let Workers = Workers
		.clamp(1, crate::Execution::Topology::MAX_WORKER_THREADS)
		.min(Count.max(1));

	if Workers <= 1 || Count <= 1 {
		let mut Out = Vec::with_capacity(Count);

		for Index in 0..Count {
			if Cancelled() {
				return Map_Outcome::Cancelled;
			}

			match Work(Index, &Items[Index]) {
				Ok(Value) => Out.push(Value),

				Err(Why) => return Map_Outcome::Failed(Why),
			}
		}

		return Map_Outcome::Completed(Out);
	}

	let Next = AtomicUsize::new(0);

	let Stop = AtomicBool::new(false);

	let Collected:Mutex<Vec<(usize, Result<R, E>)>> =
		Mutex::new(Vec::with_capacity(Count));

	std::thread::scope(|Scope| {
		for _ in 0..Workers {
			Scope.spawn(|| {
				loop {
					if Stop.load(Ordering::Relaxed) || Cancelled() {
						break;
					}

					let Index = Next.fetch_add(1, Ordering::Relaxed);

					if Index >= Count {
						break;
					}

					let Value = Work(Index, &Items[Index]);

					if Value.is_err() {
						Stop.store(true, Ordering::Relaxed);
					}

					Lock(&Collected).push((Index, Value));
				}
			});
		}
	});

	let mut Ordered:Vec<Option<Result<R, E>>> =
		(0..Count).map(|_| None).collect();

	for (Index, Value) in
		Collected.into_inner().unwrap_or_else(|Each| Each.into_inner())

	{
		if let Some(Slot) = Ordered.get_mut(Index) {
			*Slot = Some(Value);
		}
	}

	// Lowest-index error wins, deterministically.
	for Slot in Ordered.iter_mut() {
		if Slot.as_ref().is_some_and(|Each| Each.is_err()) {
			if let Some(Err(Why)) = Slot.take() {
				return Map_Outcome::Failed(Why);
			}
		}
	}

	if Cancelled() {
		return Map_Outcome::Cancelled;
	}

	let mut Out:Vec<R> = Vec::with_capacity(Count);

	for (Index, Value) in Ordered.into_iter().enumerate() {
		match Value {
			Some(Ok(Value)) => Out.push(Value),

			Some(Err(Why)) => return Map_Outcome::Failed(Why),

			None => {
				// A slot can only be missing after cancellation or a stop
				// caused by an error already returned above; finish it
				// sequentially so no item is silently dropped.
				match Work(Index, &Items[Index]) {
					Ok(Value) => Out.push(Value),

					Err(Why) => return Map_Outcome::Failed(Why),
				}
			},
		}
	}

	Map_Outcome::Completed(Out)
}

fn Visit_Directories(
	Queue:&Mutex<Vec<PathBuf>>,

	Out:&Mutex<Vec<PathBuf>>,

	Follow_Links:bool,
) {

	loop {
		let Directory = { Lock(Queue).pop() };

		let Some(Directory) = Directory else {
			break;
		};

		let Ok(Entries) = std::fs::read_dir(&Directory) else {
			continue;
		};

		let mut Found_Files:Vec<PathBuf> = Vec::new();

		let mut Found_Dirs:Vec<PathBuf> = Vec::new();

		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if Follow_Links {
				if Path.is_dir() {
					Found_Dirs.push(Path);
				} else if Path.is_file() {
					Found_Files.push(Path);
				}
			} else {
				match Entry.file_type() {
					Ok(Kind) if Kind.is_dir() => Found_Dirs.push(Path),

					Ok(Kind) if Kind.is_file() => Found_Files.push(Path),

					_ => {},
				}
			}
		}

		if !Found_Files.is_empty() {
			Lock(Out).extend(Found_Files);
		}

		if !Found_Dirs.is_empty() {
			Lock(Queue).extend(Found_Dirs);
		}
	}
}

/// Walk every file below `Roots` with at most `Workers` scoped threads and
/// return the sorted absolute file paths (unreadable directories are skipped,
/// never an error). `Follow_Links` matches `Path::is_dir`/`is_file`
/// (symlinks followed) when true and walkdir's default (symlinks skipped)
/// when false.
pub fn Walk_Files(
	Roots:&[PathBuf],

	Follow_Links:bool,

	Workers:usize,
) -> Vec<PathBuf> {

	let Queue:Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

	let Out:Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

	{
		let mut Pending = Lock(&Queue);

		let mut Found = Lock(&Out);

		for Root in Roots {
			if Follow_Links {
				if Root.is_file() {
					Found.push(Root.clone());
				} else if Root.is_dir() {
					Pending.push(Root.clone());
				}
			} else {
				match std::fs::symlink_metadata(Root) {
					Ok(Meta) if Meta.is_dir() => Pending.push(Root.clone()),

					Ok(Meta) if Meta.is_file() => Found.push(Root.clone()),

					_ => {},
				}
			}
		}
	}

	let Workers =
		Workers.clamp(1, crate::Execution::Topology::MAX_WORKER_THREADS);

	if Workers <= 1 {
		Visit_Directories(&Queue, &Out, Follow_Links);
	} else {
		std::thread::scope(|Scope| {
			for _ in 0..Workers {
				Scope.spawn(|| {
					Visit_Directories(&Queue, &Out, Follow_Links);
				});
			}
		});
	}

	let mut Files = Out.into_inner().unwrap_or_else(|Each| Each.into_inner());

	Files.sort();

	Files
}
