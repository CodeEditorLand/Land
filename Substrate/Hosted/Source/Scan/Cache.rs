//! # Hosted::Scan::Cache: one bounded process-local scan cache
//!
//! ## Contract
//!
//! - `Lock() -> MutexGuard<State>`: the one process-wide scan cache state;
//!   poisoned locks are recovered through `Hosted::Poison::Recover::Fn`.
//! - `State`: bounded maps of per-file records (`Stamp`, `Size`, lazy `SHA256`,
//!   cached UTF-8 `Text`), per-directory records (`Fingerprint`, canonical
//!   `Manifest`, `SHA256`, `Bytes`) and per-`(Kind, path)` parsed-metadata
//!   records (`Stamp`, type-erased `Arc<dyn Any + Send + Sync>`), with their
//!   insertion orders.
//! - `Put_File`/`Put_Directory`/`Put_Parsed` insert or replace one record and
//!   evict the oldest record when the map exceeds `Max_Files`/
//!   `Max_Directories`/`Max_Parsed`.
//! - `Clear()` drops every process record; `Counts()` reports `(files,
//!   directories, parsed)` for diagnostics and tests.
//! - `Bind(Root)`/`Unbind()`/`Bound_Root()`/`Persistent()` select the shared
//!   persistent `Hosted::Cache::Manager` family (`Kind::Scan`, namespace
//!   `collector-scan`); parsed metadata and directory manifests persist there.
//! - `Collect()` is the bounded GC pass: it prunes stale process records,
//!   evicts persistent parsed rows whose file stamp changed or vanished and
//!   directory manifests whose fingerprint changed or vanished, then runs the
//!   shared manager's corrupt/age/count/byte collection; `Invalidate_Path` and
//!   `Invalidate_Prefix` explicitly drop records for changed cross-owner inputs
//!   (Registry, Ownership, WorkspaceTopology, templates, configuration);
//!   `Invalidate_Any(Path)` binds the workspace root owning an unbound written
//!   path, `Note_Write(Root, Paths)` evicts written paths plus their immediate
//!   parent directories for writer owners, and `Collect_After_Write(Root)`
//!   binds and runs the bounded collection after a writer pass.
//! - `MUST` never fail a scan: every record is advisory and a missing, corrupt
//!   or stale record is recomputed by the caller.
//!
//! ## Limits
//!
//! - Process records are insertion-order bounded; persistent records are
//!   bounded by the shared `LAND_SCAN_CACHE_*` limits and one GC pass inspects
//!   at most `Max_Collect_Entries` entries.
//! - Eviction is insertion order, not least-recently-used; a workload larger
//!   than the bounds re-reads evicted paths instead of failing.

use std::{
	any::Any,
	collections::VecDeque,
	path::{Path, PathBuf},
	sync::{
		Arc,
		Mutex,
		MutexGuard,
		OnceLock,
		atomic::{AtomicU64, Ordering},
	},
};

use bbtree::unsync::BBTreeMap;

use super::Stamp::Stamp;

/// Maximum file records kept in one process.
pub const Max_Files: usize = 65_536;

/// Maximum directory records kept in one process.
pub const Max_Directories: usize = 4_096;

/// Maximum parsed-metadata records kept in one process.
pub const Max_Parsed: usize = 32_768;

/// One cached per-file stamp, size, lazy digest and UTF-8 text.
pub struct File_Record {
	pub Stamp: Stamp,

	pub Size: u64,

	pub SHA256: Option<String>,

	pub Text: Option<Arc<str>>,
}

/// One cached directory fingerprint, manifest and digest.
pub struct Directory_Record {
	pub Fingerprint: String,

	pub Manifest: Arc<Vec<u8>>,

	pub SHA256: String,

	pub Bytes: u64,
}

/// One cached parsed-metadata value keyed by `(Kind, path)`.
pub struct Parsed_Record {
	pub Stamp: Stamp,

	pub Value: Arc<dyn Any + Send + Sync>,
}

/// Mutable state guarded by the one scan-cache mutex.
#[derive(Default)]
pub struct State {
	pub Files: BBTreeMap<PathBuf, File_Record>,

