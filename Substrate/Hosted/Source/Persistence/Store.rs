//! # Hosted::Persistence::Store: shared per-path record store
//!
//! ## Contract
//!
//! - One live `Store` exists per normalized file path through the process-wide
//!   weak registry; `Open` reuses it when the schema matches and refuses a
//!   schema mismatch for the same path.
//! - `Load` reads and migrates the record under the per-store write gate,
//!   returning `Missing` for an absent file and writing a timestamped
//!   `.json.corrupted.<millis>` backup before a parse failure is returned.
//! - `Save` writes the versioned record through `Hosted::File::Writes::WriteAtomic`,
//!   updates the last-known entries and broadcasts one `Change::Event` per
//!   changed or cleared key.
//! - `Modify(Apply)` runs one atomic load-modify-write under the per-store
//!   gate: the mutation receives the current entries (empty after a corrupt
//!   payload backup), returns `(Value, Changed)`, and a changed mutation is
//!   validated and written before the gate is released. Local read-modify-write
//!   locks are unnecessary because the store gate serializes `Load`, `Save`,
//!   `Modify` and queued flushes for the same path.
//! - `Queue`/`Queue_Lazy` store only the latest ready or deferred snapshot and
//!   schedule one debounced timer; `Flush` drains pending snapshots;
//!   `Flush_All` flushes every live store. Every write carries a monotonic
//!   generation so an older timer or queued snapshot is skipped once a newer
//!   write has committed.
//! - `Subscribe` returns a bounded broadcast receiver of committed changes.

static Registry_Stores: OnceLock<Mutex<BBTreeMap<PathBuf, Weak<Inner>>>> =
	OnceLock::new();

/// Result of one record load.
#[derive(Clone, Debug, PartialEq)]
pub struct Loaded {
	/// Migrated current-version record.
	pub Record: Record,

	/// Whether the payload was a legacy bare map or an older version.
	pub Migrated: bool,

	/// Whether the file did not exist (the record is then empty).
	pub Missing: bool,
}

/// Result of one transactional read-modify-write.
#[derive(Clone, Debug, PartialEq)]
pub struct Modified<R> {
	/// Value returned by the mutation.
	pub Value: R,

	/// Whether the mutation requested a write and it was written.
	pub Written: bool,
}

/// Shared typed persistence store for one file path.
#[derive(Clone)]
pub struct Store {
	Inner: Arc<Inner>,
}

struct Inner {
	Path: PathBuf,

	Options: Options,

	Gate: Mutex<()>,

	Pending: Mutex<Option<Pending>>,

	Last: Mutex<Option<BBTreeMap<String, Value>>>,

	Generation: AtomicU64,

	Written: AtomicU64,

	FlushScheduled: AtomicBool,

	Changes: broadcast::Sender<Change_Event>,
}

struct Pending {
	Generation: u64,

	Source: Source,
}

enum Source {
	Ready(BBTreeMap<String, Value>),

	Deferred(Box<dyn FnOnce() -> BBTreeMap<String, Value> + Send>),
}

impl Pending {
	fn Resolve(self) -> (u64, BBTreeMap<String, Value>) {
		let Entries = match self.Source {
			Source::Ready(Entries) => Entries,

			Source::Deferred(Snapshot) => Snapshot(),
		};

		(self.Generation, Entries)
	}
}

impl Store {
	/// Opens (or reuses) the store for `Path` under `Options`.
	///
	/// # Errors
	///
	/// Returns `InvalidSchema` for an empty schema, and `SchemaMismatch` when
	/// another live store already owns `Path` with a different schema.
	pub fn Open(
		At: impl AsRef<Path>,

		Options: Options,
	) -> Result<Store, Error> {
		let Path = Normalize_Path(At.as_ref().to_path_buf());

		if Options.Schema.trim().is_empty() {
			return Err(Error::InvalidSchema { Path });
		}

		let Registry =
			Registry_Stores.get_or_init(|| Mutex::new(BBTreeMap::new()));

		let mut Guard =
			Registry.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

		if let Some(Existing) = Guard.get(&Path).and_then(Weak::upgrade) {
			if Existing.Options.Schema != Options.Schema {
				return Err(Error::SchemaMismatch {
					Path,

					Expected: Existing.Options.Schema.clone(),

					Actual: Options.Schema,
				});
			}

			return Ok(Store { Inner: Existing });
		}

		let (Changes, _) = broadcast::channel(Options.NotifyCapacity.max(1));

		let Inner = Arc::new(Inner {
			Path: Path.clone(),

			Options,

			Gate: Mutex::new(()),

			Pending: Mutex::new(None),

			Last: Mutex::new(None),

			Generation: AtomicU64::new(0),

			Written: AtomicU64::new(0),

			FlushScheduled: AtomicBool::new(false),

			Changes,
		});

		let _ = Guard.insert(Path, Arc::downgrade(&Inner));

		Ok(Store { Inner })
	}

