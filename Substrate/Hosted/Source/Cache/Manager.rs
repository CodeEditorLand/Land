//! # Hosted::Cache::Manager: one typed, leased, session-aware cache owner
//!
//! ## Contract
//!
//! - `New(Root, Policy)`: opens (or lazily creates) one cache root under the
//!   given `Policy` (shared `Limits`, `Retention` and lease TTL). Clones share
//!   counters; dropping the last clone removes a session marker.
//! - `Write<T: Serialize>(Key, Value)`: stores the typed value as an `Entry`
//!   envelope through a unique `.land-cache-*` temporary sibling and a rename
//!   (atomic replace); increments `Writes`.
//! - `Read<T: DeserializeOwned>(Key) -> Read<T>`: `Hit(value)` only when the
//!   envelope schema, slot and full producer/source identity match and the
//!   payload decodes; `Miss` when absent, `Stale` when the slot holds another
//!   producer/source identity, `Corrupt` when undecodable or wrongly typed.
//!   Reads are lock-free and increment the matching counter.
//! - `Read_Entry(Key) -> Read<Entry::Entry>`: the same validated lookup
//!   returning the whole envelope (identity, `Session`, `Updated`, payload) for
//!   consumers that enforce their own payload invariants or last-used policy.
//! - `Lease(Key) -> Option<Lease::Guard>`: advisory per-slot lease; while an
//!   unexpired lease exists `Evict`, `Collect` and `Clear` refuse to remove
//!   that entry and count `Leased_Refused`.
//! - `Evict(Key) -> Evict`: under the cache lock, removes one entry unless an
//!   active lease or lock contention refuses it (`Removed`, `Absent`,
//!   `Refused_Leased`, `Refused_Locked`, `Failed`).
//! - `Collect() / Collect_At(Now_Millis) -> Stats::Snapshot`: the one GC entry
//!   point. Under the cache lock it removes corrupt entries, entries whose
//!   session marker is gone, entries older than `Limits.Max_Age`, then evicts
//!   oldest entries beyond `Limits.Max_Entries` / `Limits.Max_Bytes`, sweeps
//!   stale `.land-cache-*` temp files and expired leases, and refuses every
//!   actively leased entry. Lock contention records `Locked_Refused` and
//!   changes nothing.
//! - `Collect_Keeping(Key) / Collect_Keeping_At(Key, Now_Millis)`: `Collect`
//!   with one protected key whose entry is never evicted by age or a count/byte
//!   cap (the just-recorded entry of a producer); it still counts toward the
//!   cap and can still be removed explicitly with `Evict`.
//! - `Refresh(Key) -> bool`: under the cache lock, re-stamp one matching
//!   entry's `Updated` time to now without changing its payload; a missing,
//!   stale, corrupt or lock-contended entry is left untouched and returns
//!   `false`.
//! - `Entries() -> Vec<Entry::Entry>`: every decodable, slot-consistent entry
//!   under the root, for consumers that garbage-collect content-addressed blobs
//!   referenced by their typed payloads.
//! - `Clear() -> Stats::Snapshot`: under the cache lock removes every unleased
//!   entry (`Cleared`), corrupt entries (`Corrupt_Removed`) and stale temps.
//! - Lease and lock refusals also increment the shared process-local
//!   `Hosted::Cache::Metrics::Shared()` counters (`Refused_Lease`,
//!   `Refused_Lock`), and collection passes record expired/corrupt removals
//!   through `Hosted::Cache::Collect::Run` (`Observe_Expired`,
//!   `Observe_Corrupt_Removed`) so `Performance::Metrics` sees aggregate cache
//!   behavior without a second cache or policy.
//! - `Close_Session() -> Stats::Snapshot`: removes the owning session marker
//!   then runs `Collect`; entries still leased are refused until the lease
//!   drops or expires.
//! - `Stats() -> Stats::Snapshot`: atomic decision counters plus on-disk
//!   `Entries`, `Bytes` and `Leases`.
//!
//! ## Limits
//!
//! - Advisory locking only; external writers that bypass this manager are not
//!   serialized. No fsync: a lost entry costs one recomputation.
//! - Payloads are JSON values (`serde_json`); binary payloads must be encoded
//!   by the caller (for example as UTF-8 text).
//! - `Collect`/`Clear` are explicit; `Write` never evicts on its own.

