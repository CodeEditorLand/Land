//! # Hosted::Scan::File: stamp-validated per-file digest, text and parsed metadata
//!
//! ## Contract
//!
//! - `Digest(Path) -> io::Result<(String, u64)>`: lowercase SHA-256 hex and
//!   byte length of one file's raw bytes; identical to `Hosted::Digest::Bytes`
//!   over the file bytes. A cold read streams the file in bounded chunks
//!   through `Hosted::Digest::Stream::Read` and never buffers the whole file. A
//!   trusted unchanged `Stamp` returns the cached digest (or derives it from
//!   cached UTF-8 text without reading the file again).
//! - `Digest_With(Policy, Path) -> io::Result<(String, u64)>`: the same
//!   metadata-validated digest through an explicit `Digest_Policy` (`Mode`
//!   `Off` hashes the raw path, `Auto` reuses a process memo and one persistent
//!   `Hosted::Cache::Manager` entry per normalized path in namespace
//!   `derivation-digest` under schema `land.derivation-digest-cache/1` with the
//!   path text as name and its `Digest::Bytes` as source, `Verify` recomputes
//!   and repairs); a record is reused only while the stamp matches and its
//!   SHA-256 is canonical. `Digest_For_Root(Root, Path)` applies that policy
//!   with `Mode::Auto` rooted at the shared `Cache::Layout::Kind::Scan` family
//!   directory when `Hosted::Cache::Enabled::Fn` is on, and `Digest` otherwise;
//!   both return the identical digest and I/O error contract.
//! - `Digest_Mode`/`Digest_Policy`: the optional persistent policy of the one
//!   file-digest engine; `Seed_Digest` seeds the cache from bytes already read
//!   for a raw fingerprint and `Clear_Digest_Memo` drops only the process memo
//!   and its root binding.
//! - `Text(Path) -> io::Result<Arc<str>>`: the file's UTF-8 text (the same
//!   `read_to_string` contract); a trusted unchanged `Stamp` returns the cached
//!   text without reading the file.
//! - `Parsed(Kind, Path, Parse) -> io::Result<Arc<T>>`: the typed parsed
//!   metadata of one file; on a trusted unchanged `Stamp` the cached value for
//!   `(Kind, path)` is returned without reading or parsing again. A process
//!   miss consults the bound persistent shared cache (`Hosted::Scan::Cache::
//!   Persistent`, `Hosted::Cache::Manager` namespace `collector-scan`) under
//!   the file's stamp digest before reading text and running `Parse`; a hit
//!   fills the process cache, a miss/stale/corrupt record recomputes and writes
//!   the new value. `T` is serializable so parsed rows (TOML/JSON/TS/source AST
//!   rows) persist across runs; `Kind` is a stable static tag unique to the
//!   producer's value type.
//! - A record is used only when `Stamp.Is_File && Stamp.Trusted` and every
//!   stamp field equals the cached one; untrusted or changed paths are always
//!   recomputed and never cached. A changed file gets a new stamp digest, so
//!   only its own persistent parsed row goes stale; removed files are simply
//!   never queried and their old rows stay bounded by the shared cache limits.
//! - `MUST` return the underlying I/O error unchanged when a read or stamp
//!   fails; a cached hit never masks a changed or removed file.
//! - `MUST` count every decision in `Hosted::Scan::Metrics`.
//!
//! ## Limits
//!
//! - The process cache (`Cache`) is bounded by record count; the persistent
//!   cache is bounded by the shared `LAND_SCAN_CACHE_*` limits and is only used
//!   when a collector bound a root through `Hosted::Scan::Cache::Bind`.
//! - The persistent-policy memo (`Digest_State`) is a bounded least-recently-
//!   used `Hosted::Cache::Bounded` map keyed by the lexically absolute path;
//!   the `Cache` process map stays insertion-order bounded and is never forced
//!   onto that LRU memo.
//! - `Parsed` stores the first value produced for `(Kind, path)` at that stamp;
//!   two callers sharing one `Kind` must parse with the same value type.