	pub File_Order: VecDeque<PathBuf>,

	pub Directories: BBTreeMap<PathBuf, Directory_Record>,

	pub Directory_Order: VecDeque<PathBuf>,

	pub Parsed: BBTreeMap<(&'static str, PathBuf), Parsed_Record>,

	pub Parsed_Order: VecDeque<(&'static str, PathBuf)>,
}

/// Lock the one process-wide scan cache.
pub fn Lock() -> MutexGuard<'static, State> {
	static CACHE: OnceLock<Mutex<State>> = OnceLock::new();

	CACHE
		.get_or_init(|| Mutex::new(State::default()))
		.lock()
		.unwrap_or_else(crate::Poison::Recover::Fn)
}

/// Drop every cached record; the next scan recomputes from disk.
pub fn Clear() {
	let mut State = Lock();

	State.Files.clear();

	State.File_Order.clear();

	State.Directories.clear();

	State.Directory_Order.clear();

	State.Parsed.clear();

	State.Parsed_Order.clear();
}

/// The number of cached file, directory and parsed records.
pub fn Counts() -> (usize, usize, usize) {
	let State = Lock();

	(State.Files.len(), State.Directories.len(), State.Parsed.len())
}

/// Insert or replace one file record, keeping the cache bounded.
pub fn Put_File(State: &mut State, Path: PathBuf, Record: File_Record) {
	if State.Files.insert(Path.clone(), Record).is_none() {
		State.File_Order.push_back(Path);
	}

	while State.Files.len() > Max_Files {
		let Some(Old) = State.File_Order.pop_front() else {
			break;
		};

		State.Files.remove(&Old);
	}
}

/// Insert or replace one directory record, keeping the cache bounded.
pub fn Put_Directory(
	State: &mut State,

	Path: PathBuf,

	Record: Directory_Record,
) {
	if State.Directories.insert(Path.clone(), Record).is_none() {
		State.Directory_Order.push_back(Path);
	}

	while State.Directories.len() > Max_Directories {
		let Some(Old) = State.Directory_Order.pop_front() else {
			break;
		};

		State.Directories.remove(&Old);
	}
}

/// Insert or replace one parsed-metadata record, keeping the cache bounded.
pub fn Put_Parsed(
	State: &mut State,

	Key: (&'static str, PathBuf),

	Record: Parsed_Record,
) {
	if State.Parsed.insert(Key.clone(), Record).is_none() {
		State.Parsed_Order.push_back(Key);
	}

	while State.Parsed.len() > Max_Parsed {
		let Some(Old) = State.Parsed_Order.pop_front() else {
			break;
		};

		State.Parsed.remove(&Old);
	}
}

/// Shared cache namespace for collector parsed metadata and directory records,
/// owned by the cache-family key builder owner so the two spellings cannot
/// drift.
pub const Namespace: &str = crate::Cache::Family::SCAN_NAMESPACE;

/// Producer identity of a persisted parsed-metadata record, owned by the
/// cache-family key builder owner.
pub const Parsed_Producer: &str = crate::Cache::Family::SCAN_PARSED_PRODUCER;

/// Producer identity of a persisted directory manifest record, owned by the
/// cache-family key builder owner.
pub const Directory_Producer: &str = crate::Cache::Family::SCAN_DIRECTORY_PRODUCER;

/// Environment prefix of the shared scan cache limits, derived from the one
/// cache-family layout owner.
pub const Limits_Prefix: &str =
	match crate::Cache::Layout::Kind::Scan.Limits_Prefix() {
		Some(Value) => Value,

		None => "",
	};

fn Bound_Slot() -> &'static Mutex<Option<PathBuf>> {
	static BOUND: OnceLock<Mutex<Option<PathBuf>>> = OnceLock::new();

	BOUND.get_or_init(|| Mutex::new(None))
}

fn Persistent_Slot()
-> &'static Mutex<Option<(PathBuf, crate::Cache::Manager::Manager)>> {
	static PERSISTENT: OnceLock<
		Mutex<Option<(PathBuf, crate::Cache::Manager::Manager)>>,
	> = OnceLock::new();

	PERSISTENT.get_or_init(|| Mutex::new(None))
}