use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use serde::{Serialize, de::DeserializeOwned};

use super::{
	Entry::Entry as Envelope,
	Key::{Key, Valid_Identifier},
	Lease,
	Lock::Lock,
	Policy::{CachePolicyRow as Policy, Retention},
	Stats::{Counters, Snapshot},
	Sweep_Temps,
};

/// Lock file name used for eviction, collection and clearing.
pub const Lock_File: &str = ".land-cache.lock";

/// Prefix of temporary siblings written by `Manager::Write`.
pub const Temp_Prefix: &str = ".land-cache-";

/// Directory below the cache root holding session markers.
pub const Session_Directory: &str = "sessions";

static NEXT: AtomicU64 = AtomicU64::new(0);

/// Result of one typed cache lookup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Read<Value> {
	/// The entry matched the full key identity and decoded.
	Hit(Value),

	/// No entry exists for this slot.
	Miss,

	/// The slot holds an entry produced from a different producer or source.
	Stale,

	/// The entry envelope or payload could not be decoded.
	Corrupt,
}

/// Result of one guarded single-entry eviction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evict {
	/// The entry existed and was removed.
	Removed,

	/// No entry existed for the key.
	Absent,

	/// An active lease refused removal.
	Refused_Leased,

	/// The cache lock could not be acquired within `Limits.Lock_Wait`.
	Refused_Locked,

	/// The filesystem refused removal.
	Failed(String),
}

/// Shared typed cache manager for one root and policy.
#[derive(Clone)]
pub struct Manager {
	Inner: Arc<Inner>,
}

struct Inner {
	Root: PathBuf,

	Policy: Policy,

	Counters: Counters,
}

impl Drop for Inner {
	fn drop(&mut self) {
		if let Retention::Session(ID) = &self.Policy.Retention {
			let _ = std::fs::remove_file(Self::Session_Marker(&self.Root, ID));
		}
	}
}

impl Inner {
	fn Session_Marker(Root: &Path, ID: &str) -> PathBuf {
		Root.join(Session_Directory).join(format!("{ID}.session"))
	}
}

struct Candidate {
	Updated: u64,

	Bytes: u64,

	Path: PathBuf,

	Slot: String,

	Name: String,

	Leased: bool,
}

impl Manager {
	/// Open a manager for `Root` under `Policy`, creating a session marker when
	/// session retention is selected.
	pub fn New(Root: impl Into<PathBuf>, Policy: Policy) -> Manager {
		let Root = Root.into();

		if let Retention::Session(ID) = &Policy.Retention {
			let Marker = Inner::Session_Marker(&Root, ID);

			if let Some(Parent) = Marker.parent() {
				if let Err(Why) = std::fs::create_dir_all(Parent) {
					crate::BestEffort_Stderr!(
						"cache session marker directory {}: {Why}\n",
						Parent.display()
					);
				}
			}

			if let Err(Why) = std::fs::write(&Marker, b"session\n") {
				crate::BestEffort_Stderr!(
					"cache session marker {}: {Why}\n",
					Marker.display()
				);
			}
		}

		Manager {
			Inner: Arc::new(Inner {
				Root,

				Policy,

				Counters: Counters::default(),
			}),
		}
	}

	/// The cache root directory.
	pub fn Root(&self) -> &Path { &self.Inner.Root }

	/// The policy this manager was opened with.
	pub fn Policy(&self) -> &Policy { &self.Inner.Policy }

	/// Store `Value` under `Key` through an atomic temporary sibling rename.
	pub fn Write<T: Serialize>(
		&self,

		Key: &Key,

		Value: &T,
	) -> Result<(), String> {
		self.Write_At(Key, Value, Now_Millis())
	}