	/// The normalized file path owned by this store.
	pub fn Path(&self) -> &Path { &self.Inner.Path }

	/// The domain schema identifier bound to this store.
	pub fn Schema(&self) -> &str { &self.Inner.Options.Schema }

	/// The options this store was opened with.
	pub fn Options(&self) -> &Options { &self.Inner.Options }

	/// Subscribes to committed key-level change notifications.
	pub fn Subscribe(&self) -> broadcast::Receiver<Change_Event> {
		self.Inner.Changes.subscribe()
	}

	/// Whether a queued snapshot is waiting for its debounced flush.
	pub fn Pending(&self) -> bool {
		self.Inner
			.Pending
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner())
			.is_some()
	}

	/// Loads and migrates the persisted record.
	///
	/// # Errors
	///
	/// Returns `FileSystemIO` for an unreadable file, `Serialization` for an
	/// invalid payload, `UnsupportedFormat`/`UnsupportedVersion` for an
	/// unsupported envelope and `SchemaMismatch` when the envelope belongs to
	/// another domain. Parse failures write a corruption backup sibling first.
	pub fn Load(&self) -> Result<Loaded, Error> {
		let _Gate = self
			.Inner
			.Gate
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		self.Inner.Load_Locked()
	}

	/// Loads the persisted record, returning an empty record on any failure.
	///
	/// A parse failure still writes its corruption backup; a read failure
	/// attempts to create a missing parent directory before returning empty.
	pub fn Load_Or_Default(&self) -> Record {
		match self.Load() {
			Ok(Loaded) => Loaded.Record,

			Err(_) => {
				if let Some(Parent) = self.Inner.Path.parent() {
					if !Parent.as_os_str().is_empty() && !Parent.exists() {
						if let Err(Why) = std::fs::create_dir_all(Parent) {
							crate::BestEffort_Stderr!(
								"persistence store directory {}: {Why}\n",
								Parent.display()
							);
						}
					}
				}

				Record::Empty(&self.Inner.Options.Schema)
			},
		}
	}

	/// Atomically writes `Entries` as the current-version record.
	///
	/// # Errors
	///
	/// Returns `Serialization` when the record cannot be encoded and
	/// `FileSystemIO` when the atomic write fails.
	pub fn Save(
		&self,

		Entries: &BBTreeMap<String, Value>,
	) -> Result<Record, Error> {
		let _Gate = self
			.Inner
			.Gate
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		let Generation =
			self.Inner.Generation.fetch_add(1, Ordering::SeqCst) + 1;

		let Written = self.Inner.Write_Locked(Entries, Generation)?;

		Ok(match Written {
			Some(Stored) => Stored,

			None => {
				Record::New(
					&self.Inner.Options.Schema,
					Entries.clone(),
					crate::Time::Now_Millis::Fn(),
				)
			},
		})
	}

	/// Coalesces `Entries` as the latest pending snapshot and schedules one
	/// debounced flush when none is scheduled.
	pub fn Queue(&self, Entries: BBTreeMap<String, Value>) {
		self.Enqueue(Source::Ready(Entries));
	}

	/// Runs one atomic load-modify-write transaction under the per-store gate.
	///
	/// The mutation receives the current entries map; an absent, unreadable or
	/// malformed record starts from an empty map (a malformed payload is backed
	/// up by the owner first). The mutation returns `(Value, Changed)`; when
	/// `Changed` is true the entries are validated against the declared domain
	/// schema and written atomically before the gate is released. `Modify`,
	/// `Load`, `Save`, queued flushes and other `Modify` calls for the same
	/// path are serialized by the gate, so callers keep no local lock.
	///
	/// # Errors
	///
	/// Returns `Validation` when the mutated entries violate the declared
	/// schema, `Serialization` when the record cannot be encoded and
	/// `FileSystemIO` when the atomic write fails.
	pub fn Modify<F, R>(&self, Apply: F) -> Result<Modified<R>, Error>
	where
		F: FnOnce(&mut BBTreeMap<String, Value>) -> (R, bool), {
		let _Gate = self
			.Inner
			.Gate
			.lock()
			.unwrap_or_else(|Poisoned| Poisoned.into_inner());

		let mut Entries = match self.Inner.Load_Locked() {
			Ok(Loaded) => Loaded.Record.Entries,

			Err(_) => BBTreeMap::new(),
		};

		let (Value, Changed) = Apply(&mut Entries);

		if !Changed {
			return Ok(Modified { Value, Written: false });
		}

		let Generation =
			self.Inner.Generation.fetch_add(1, Ordering::SeqCst) + 1;

		let Written = self.Inner.Write_Locked(&Entries, Generation)?;

		Ok(Modified { Value, Written: Written.is_some() })
	}

	/// Coalesces a deferred snapshot provider as the latest pending snapshot
	/// and schedules one debounced flush when none is scheduled.
	///
	/// The provider runs when the debounced timer fires or when `Flush`
	/// drains the pending snapshot, so a caller that holds a live map handle
	/// persists the state at flush time rather than at queue time.
	pub fn Queue_Lazy<F>(&self, Snapshot: F)
	where
		F: FnOnce() -> BBTreeMap<String, Value> + Send + 'static, {
		self.Enqueue(Source::Deferred(Box::new(Snapshot)));
	}

	fn Enqueue(&self, Source: Source) {
		let Generation =
			self.Inner.Generation.fetch_add(1, Ordering::SeqCst) + 1;

		{
			let mut Slot = self
				.Inner
				.Pending
				.lock()
				.unwrap_or_else(|Poisoned| Poisoned.into_inner());

			*Slot = Some(Pending { Generation, Source });
		}

		if !self.Inner.FlushScheduled.swap(true, Ordering::AcqRel) {
			let Inner = Arc::clone(&self.Inner);

			let Delay = self.Inner.Options.Debounce;

			match tokio::runtime::Handle::try_current() {
				Ok(Runtime) => {
					let _ = Runtime.spawn(async move {
						tokio::time::sleep(Delay).await;

						Inner.Flush_Timer();
					});
				},

				Err(_) => {
					Inner.Flush_Timer();
				},
			}
		}
	}

	/// Flushes every pending snapshot now and returns the last record written,
	/// or `None` when nothing needed writing (including a pending snapshot
	/// superseded by a newer committed write).
	///
	/// # Errors
	///
	/// Returns the first serialization or filesystem error encountered.
	pub fn Flush(&self) -> Result<Option<Record>, Error> {
		let mut Last = None;

		loop {
			let Item = {
				let mut Pending = self
					.Inner
					.Pending
					.lock()
					.unwrap_or_else(|Poisoned| Poisoned.into_inner());

				self.Inner.FlushScheduled.store(false, Ordering::Release);

				Pending.take()
			};

			let Some(Pending) = Item else {
				break;
			};

			let (Generation, Entries) = Pending.Resolve();

			let _Gate = self
				.Inner
				.Gate
				.lock()
				.unwrap_or_else(|Poisoned| Poisoned.into_inner());

			if let Some(Record) =
				self.Inner.Write_Locked(&Entries, Generation)?
			{
				Last = Some(Record);
			}
		}

		Ok(Last)
	}

	/// Flushes every live store in registry order.
	///
	/// # Errors
	///
	/// Returns the first flush error.
	pub fn Flush_All() -> Result<(), Error> {
		let Live = {
			let Registry =
				Registry_Stores.get_or_init(|| Mutex::new(BBTreeMap::new()));

			let mut Guard = Registry
				.lock()
				.unwrap_or_else(|Poisoned| Poisoned.into_inner());

			let Live: Vec<Store> = Guard
				.values()
				.filter_map(Weak::upgrade)
				.map(|Inner| Store { Inner })
				.collect();

			Guard.retain(|_, Weak_Store| Weak_Store.strong_count() > 0);

			Live
		};

		for Live_Store in Live {
			let _ = Live_Store.Flush()?;
		}

		Ok(())
	}
}