/// Bind the persistent scan cache to the shared cache family for `Root`.
pub fn Bind(Root: &Path) {
	let Shared =
		crate::Cache::Layout::Resolve(Root, crate::Cache::Layout::Kind::Scan);

	*Bound_Slot().lock().unwrap_or_else(crate::Poison::Recover::Fn) =
		Some(Shared);

	*Persistent_Slot().lock().unwrap_or_else(crate::Poison::Recover::Fn) = None;
}

/// Drop the bound persistent scan cache root (process-local scans only).
pub fn Unbind() {
	*Bound_Slot().lock().unwrap_or_else(crate::Poison::Recover::Fn) = None;

	*Persistent_Slot().lock().unwrap_or_else(crate::Poison::Recover::Fn) = None;
}

/// The bound persistent scan cache root, when a collector bound one.
pub fn Bound_Root() -> Option<PathBuf> {
	Bound_Slot().lock().unwrap_or_else(crate::Poison::Recover::Fn).clone()
}

/// The persistent cache manager for the bound scan cache root, when bound.
pub fn Persistent() -> Option<crate::Cache::Manager::Manager> {
	let Root = Bound_Root()?;

	let mut Slot =
		Persistent_Slot().lock().unwrap_or_else(crate::Poison::Recover::Fn);

	if let Some((Cached, Manager)) = Slot.as_ref() {
		if *Cached == Root {
			return Some(Manager.clone());
		}
	}

	let Policy = crate::Cache::Policy::CachePolicyRow::Persistent()
		.With_Limits(crate::Cache::Layout::Limits(
			crate::Cache::Layout::Kind::Scan,
		));

	let Manager = crate::Cache::Manager::Manager::New(Root.as_path(), Policy);

	*Slot = Some((Root, Manager.clone()));

	Some(Manager)
}

/// Maximum persistent entries inspected by one stale-collection pass.
pub const Max_Collect_Entries: usize = 16_384;

/// The source digest of one file stamp or directory fingerprint record.
pub fn Source_Of(Stamp: &Stamp) -> String {
	crate::FactScan::Digest::JSON::Fn(Stamp).unwrap_or_default()
}

fn Add(Counter: &AtomicU64, Value: u64) {
	Counter.fetch_add(Value, Ordering::Relaxed);
}

fn Count(Counter: &AtomicU64) { Add(Counter, 1); }

/// Outcome of one bounded scan-cache collection pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Collect_Report {
	/// Whether a persistent scan-cache root was bound and collected.
	pub Bound: bool,

	/// Process-local records dropped because their path/stamp went stale.
	pub Process_Pruned: usize,

	/// Persistent parsed records evicted because the file changed or vanished.
	pub File_Evicted: usize,

	/// Persistent directory manifests evicted because the tree changed or
	/// vanished.
	pub Directory_Evicted: usize,

	/// Persistent records evicted for an unparseable or foreign key name.
	pub Invalid_Evicted: usize,

	/// Persistent records kept because their stamp/fingerprint still matches.
	pub Kept: usize,

	/// Collection, key, eviction or fingerprint errors observed (never fatal).
	pub Errors: usize,

	/// Shared manager bounds, corruption and temp collection snapshot.
	pub Bounds: crate::Cache::Stats::Snapshot,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Verdict {
	Keep,

	Stale,

	Invalid,

	Error,
}

fn Verdict_Of(Entry: &crate::Cache::Entry::Entry) -> Verdict {
	let Some((_, Path_Text)) = Entry.Name.split_once('|') else {
		return Verdict::Invalid;
	};

	let Path = PathBuf::from(Path_Text);

	match Entry.Producer.as_str() {
		Parsed_Producer => {
			match Stamp::Read(&Path) {
				Ok(Stamp) if Stamp.Is_File && Stamp.Trusted => {
					if Source_Of(&Stamp) == Entry.Source {
						Verdict::Keep
					} else {
						Verdict::Stale
					}
				},

				Ok(_) => Verdict::Stale,

				Err(_) => Verdict::Stale,
			}
		},

		Directory_Producer => {
			if !Path.is_dir() {
				return Verdict::Stale;
			}

			match super::Tree::Fingerprint_Of(&Path) {
				Ok(Some(Current)) => {
					if Current == Entry.Source {
						Verdict::Keep
					} else {
						Verdict::Stale
					}
				},

				Ok(None) => Verdict::Stale,

				Err(_) => Verdict::Error,
			}
		},

		_ => Verdict::Keep,
	}
}