	/// Store `Value` under `Key` stamped `Updated_Millis` since the UNIX epoch.
	/// Used to seed or age an entry with an explicit last-used time.
	pub fn Write_At<T: Serialize>(
		&self,

		Key: &Key,

		Value: &T,

		Updated_Millis: u64,
	) -> Result<(), String> {
		let Payload = serde_json::to_value(Value)
			.map_err(|Cause| format!("encode cache payload: {Cause}"))?;

		let Session = match &self.Inner.Policy.Retention {
			Retention::Persistent => None,

			Retention::Session(ID) => Some(ID.clone()),
		};

		let Entry = Envelope::New(Key, Session, Payload, Updated_Millis);

		self.Write_Envelope(Key, &Entry)?;

		self.Inner.Counters.Writes.fetch_add(1, Ordering::Relaxed);

		Ok(())
	}

	/// Atomically publish one already-built envelope for `Key`: the envelope is
	/// streamed as UTF-8 JSON into the manager's sibling temporary, compared in
	/// bounded chunks with the existing entry, and renamed only when the bytes
	/// differ; an identical entry is left untouched.
	fn Write_Envelope(
		&self,

		Key: &Key,

		Entry: &Envelope,
	) -> Result<(), String> {
		let At = self.Inner.Root.join(Key.Relative_Path());

		let Some(Parent) = At.parent() else {
			return Err(format!("cache entry has no parent: {}", At.display()));
		};

		std::fs::create_dir_all(Parent)
			.map_err(|Cause| format!("create {}: {Cause}", Parent.display()))?;

		let Temp = Parent.join(format!(
			"{Temp_Prefix}{}.{}.{}.tmp",
			Key.Slot_Of(),
			std::process::id(),
			NEXT.fetch_add(1, Ordering::Relaxed)
		));

		let Encoded = (|| -> Result<(), String> {
			let File = std::fs::File::create(&Temp).map_err(|Cause| {
				format!("write {}: {Cause}", Temp.display())
			})?;

			let mut Writer = std::io::BufWriter::new(File);

			serde_json::to_writer(&mut Writer, Entry).map_err(|Cause| {
				if Cause.is_io() {
					format!("write {}: {Cause}", Temp.display())
				} else {
					format!("encode cache entry: {Cause}")
				}
			})?;

			std::io::Write::flush(&mut Writer).map_err(|Cause| {
				format!("write {}: {Cause}", Temp.display())
			})?;

			Ok(())
		})();

		if let Err(Why) = Encoded {
			let _ = std::fs::remove_file(&Temp);

			return Err(Why);
		}

		if crate::File::Writes::Same::Files(&Temp, &At) {
			let _ = std::fs::remove_file(&Temp);

			return Ok(());
		}

		if let Err(Cause) = std::fs::rename(&Temp, &At) {
			let _ = std::fs::remove_file(&At);

			if let Err(Again) = std::fs::rename(&Temp, &At) {
				let _ = std::fs::remove_file(&Temp);

				return Err(format!(
					"publish {}: {Cause}; retry: {Again}",
					At.display()
				));
			}
		}

		Ok(())
	}

	/// Read and validate the typed entry for `Key`.
	pub fn Read<T: DeserializeOwned>(&self, Key: &Key) -> Read<T> {
		match self.Load(Key) {
			Read::Hit(Entry) => {
				match serde_json::from_value::<T>(Entry.Payload) {
					Ok(Value) => {
						self.Inner
							.Counters
							.Hits
							.fetch_add(1, Ordering::Relaxed);

						Read::Hit(Value)
					},

					Err(_) => {
						self.Inner
							.Counters
							.Corrupt
							.fetch_add(1, Ordering::Relaxed);

						Read::Corrupt
					},
				}
			},

			Read::Miss => Read::Miss,

			Read::Stale => Read::Stale,

			Read::Corrupt => Read::Corrupt,
		}
	}