use std::{
	io,
	path::{Path, PathBuf},
	sync::{
		Arc,
		Mutex,
		MutexGuard,
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};

use crate::Scan::Stamp::Stamp;

fn Count(Counter: &AtomicU64) { Counter.fetch_add(1, Ordering::Relaxed); }

/// Lowercase SHA-256 hex digest and byte length of one file.
pub fn Digest(Path: &Path) -> io::Result<(String, u64)> {
	let Stamp = Stamp::Read(Path)?;

	let Trusted = Stamp.Is_File && Stamp.Trusted;

	if Trusted {
		let Cached = {
			let State = super::Cache::Lock();

			match State.Files.get(Path) {
				Some(Record) if Record.Stamp == Stamp => {
					match (&Record.SHA256, &Record.Text) {
						(Some(SHA256), _) => {
							Some((Some(SHA256.clone()), None, Record.Size))
						},

						(None, Some(Text)) => {
							Some((None, Some(Text.clone()), Record.Size))
						},

						_ => None,
					}
				},

				_ => None,
			}
		};

		match Cached {
			Some((Some(SHA256), _, Size)) => {
				Count(&super::Metrics::Shared().File_Hits);

				return Ok((SHA256, Size));
			},

			Some((None, Some(Text), _)) => {
				let SHA256 = crate::Digest::Bytes::Fn(Text.as_bytes());

				let Size = Text.len() as u64;

				let mut State = super::Cache::Lock();

				if let Some(Record) = State.Files.get_mut(Path) {
					if Record.Stamp == Stamp {
						Record.SHA256 = Some(SHA256.clone());
					}
				}

				Count(&super::Metrics::Shared().File_Hits);

				return Ok((SHA256, Size));
			},

			_ => {},
		}
	}

	Count(&super::Metrics::Shared().File_Misses);

	let (SHA256, Size) = crate::Digest::Stream::Read(Path)?;

	if Trusted {
		let mut State = super::Cache::Lock();

		let Text = State
			.Files
			.get(Path)
			.filter(|Record| Record.Stamp == Stamp)
			.and_then(|Record| Record.Text.clone());

		super::Cache::Put_File(
			&mut State,
			Path.to_path_buf(),
			super::Cache::File_Record {
				Stamp,

				Size,

				SHA256: Some(SHA256.clone()),

				Text,
			},
		);
	}

	Ok((SHA256, Size))
}

/// The UTF-8 text of one file, cached by stamp.
pub fn Text(Path: &Path) -> io::Result<Arc<str>> {
	let Stamp = Stamp::Read(Path)?;

	let Trusted = Stamp.Is_File && Stamp.Trusted;

	if Trusted {
		let State = super::Cache::Lock();

		if let Some(Record) = State.Files.get(Path) {
			if Record.Stamp == Stamp {
				if let Some(Text) = Record.Text.clone() {
					Count(&super::Metrics::Shared().Text_Hits);

					return Ok(Text);
				}
			}
		}
	}

	Count(&super::Metrics::Shared().Text_Misses);

	let Text: String = std::fs::read_to_string(Path)?;

	let Text: Arc<str> = Arc::from(Text.as_str());

	if Trusted {
		let mut State = super::Cache::Lock();

		let (SHA256, Size) = {
			match State.Files.get(Path) {
				Some(Record) if Record.Stamp == Stamp => {
					(Record.SHA256.clone(), Record.Size)
				},

				_ => (None, Text.len() as u64),
			}
		};

		super::Cache::Put_File(
			&mut State,
			Path.to_path_buf(),
			super::Cache::File_Record {
				Stamp,

				Size,

				SHA256,

				Text: Some(Text.clone()),
			},
		);
	}

	Ok(Text)
}

/// Parsed metadata of one file, cached by `(Kind, path)` and stamp.
pub fn Parsed<T>(
	Kind: &'static str,

	Path: &Path,

	Parse: impl FnOnce(&str) -> T,
) -> io::Result<Arc<T>>
where
	T: serde::Serialize + serde::de::DeserializeOwned + Send + Sync + 'static, {
	let Stamp = Stamp::Read(Path)?;

	let Trusted = Stamp.Is_File && Stamp.Trusted;

	let Key = (Kind, Path.to_path_buf());

	if Trusted {
		let State = super::Cache::Lock();

		if let Some(Record) = State.Parsed.get(&Key) {
			if Record.Stamp == Stamp {
				if let Ok(Value) = Record.Value.clone().downcast::<T>() {
					Count(&super::Metrics::Shared().Parsed_Hits);

					return Ok(Value);
				}
			}
		}
	}

	Count(&super::Metrics::Shared().Parsed_Misses);

	if Trusted {
		super::Cache::Ensure_Bound(Path);
	}

	let Persistent = if Trusted { super::Cache::Persistent() } else { None };

	let Persistent_Key = match &Persistent {
		Some(_) => {
			let Source = super::Cache::Source_Of(&Stamp);

			match crate::Cache::Family::Scan_Parsed(
				Kind,
				&Path.to_string_lossy(),
				&Source,
			) {
				Ok(Key) => Some(Key),

				Err(_) => {
					Count(&super::Metrics::Shared().Parsed_Errors);

					None
				},
			}
		},

		None => None,
	};

	if let (Some(Manager), Some(Key)) = (&Persistent, &Persistent_Key) {
		match Manager.Read::<T>(Key) {
			crate::Cache::Manager::Read::Hit(Value) => {
				Count(&super::Metrics::Shared().Parsed_Persisted_Hits);

				let Value: Arc<T> = Arc::new(Value);

				let mut State = super::Cache::Lock();

				super::Cache::Put_Parsed(
					&mut State,
					(Kind, Path.to_path_buf()),
					super::Cache::Parsed_Record { Stamp, Value: Value.clone() },
				);

				return Ok(Value);
			},

			crate::Cache::Manager::Read::Miss
			| crate::Cache::Manager::Read::Stale
			| crate::Cache::Manager::Read::Corrupt => {
				Count(&super::Metrics::Shared().Parsed_Persisted_Misses);
			},
		}
	}

	let Text = Text(Path)?;

	let Value: Arc<T> = Arc::new(Parse(&Text));

	if Trusted {
		let mut State = super::Cache::Lock();

		super::Cache::Put_Parsed(
			&mut State,
			Key,
			super::Cache::Parsed_Record { Stamp, Value: Value.clone() },
		);

		if let (Some(Manager), Some(Key)) = (&Persistent, &Persistent_Key) {
			match Manager.Write(Key, Value.as_ref()) {
				Ok(()) => Count(&super::Metrics::Shared().Parsed_Writes),

				Err(_) => Count(&super::Metrics::Shared().Parsed_Errors),
			}
		}
	}

	Ok(Value)
}