fn Prune_Process() -> usize {
	let mut State = Lock();

	let mut Removed = 0usize;

	let File_Keys: Vec<PathBuf> = State.Files.keys().cloned().collect();

	for Path in File_Keys {
		let Keep = match Stamp::Read(&Path) {
			Ok(Stamp) => {
				State
					.Files
					.get(&Path)
					.is_some_and(|Record| Record.Stamp == Stamp)
			},

			Err(_) => false,
		};

		if !Keep && State.Files.remove(&Path).is_some() {
			Removed += 1;
		}
	}

	let Parsed_Keys: Vec<(&'static str, PathBuf)> =
		State.Parsed.keys().cloned().collect();

	for Key in Parsed_Keys {
		let Keep = match Stamp::Read(&Key.1) {
			Ok(Stamp) => {
				State
					.Parsed
					.get(&Key)
					.is_some_and(|Record| Record.Stamp == Stamp)
			},

			Err(_) => false,
		};

		if !Keep && State.Parsed.remove(&Key).is_some() {
			Removed += 1;
		}
	}

	let Directory_Keys: Vec<PathBuf> =
		State.Directories.keys().cloned().collect();

	for Path in Directory_Keys {
		let Keep = if !Path.is_dir() {
			false
		} else {
			match State.Directories.get(&Path) {
				Some(Record) => {
					match super::Tree::Fingerprint_Of(&Path) {
						Ok(Some(Current)) => Current == Record.Fingerprint,

						Ok(None) => false,

						Err(_) => true,
					}
				},

				None => false,
			}
		};

		if !Keep && State.Directories.remove(&Path).is_some() {
			Removed += 1;
		}
	}

	{
		let Order = std::mem::take(&mut State.File_Order);

		let Kept: VecDeque<PathBuf> = Order
			.into_iter()
			.filter(|Path| State.Files.contains_key(Path))
			.collect();

		State.File_Order = Kept;
	}

	{
		let Order = std::mem::take(&mut State.Directory_Order);

		let Kept: VecDeque<PathBuf> = Order
			.into_iter()
			.filter(|Path| State.Directories.contains_key(Path))
			.collect();

		State.Directory_Order = Kept;
	}

	{
		let Order = std::mem::take(&mut State.Parsed_Order);

		let Kept: VecDeque<(&'static str, PathBuf)> = Order
			.into_iter()
			.filter(|Key| State.Parsed.contains_key(Key))
			.collect();

		State.Parsed_Order = Kept;
	}

	Removed
}

fn Evict_Persistent(Path: &Path, Prefix: bool) -> usize {
	let Some(Manager) = Persistent() else {
		return 0;
	};

	let mut Removed = 0usize;

	for Entry in Manager.Entries().into_iter().take(Max_Collect_Entries) {
		if Entry.Namespace != Namespace {
			continue;
		}

		let Some((_, Path_Text)) = Entry.Name.split_once('|') else {
			continue;
		};

		let Entry_Path = PathBuf::from(Path_Text);

		let Matches = if Prefix {
			Entry_Path.starts_with(Path)
		} else {
			Entry_Path.as_path() == Path
		};

		if !Matches {
			continue;
		}

		let Ok(Key) = Entry.Key() else {
			continue;
		};

		if matches!(Manager.Evict(&Key), crate::Cache::Manager::Evict::Removed)
		{
			Removed += 1;
		}
	}

	Removed
}

/// Collect stale scan-cache entries and enforce the shared cache bounds.
///
/// Process file/parsed records whose stamp changed or vanished and process
/// directory records whose fingerprint changed or vanished are dropped;
/// persistent parsed rows whose file stamp changed/vanished and directory
/// manifests whose fingerprint changed/vanished are evicted through the shared
/// manager; the
/// manager's own bounded collection removes corrupt, aged, over-count and
/// over-byte entries. The pass is bounded by `Max_Collect_Entries`.
///
/// Ownership boundary: `Hosted::Cache::Manager::Collect` is the one generic
/// family GC and `Hosted::Cache::Collect::Run` is the content-addressed sweep
/// policy; this function is the single `Kind::Scan` entry and adds only the
/// scan-specific stale-record eviction on top of the manager's bounded GC (the
/// scan family stores no referenced blobs, so the shared referenced-byte sweep
/// does not apply). `Gc_Removed` counts scan-specific evictions plus entries
/// removed by the shared manager's collection pass; `Report.Bounds` remains
/// the cumulative manager snapshot.
pub fn Collect() -> Collect_Report {
	let mut Report = Collect_Report {
		Process_Pruned: Prune_Process(),

		..Collect_Report::default()
	};

	let Metrics = super::Metrics::Shared();

	Count(&Metrics.Gc_Runs);

	let Some(Manager) = Persistent() else {
		Add(&Metrics.Gc_Removed, Report.Process_Pruned as u64);

		return Report;
	};

	Report.Bound = true;

	let Before = Manager.Stats();

	Report.Bounds = Manager.Collect();

	// Entries removed by the shared manager's own collection (over-bound,
	// expired or corrupt envelopes) count toward `Gc_Removed`; `Report.Bounds`
	// remains the cumulative manager snapshot.
	let Manager_Removed = Report.Bounds.Evicted.saturating_sub(Before.Evicted)
		+ Report.Bounds.Expired.saturating_sub(Before.Expired)
		+ Report.Bounds.Corrupt_Removed.saturating_sub(Before.Corrupt_Removed);

	let Entries = Manager.Entries();

	for Entry in Entries.into_iter().take(Max_Collect_Entries) {
		if Entry.Namespace != Namespace {
			continue;
		}

		let Verdict = Verdict_Of(&Entry);

		match Verdict {
			Verdict::Keep => {
				Report.Kept += 1;
			},

			Verdict::Invalid | Verdict::Stale => {
				let Key = match Entry.Key() {
					Ok(Key) => Key,

					Err(_) => {
						Report.Errors += 1;

						continue;
					},
				};

				match Manager.Evict(&Key) {
					crate::Cache::Manager::Evict::Removed => {
						if Verdict == Verdict::Invalid {
							Report.Invalid_Evicted += 1;
						} else if Entry.Producer == Directory_Producer {
							Report.Directory_Evicted += 1;
						} else {
							Report.File_Evicted += 1;
						}
					},

					crate::Cache::Manager::Evict::Absent => {},

					_ => {
						Report.Errors += 1;
					},
				}
			},

			Verdict::Error => {
				Report.Errors += 1;
			},
		}
	}

	Add(
		&Metrics.Gc_Removed,
		(Report.Process_Pruned
			+ Report.File_Evicted
			+ Report.Directory_Evicted
			+ Report.Invalid_Evicted) as u64
			+ Manager_Removed,
	);

	Add(&Metrics.Gc_Kept, Report.Kept as u64);

	Add(&Metrics.Gc_Errors, Report.Errors as u64);

	Report
}

/// Evict every cached record for `Path` (process and persistent).
pub fn Invalidate_Path(Path: &Path) -> usize {
	let mut Removed = 0usize;

	{
		let mut State = Lock();

		if State.Files.remove(Path).is_some() {
			Removed += 1;
		}

		if State.Directories.remove(Path).is_some() {
			Removed += 1;
		}

		let Parsed_Keys: Vec<(&'static str, PathBuf)> = State
			.Parsed
			.keys()
			.filter(|(_, Each)| Each.as_path() == Path)
			.cloned()
			.collect();

		for Key in Parsed_Keys {
			if State.Parsed.remove(&Key).is_some() {
				Removed += 1;
			}
		}

		{
			let Order = std::mem::take(&mut State.File_Order);

			let Kept: VecDeque<PathBuf> = Order
				.into_iter()
				.filter(|Path| State.Files.contains_key(Path))
				.collect();

			State.File_Order = Kept;
		}

		{
			let Order = std::mem::take(&mut State.Directory_Order);

			let Kept: VecDeque<PathBuf> = Order
				.into_iter()
				.filter(|Path| State.Directories.contains_key(Path))
				.collect();

			State.Directory_Order = Kept;
		}

		{
			let Order = std::mem::take(&mut State.Parsed_Order);

			let Kept: VecDeque<(&'static str, PathBuf)> = Order
				.into_iter()
				.filter(|Key| State.Parsed.contains_key(Key))
				.collect();

			State.Parsed_Order = Kept;
		}
	}

	Removed += Evict_Persistent(Path, false);

	Removed
}

/// Evict every cached record below `Prefix` (process and persistent).
pub fn Invalidate_Prefix(Prefix: &Path) -> usize {
	let mut Removed = 0usize;

	{
		let mut State = Lock();

		let File_Keys: Vec<PathBuf> = State
			.Files
			.keys()
			.filter(|Each| Each.starts_with(Prefix))
			.cloned()
			.collect();

		for Path in File_Keys {
			if State.Files.remove(&Path).is_some() {
				Removed += 1;
			}
		}

		let Directory_Keys: Vec<PathBuf> = State
			.Directories
			.keys()
			.filter(|Each| Each.starts_with(Prefix))
			.cloned()
			.collect();

		for Path in Directory_Keys {
			if State.Directories.remove(&Path).is_some() {
				Removed += 1;
			}
		}

		let Parsed_Keys: Vec<(&'static str, PathBuf)> = State
			.Parsed
			.keys()
			.filter(|(_, Each)| Each.starts_with(Prefix))
			.cloned()
			.collect();

		for Key in Parsed_Keys {
			if State.Parsed.remove(&Key).is_some() {
				Removed += 1;
			}
		}

		{
			let Order = std::mem::take(&mut State.File_Order);

			let Kept: VecDeque<PathBuf> = Order
				.into_iter()
				.filter(|Path| State.Files.contains_key(Path))
				.collect();

			State.File_Order = Kept;
		}

		{
			let Order = std::mem::take(&mut State.Directory_Order);

			let Kept: VecDeque<PathBuf> = Order
				.into_iter()
				.filter(|Path| State.Directories.contains_key(Path))
				.collect();

			State.Directory_Order = Kept;
		}

		{
			let Order = std::mem::take(&mut State.Parsed_Order);

			let Kept: VecDeque<(&'static str, PathBuf)> = Order
				.into_iter()
				.filter(|Key| State.Parsed.contains_key(Key))
				.collect();

			State.Parsed_Order = Kept;
		}
	}

	Removed += Evict_Persistent(Prefix, true);

	Removed
}

/// Bind the scan cache to the workspace root owning `Path` when no root is
/// bound yet; returns whether a root is bound afterwards.
pub fn Ensure_Bound(Path: &Path) -> bool {
	if Bound_Root().is_some() {
		return true;
	}

	if let Some(Root) = crate::File::Reads::Workspace_Root::Fn(Path) {
		Bind(&Root);

		return true;
	}

	false
}

/// Invalidate one written path; when no scan cache root is bound, bind the
/// workspace root owning `Path` first so persistent records are evicted too.
pub fn Invalidate_Any(Path: &Path) -> usize {
	let _ = Ensure_Bound(Path);

	Invalidate_Path(Path)
}

/// Bind `Root`, invalidate each written path and its immediate parent
/// directory, and return the evicted record count.
pub fn Note_Write(Root: &Path, Paths: &[PathBuf]) -> usize {
	let Shared =
		crate::Cache::Layout::Resolve(Root, crate::Cache::Layout::Kind::Scan);

	if Bound_Root().as_deref() != Some(Shared.as_path()) {
		Bind(Root);
	}

	let mut Removed = 0usize;

	for Path in Paths {
		Removed += Invalidate_Path(Path);

		if let Some(Parent) = Path.parent() {
			Removed += Invalidate_Path(Parent);
		}
	}

	Removed
}

/// Bind `Root` and run the bounded scan-cache collection after a writer pass.
pub fn Collect_After_Write(Root: &Path) -> Collect_Report {
	Bind(Root);

	Collect()
}