	/// Read the validated envelope for `Key` without decoding its payload.
	pub fn Read_Entry(&self, Key: &Key) -> Read<Envelope> {
		match self.Load(Key) {
			Read::Hit(Entry) => {
				self.Inner.Counters.Hits.fetch_add(1, Ordering::Relaxed);

				Read::Hit(Entry)
			},

			Other => Other,
		}
	}

	/// Read and decode the envelope for `Key`, counting misses, stale and
	/// corrupt reads; a hit is not counted until the caller accepts it.
	fn Load(&self, Key: &Key) -> Read<Envelope> {
		let At = self.Inner.Root.join(Key.Relative_Path());

		let File = match std::fs::File::open(&At) {
			Ok(File) => File,

			Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {
				self.Inner.Counters.Misses.fetch_add(1, Ordering::Relaxed);

				return Read::Miss;
			},

			Err(_) => {
				self.Inner.Counters.Corrupt.fetch_add(1, Ordering::Relaxed);

				return Read::Corrupt;
			},
		};

		let Entry = match Envelope::Decode_From(std::io::BufReader::new(File)) {
			Ok(Entry) => Entry,

			Err(_) => {
				self.Inner.Counters.Corrupt.fetch_add(1, Ordering::Relaxed);

				return Read::Corrupt;
			},
		};

		if !Entry.Matches(Key) {
			self.Inner.Counters.Stale.fetch_add(1, Ordering::Relaxed);

			return Read::Stale;
		}

		Read::Hit(Entry)
	}

	/// Every decodable, slot-consistent entry below the cache root.
	pub fn Entries(&self) -> Vec<Envelope> {
		let mut Files = Vec::new();

		Files.extend(crate::Walk::FilesAny::Fn(
			&self.Inner.Root.join("entries"),
			&[],
		));

		let mut Out = Vec::new();

		for Path in Files {
			let Some(Name) = Path.file_name().and_then(|Value| Value.to_str())
			else {
				continue;
			};

			let Some(Slot) = Name.strip_suffix(".entry") else {
				continue;
			};

			let Ok(File) = std::fs::File::open(&Path) else {
				continue;
			};

			let Ok(Entry) =
				Envelope::Decode_From(std::io::BufReader::new(File))
			else {
				continue;
			};

			if Key::Slot(&Entry.Namespace, &Entry.Name) != Slot {
				continue;
			}

			Out.push(Entry);
		}

		Out
	}

	/// Re-stamp one matching entry's `Updated` time to now under the cache
	/// lock without changing its payload; `false` when absent, stale, corrupt
	/// or locked. The lock attempt does not wait: a hit refresh is best effort
	/// and must never delay the caller.
	pub fn Refresh(&self, Key: &Key) -> bool {
		let Some(_Guard) = Lock::Acquire(
			&self.Inner.Root,
			Lock_File,
			std::time::Duration::ZERO,
			self.Inner.Policy.Limits.Lock_Stale,
		) else {
			return false;
		};

		let At = self.Inner.Root.join(Key.Relative_Path());

		let Ok(File) = std::fs::File::open(&At) else {
			return false;
		};

		let Ok(Entry) = Envelope::Decode_From(std::io::BufReader::new(File))
		else {
			return false;
		};

		if !Entry.Matches(Key) {
			return false;
		}

		let Refreshed =
			Envelope::New(Key, Entry.Session, Entry.Payload, Now_Millis());

		if self.Write_Envelope(Key, &Refreshed).is_err() {
			return false;
		}

		self.Inner.Counters.Writes.fetch_add(1, Ordering::Relaxed);

		true
	}

	/// Acquire one advisory lease on `Key`'s slot.
	pub fn Lease(&self, Key: &Key) -> Option<Lease::Guard> {
		Lease::Acquire(
			&self.Inner.Root,
			&Key.Slot_Of(),
			self.Inner.Policy.Lease_Ttl,
		)
	}