impl Inner {
	fn Load_Locked(&self) -> Result<Loaded, Error> {
		if !self.Path.exists() {
			return Ok(Loaded {
				Record: Record::Empty(&self.Options.Schema),

				Migrated: false,

				Missing: true,
			});
		}

		let Text = crate::Scan::File::Text(&self.Path).map_err(|Cause| {
			Error::FileSystemIO {
				Description: format!(
					"read persisted record '{}': {Cause}",
					self.Path.display()
				),

				Path: self.Path.clone(),
			}
		})?;

		match Record::Decode(&self.Path, &Text, &self.Options.Schema) {
			Ok(Decoded) => {
				let mut Last = self
					.Last
					.lock()
					.unwrap_or_else(|Poisoned| Poisoned.into_inner());

				*Last = Some(Decoded.Record.Entries.clone());

				Ok(Loaded {
					Record: Decoded.Record,

					Migrated: Decoded.Migrated,

					Missing: false,
				})
			},

			Err(Cause) => {
				if matches!(
					Cause,
					Error::Serialization { .. }
						| Error::UnsupportedFormat { .. }
						| Error::Validation { .. }
				) {
					Backup(&self.Path, &Text);
				}

				Err(Cause)
			},
		}
	}

	fn Write_Locked(
		&self,

		Entries: &BBTreeMap<String, Value>,

		Generation: u64,
	) -> Result<Option<Record>, Error> {
		if Generation <= self.Written.load(Ordering::SeqCst) {
			return Ok(None);
		}

		let Domain = super::Schema_Registry::Resolve(&self.Options.Schema);

		super::Codec::Validate_Write(Domain, Entries).map_err(
			|Description| {
				Error::Validation {
					Path: self.Path.clone(),

					Schema: self.Options.Schema.clone(),

					Description,
				}
			},
		)?;

		let Next = Record::New(
			&self.Options.Schema,
			Entries.clone(),
			crate::Time::Now_Millis::Fn(),
		);

		let Text = Next.Encode().map_err(|Cause| {
			Error::Serialization {
				Description: format!(
					"encode persisted record '{}': {Cause}",
					self.Path.display()
				),

				Path: self.Path.clone(),
			}
		})?;

		crate::File::Writes::WriteAtomic::Fn(&self.Path, &Text).map_err(|Cause| {
			Error::FileSystemIO {
				Description: format!(
					"write persisted record '{}': {Cause}",
					self.Path.display()
				),

				Path: self.Path.clone(),
			}
		})?;

		self.Written.fetch_max(Generation, Ordering::SeqCst);

		let Events = {
			let mut Last = self
				.Last
				.lock()
				.unwrap_or_else(|Poisoned| Poisoned.into_inner());

			let Previous = Last.clone().unwrap_or_default();

			let Events = Diff(
				&Previous,
				Entries,
				&self.Path,
				&self.Options.Schema,
				Domain.Version,
			);

			*Last = Some(Entries.clone());

			Events
		};

		for Event in Events {
			let _ = self.Changes.send(Event);
		}

		Ok(Some(Next))
	}