/// Maximum entries kept in the process-local persistent-policy digest memo.
const DIGEST_MEMO_BOUND: usize = 262_144;

/// Incremental digest-cache mode of the persistent digest policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Digest_Mode {
	/// No cache is read or written; the raw path runs unchanged.
	Off,

	/// Metadata-validated reuse of cached file digests.
	Auto,

	/// Recompute the raw digest on every call and compare/repair the cache.
	Verify,
}

/// Optional persistent digest-cache policy: mode plus cache root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Digest_Policy {
	/// Cache mode.
	pub Mode: Digest_Mode,

	/// Persistent cache root; `None` keeps the memo process-local.
	pub Root: Option<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct Digest_Record {
	#[serde(flatten)]
	Stamp: Stamp,

	SHA256: String,

	Bytes: u64,
}

impl Digest_Record {
	fn Of(Stamp: &Stamp, SHA256: &str, Bytes: u64) -> Self {
		Digest_Record { Stamp: *Stamp, SHA256: SHA256.to_string(), Bytes }
	}
}

#[derive(Clone)]
struct Digest_Memo {
	Stamp: Stamp,

	SHA256: String,

	Bytes: u64,
}

struct Digest_State {
	Root: Option<PathBuf>,

	Entries: crate::Cache::Bounded::CacheBounded<PathBuf, Digest_Memo>,
}

impl Digest_State {
	fn Empty() -> Self {
		Digest_State {
			Root: None,

			Entries: crate::Cache::Bounded::CacheBounded::New(
				DIGEST_MEMO_BOUND,
			),
		}
	}

	/// Switch to `Root`, clearing the process-local memo of the previous root.
	fn Sync_Root(&mut self, Root: Option<&Path>) {
		if self.Root.as_deref() == Root {
			return;
		}

		self.Root = Root.map(Path::to_path_buf);

		self.Entries.Clear();
	}

	fn Insert(
		&mut self,

		File_Path: PathBuf,

		Stamp: &Stamp,

		SHA256: &str,

		Bytes: u64,

		Root: Option<&Path>,
	) {
		self.Entries.Put(
			File_Path.clone(),

			Digest_Memo { Stamp: *Stamp, SHA256: SHA256.to_string(), Bytes },
		);

		let Some(Root) = Root else {
			return;
		};

		let Ok(Manager_Key) = crate::Cache::Family::Derivation_Digest(&File_Path)
		else {
			return;
		};

		let Record = Digest_Record::Of(Stamp, SHA256, Bytes);

		let _ = Persistent_Manager(Root).Write(&Manager_Key, &Record);
	}
}

fn Digest_State() -> &'static Mutex<Digest_State> {
	static STATE: OnceLock<Mutex<Digest_State>> = OnceLock::new();

	STATE.get_or_init(|| Mutex::new(Digest_State::Empty()))
}