	/// Remove one entry under the cache lock unless leased or locked.
	pub fn Evict(&self, Key: &Key) -> Evict {
		let Some(_Guard) = self.Lock() else {
			self.Inner.Counters.Locked_Refused.fetch_add(1, Ordering::Relaxed);

			crate::Cache::Metrics::Shared().Refused_Lock();

			return Evict::Refused_Locked;
		};

		let Slot = Key.Slot_Of();

		if Lease::Active(&self.Inner.Root, &Slot, self.Inner.Policy.Lease_Ttl) {
			self.Inner.Counters.Leased_Refused.fetch_add(1, Ordering::Relaxed);

			crate::Cache::Metrics::Shared().Refused_Lease();

			return Evict::Refused_Leased;
		}

		match std::fs::remove_file(self.Inner.Root.join(Key.Relative_Path())) {
			Ok(()) => {
				self.Inner.Counters.Evicted.fetch_add(1, Ordering::Relaxed);

				Evict::Removed
			},

			Err(Why) if Why.kind() == std::io::ErrorKind::NotFound => {
				Evict::Absent
			},

			Err(Why) => Evict::Failed(format!("evict cache entry: {Why}")),
		}
	}

	/// Run garbage collection at the current time.
	pub fn Collect(&self) -> Snapshot { self.Collect_At(Now_Millis()) }

	/// Run garbage collection at `Now_Millis` since the UNIX epoch.
	pub fn Collect_At(&self, Now_Millis: u64) -> Snapshot {
		self.Collect_Locked(Now_Millis, None);

		self.Stats()
	}

	/// Run garbage collection at the current time while protecting `Keep`'s
	/// entry from age and cap eviction.
	pub fn Collect_Keeping(&self, Keep: &Key) -> Snapshot {
		self.Collect_Keeping_At(Keep, Now_Millis())
	}

	/// `Collect_Keeping` at `Now_Millis` since the UNIX epoch.
	pub fn Collect_Keeping_At(&self, Keep: &Key, Now_Millis: u64) -> Snapshot {
		let Protected = Keep.Slot_Of();

		self.Collect_Locked(Now_Millis, Some(&Protected));

		self.Stats()
	}

	/// Remove every unleased entry and stale temp file under the cache lock.
	pub fn Clear(&self) -> Snapshot {
		self.Clear_Locked();

		self.Stats()
	}

	/// Close the owning session (when any), then collect.
	pub fn Close_Session(&self) -> Snapshot {
		if let Retention::Session(ID) = &self.Inner.Policy.Retention {
			let _ = std::fs::remove_file(Inner::Session_Marker(
				&self.Inner.Root,
				ID,
			));
		}

		self.Collect()
	}

	/// Snapshot decision counters plus on-disk entries, bytes and leases.
	pub fn Stats(&self) -> Snapshot {
		let mut Out = self.Inner.Counters.Load();

		let mut Files = Vec::new();

		Files.extend(crate::Walk::FilesAny::Fn(
			&self.Inner.Root.join("entries"),
			&[],
		));

		for Path in Files {
			if Path.extension().and_then(|Value| Value.to_str())
				!= Some("entry")
			{
				continue;
			}

			if let Ok(Meta) = std::fs::metadata(&Path) {
				Out.Entries += 1;

				Out.Bytes += Meta.len();
			}
		}

		Out.Leases = Lease::Count(&self.Inner.Root);

		Out
	}

	/// Acquire the per-root cache lock within the policy wait bound.
	fn Lock(&self) -> Option<Lock> {
		Lock::Acquire(
			&self.Inner.Root,
			Lock_File,
			self.Inner.Policy.Limits.Lock_Wait,
			self.Inner.Policy.Limits.Lock_Stale,
		)
	}

	/// Whether an entry's owning session marker is missing or unsafe.
	fn Session_Closed(&self, Session: &Option<String>) -> bool {
		match Session {
			None => false,

			Some(ID) => {
				!Valid_Identifier(ID)
					|| !Inner::Session_Marker(&self.Inner.Root, ID).is_file()
			},
		}
	}