	fn Flush_Timer(&self) {
		let Item = {
			let mut Pending = self
				.Pending
				.lock()
				.unwrap_or_else(|Poisoned| Poisoned.into_inner());

			self.FlushScheduled.store(false, Ordering::Release);

			Pending.take()
		};

		if let Some(Pending) = Item {
			let (Generation, Entries) = Pending.Resolve();

			let _Gate = self
				.Gate
				.lock()
				.unwrap_or_else(|Poisoned| Poisoned.into_inner());

			let _ = self.Write_Locked(&Entries, Generation);
		}
	}
}

fn Normalize_Path(Path: PathBuf) -> PathBuf {
	if Path.as_os_str().is_empty() || Path.is_absolute() {
		return Path;
	}

	match std::env::current_dir() {
		Ok(Directory) => Directory.join(Path),

		Err(_) => Path,
	}
}

fn Backup(Path: &Path, Content: &str) {
	let Millis = crate::Time::Now_Millis::Fn();

	let BackupPath = Path.with_extension(format!("json.corrupted.{Millis}"));

	if let Err(Why) = crate::File::Writes::WriteAtomic::Fn(&BackupPath, Content) {
		crate::BestEffort_Stderr!(
			"persistence corruption backup {}: {Why}\n",
			BackupPath.display()
		);
	}
}

fn Diff(
	Previous: &BBTreeMap<String, Value>,

	Next: &BBTreeMap<String, Value>,

	Path: &Path,

	Schema: &str,

	Version: u32,
) -> Vec<Change_Event> {
	let mut Events = Vec::new();

	for (Key, New) in Next {
		match Previous.get(Key) {
			Some(Old) if Old == New => {},

			Some(Old) => {
				Events.push(Change_Event {
					Path: Path.to_path_buf(),

					Schema: Schema.to_string(),

					Version,

					Kind: Change_Kind::Set {
						Key: Key.clone(),

						Old: Some(Old.clone()),

						New: New.clone(),
					},
				});
			},

			None => {
				Events.push(Change_Event {
					Path: Path.to_path_buf(),

					Schema: Schema.to_string(),

					Version,

					Kind: Change_Kind::Set {
						Key: Key.clone(),

						Old: None,

						New: New.clone(),
					},
				});
			},
		}
	}

	for (Key, Old) in Previous {
		if !Next.contains_key(Key) {
			Events.push(Change_Event {
				Path: Path.to_path_buf(),

				Schema: Schema.to_string(),

				Version,

				Kind: Change_Kind::Clear { Key: Key.clone(), Old: Old.clone() },
			});
		}
	}

	Events
}

use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		Mutex,
		OnceLock,
		Weak,
		atomic::{AtomicBool, AtomicU64, Ordering},
	},
};

use bbtree::unsync::BBTreeMap;
use serde_json::Value;
use tokio::sync::broadcast;

use super::{
	Change::{Event as Change_Event, Kind as Change_Kind},
	Error::Error,
	Options::Options,
	Record::Record,
};