fn Lock<T>(Value: &Mutex<T>) -> MutexGuard<'_, T> {
	Value.lock().unwrap_or_else(crate::Poison::Recover::Fn)
}

/// The shared cache manager for one persistent cache root.
pub(crate) fn Persistent_Manager(Root: &Path) -> crate::Cache::Manager::Manager {
	crate::Cache::Manager::Manager::New(
		Root,
		crate::Cache::Policy::CachePolicyRow::Persistent(),
	)
}

/// Drop the process-local persistent-policy digest memo and its root binding.
pub fn Clear_Digest_Memo() {
	let mut State = Lock(Digest_State());

	State.Entries.Clear();

	State.Root = None;
}

fn Normalized_Path(Path: &Path) -> PathBuf {
	std::path::absolute(Path).unwrap_or_else(|_| Path.to_path_buf())
}

fn Raw_Digest(Path: &Path) -> io::Result<(String, u64)> {
	crate::Digest::Stream::Read(Path)
}

/// Lowercase SHA-256 hex and byte length of one file through an explicit
/// process-local or persistent digest policy.
///
/// # Errors
///
/// Returns the underlying I/O error when the file cannot be read.
pub fn Digest_With(
	Policy: &Digest_Policy,

	Path: &Path,
) -> io::Result<(String, u64)> {
	if Policy.Mode == Digest_Mode::Off {
		return Raw_Digest(Path);
	}

	let Stamp = Stamp::Read(Path)?;

	if !Stamp.Is_File || !Stamp.Trusted {
		return Raw_Digest(Path);
	}

	let Path_Key = Normalized_Path(Path);

	// Process-local bounded memo first.
	{
		let mut State = Lock(Digest_State());

		State.Sync_Root(Policy.Root.as_deref());

		if let Some(Entry) = State.Entries.Get(&Path_Key) {
			if Entry.Stamp == Stamp && Policy.Mode == Digest_Mode::Auto {
				return Ok((Entry.SHA256, Entry.Bytes));
			}
		}
	}

	// Shared-cache manager entry next.
	if let Some(Root) = &Policy.Root {
		if let Ok(Manager_Key) = crate::Cache::Family::Derivation_Digest(&Path_Key)
		{
			let Hit = match Persistent_Manager(Root)
				.Read::<Digest_Record>(&Manager_Key)
			{
				crate::Cache::Manager::Read::Hit(Record)
					if Record.Stamp == Stamp
						&& crate::Digest::Is_Canonical::Fn(&Record.SHA256) =>
				{
					Some((Record.SHA256.clone(), Record.Bytes))
				},

				_ => None,
			};

			if let Some((SHA256, Bytes)) = Hit {
				let mut State = Lock(Digest_State());

				State.Sync_Root(Some(Root.as_path()));

				State.Entries.Put(
					Path_Key.clone(),

					Digest_Memo { Stamp, SHA256: SHA256.clone(), Bytes },
				);

				if Policy.Mode == Digest_Mode::Auto {
					return Ok((SHA256, Bytes));
				}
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

/// Seed the persistent-policy digest cache from bytes already read for a raw
/// fingerprint.
pub(crate) fn Seed_Digest(
	Policy: &Digest_Policy,

	Path: &Path,

	Stamp: &Stamp,

	Bytes: &[u8],
) {
	if Policy.Mode == Digest_Mode::Off || !Stamp.Is_File || !Stamp.Trusted {
		return;
	}

	let Path_Key = Normalized_Path(Path);

	{
		let mut State = Lock(Digest_State());

		if let Some(Entry) = State.Entries.Get(&Path_Key) {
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

/// Lowercase SHA-256 hex and byte length of one file through the persistent
/// digest owner when the shared cache is enabled, rooted at the shared
/// `Cache::Layout::Kind::Scan` family directory for `Root`; the process scan
/// cache otherwise. Both paths return the identical digest and I/O error.
///
/// # Errors
///
/// Returns the underlying I/O error when the file cannot be read.
pub fn Digest_For_Root(Root: &Path, Path: &Path) -> io::Result<(String, u64)> {
	if !crate::Cache::Enabled::Fn() {
		return Digest(Path);
	}

	let Policy = Digest_Policy {
		Mode: Digest_Mode::Auto,

		Root: Some(crate::Cache::Layout::Resolve(
			Root,
			crate::Cache::Layout::Kind::Scan,
		)),
	};

	Digest_With(&Policy, Path)
}