	/// Remove corrupt, expired, over-cap and temp files under the cache lock.
	fn Collect_Locked(&self, Now: u64, Keep: Option<&str>) {
		let Some(_Guard) = self.Lock() else {
			self.Inner.Counters.Locked_Refused.fetch_add(1, Ordering::Relaxed);

			crate::Cache::Metrics::Shared().Refused_Lock();

			return;
		};

		let mut Files = Vec::new();

		Files.extend(crate::Walk::FilesAny::Fn(
			&self.Inner.Root.join("entries"),
			&[],
		));

		let mut Kept: Vec<Candidate> = Vec::new();

		for Path in Files {
			let Some(Name) = Path.file_name().and_then(|Value| Value.to_str())
			else {
				continue;
			};

			if !Name.ends_with(".entry") {
				continue;
			}

			let Slot = Name.trim_end_matches(".entry").to_string();

			let Ok(File) = std::fs::File::open(&Path) else {
				continue;
			};

			let Bytes = File.metadata().map(|Meta| Meta.len()).unwrap_or(0);

			let Ok(Entry) =
				Envelope::Decode_From(std::io::BufReader::new(File))
			else {
				if std::fs::remove_file(&Path).is_ok() {
					self.Inner
						.Counters
						.Corrupt_Removed
						.fetch_add(1, Ordering::Relaxed);
				}

				continue;
			};

			if Key::Slot(&Entry.Namespace, &Entry.Name) != Slot {
				if std::fs::remove_file(&Path).is_ok() {
					self.Inner
						.Counters
						.Corrupt_Removed
						.fetch_add(1, Ordering::Relaxed);
				}

				continue;
			}

			let Leased = Lease::Active(
				&self.Inner.Root,
				&Slot,
				self.Inner.Policy.Lease_Ttl,
			);

			let Protected = Keep.is_some_and(|Each| Each == Slot.as_str());

			let Expired = !Protected
				&& (self.Session_Closed(&Entry.Session) || {
					match self.Inner.Policy.Limits.Max_Age {
						None => false,

						Some(Max_Age) => {
							let Age = u64::try_from(Max_Age.as_millis())
								.unwrap_or(u64::MAX);

							Now.saturating_sub(Entry.Updated) >= Age
						},
					}
				});

			if Expired {
				if Leased {
					self.Inner
						.Counters
						.Leased_Refused
						.fetch_add(1, Ordering::Relaxed);

					crate::Cache::Metrics::Shared().Refused_Lease();
				} else {
					if std::fs::remove_file(&Path).is_ok() {
						self.Inner
							.Counters
							.Expired
							.fetch_add(1, Ordering::Relaxed);
					}

					continue;
				}
			}

			Kept.push(Candidate {
				Updated: Entry.Updated,

				Bytes,

				Path,

				Slot,

				Name: Entry.Name,

				Leased,
			});
		}

		Kept.sort_by(|Left, Right| {
			Left.Updated
				.cmp(&Right.Updated)
				.then_with(|| Left.Name.cmp(&Right.Name))
		});

		let mut Count = Kept.len() as u64;

		let mut Total: u64 = Kept.iter().map(|Each| Each.Bytes).sum();

		let Max_Entries = self.Inner.Policy.Limits.Max_Entries as u64;

		let Max_Bytes = self.Inner.Policy.Limits.Max_Bytes.unwrap_or(0);

		for Each in Kept {
			let Over_Count = Max_Entries > 0 && Count > Max_Entries;

			let Over_Bytes = Max_Bytes > 0 && Total > Max_Bytes;

			if !Over_Count && !Over_Bytes {
				continue;
			}

			if Keep.is_some_and(|Slot| Slot == Each.Slot.as_str()) {
				continue;
			}

			if Each.Leased
				|| Lease::Active(
					&self.Inner.Root,
					&Each.Slot,
					self.Inner.Policy.Lease_Ttl,
				) {
				if !Each.Leased {
					self.Inner
						.Counters
						.Leased_Refused
						.fetch_add(1, Ordering::Relaxed);

					crate::Cache::Metrics::Shared().Refused_Lease();
				}

				continue;
			}

			if std::fs::remove_file(&Each.Path).is_ok() {
				Count = Count.saturating_sub(1);

				Total = Total.saturating_sub(Each.Bytes);

				self.Inner.Counters.Evicted.fetch_add(1, Ordering::Relaxed);
			}
		}

		let Temps = self.Sweep_Temps();

		if Temps > 0 {
			self.Inner
				.Counters
				.Temps_Removed
				.fetch_add(Temps, Ordering::Relaxed);
		}

		let _ = Lease::Sweep(&self.Inner.Root, self.Inner.Policy.Lease_Ttl);
	}

	/// Remove every unleased entry and stale temp file under the cache lock.
	fn Clear_Locked(&self) {
		let Some(_Guard) = self.Lock() else {
			self.Inner.Counters.Locked_Refused.fetch_add(1, Ordering::Relaxed);

			crate::Cache::Metrics::Shared().Refused_Lock();

			return;
		};

		let mut Files = Vec::new();

		Files.extend(crate::Walk::FilesAny::Fn(
			&self.Inner.Root.join("entries"),
			&[],
		));

		for Path in Files {
			let Some(Name) = Path.file_name().and_then(|Value| Value.to_str())
			else {
				continue;
			};

			if !Name.ends_with(".entry") {
				continue;
			}

			let Slot = Name.trim_end_matches(".entry").to_string();

			let Ok(File) = std::fs::File::open(&Path) else {
				continue;
			};

			let Ok(Entry) =
				Envelope::Decode_From(std::io::BufReader::new(File))
			else {
				if std::fs::remove_file(&Path).is_ok() {
					self.Inner
						.Counters
						.Corrupt_Removed
						.fetch_add(1, Ordering::Relaxed);
				}

				continue;
			};

			if Key::Slot(&Entry.Namespace, &Entry.Name) != Slot {
				if std::fs::remove_file(&Path).is_ok() {
					self.Inner
						.Counters
						.Corrupt_Removed
						.fetch_add(1, Ordering::Relaxed);
				}

				continue;
			}

			if Lease::Active(
				&self.Inner.Root,
				&Slot,
				self.Inner.Policy.Lease_Ttl,
			) {
				self.Inner
					.Counters
					.Leased_Refused
					.fetch_add(1, Ordering::Relaxed);

				crate::Cache::Metrics::Shared().Refused_Lease();

				continue;
			}

			if std::fs::remove_file(&Path).is_ok() {
				self.Inner.Counters.Cleared.fetch_add(1, Ordering::Relaxed);
			}
		}

		let Temps = self.Sweep_Temps();

		if Temps > 0 {
			self.Inner
				.Counters
				.Temps_Removed
				.fetch_add(Temps, Ordering::Relaxed);
		}

		let _ = Lease::Sweep(&self.Inner.Root, self.Inner.Policy.Lease_Ttl);
	}

	/// Sweep stale manager temp files in every directory below the root.
	fn Sweep_Temps(&self) -> u64 {
		let mut Directories = Vec::new();

		Walk_Directories(&self.Inner.Root, &mut Directories);

		let mut Removed = 0u64;

		for Directory in Directories {
			Removed += Sweep_Temps::Fn(
				&Directory,
				Temp_Prefix,
				self.Inner.Policy.Limits.Temp_Grace,
			);
		}

		Removed
	}
}

/// Current time in milliseconds since the UNIX epoch.
fn Now_Millis() -> u64 { crate::Time::Now_Millis::Fn() }

/// Collect `Directory` and every subdirectory below it into `Out`.
fn Walk_Directories(Directory: &Path, Out: &mut Vec<PathBuf>) {
	if !Directory.is_dir() {
		return;
	}

	Out.push(Directory.to_path_buf());

	let Ok(Entries) = std::fs::read_dir(Directory) else {
		return;
	};

	for Each in Entries.flatten() {
		if Each.file_type().map(|Kind| Kind.is_dir()).unwrap_or(false) {
			Walk_Directories(&Each.path(), Out);
		}
	}
}
