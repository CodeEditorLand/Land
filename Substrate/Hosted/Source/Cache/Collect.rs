//! # Hosted::Cache::Collect: one bounded eviction, GC and orphan sweep policy
//!
//! ## Contract
//!
//! - `Content`: the content referenced by one surviving entry set: `Objects`
//!   digests (below `objects/`), `Trees` digests (below `trees/`) and `Bytes`
//!   (total referenced bytes the byte cap bounds).
//! - `Report`: `Snapshot` (post-collection manager stats), `Dead`, `Evicted`
//!   (dead rows plus expired, corrupt-removed and over-cap evictions),
//!   `Expired`, `Corrupt_Removed`, `Temps_Removed`, `Objects_Removed`, `Bytes`
//!   (referenced bytes after collection) and `Pruned` (`Evicted +
//!   Temps_Removed` `+ Objects_Removed`).
//! - `Options`: `Label` (cache family directory name recorded in metadata),
//!   `Keep` (protected key never evicted), `Dead` (predicate naming entries
//!   whose backing output is gone), `Content` (decodes surviving entries into
//!   referenced content), `Sweep_Objects` and `Sweep_Trees`.
//! - `Run(Manager, Options) -> Report`: one collection pass in order:
//!   1. evicts entries named by `Dead` through guarded `Manager::Evict`;
//!   2. runs the manager's collection (`Collect_Keeping(Keep)` or `Collect`)
//!      with the manager entry-byte cap disabled, removing closed-session, aged
//!      and corrupt entries and stale manager temp files;
//!   3. while referenced `Content.Bytes` exceeds `Limits.Max_Bytes`, evicts the
//!      oldest unleased non-`Keep` entries (updated time, then name) through
//!      guarded `Manager::Evict`, recomputing referenced content after each
//!      removal;
//!   4. sweeps unreferenced canonical `objects/` and `trees/` files plus stale
//!      atomic-write temp files older than `Limits.Temp_Grace` through
//!      `Object::Sweep_In`, and stale atomic-write temp files directly below
//!      the root through `Object::Sweep_Temps`;
//!   5. records the shared `Metadata` summary for the root (best effort).
//! - Every pass records corrupt entries removed by collection in the shared
//!   process-local `Hosted::Cache::Metrics::Shared()`
//!   (`Observe_Corrupt_Removed`) and expired entries (`Observe_Expired`) so
//!   corruption and expiry removals are observable across every cache family.
//! - Leased entries and the `Keep` entry are never evicted by any step;
//!   non-canonical files are never touched; collection is best effort and a
//!   contended lock leaves the cache intact.
//!
//! ## Limits
//!
//! - The referenced-byte cap is enforced by evicting whole entries, never by
//!   deleting an object a surviving entry still references; recomputation after
//!   each removal keeps shared content counted once.
//! - One manager slot per logical entry: a rewritten entry replaces its prior
//!   content and orphans are swept once older than the temp grace.

use bbtree::unsync::BBTreeSet;

use super::{
	Entry::Entry as Envelope,
	Key::Key,
	Manager::Manager,
	Policy::CachePolicyRow as Policy,
	Stats::Snapshot,
};

/// Referenced content of one surviving entry set.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Content {
	/// Content digests referenced below `objects/`.
	pub Objects: BBTreeSet<String>,

	/// Tree-manifest digests referenced below `trees/`.
	pub Trees: BBTreeSet<String>,

	/// Total referenced bytes the byte cap bounds.
	pub Bytes: u64,
}

/// What one collection pass removed and what remains.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
	/// Post-collection manager stats (on-disk entries, bytes and leases).
	pub Snapshot: Snapshot,

	/// Dead entries evicted by the `Dead` predicate.
	pub Dead: u64,

	/// Dead, expired, corrupt-removed and over-cap entries evicted.
	pub Evicted: u64,

	/// Entries expired by age or a closed session.
	pub Expired: u64,

	/// Corrupt entries removed by the manager collection.
	pub Corrupt_Removed: u64,

	/// Stale manager and atomic-write temp files removed.
	pub Temps_Removed: u64,

	/// Unreferenced content objects and manifests removed.
	pub Objects_Removed: u64,

	/// Referenced bytes remaining after collection.
	pub Bytes: u64,

	/// Total records, temp files and objects removed.
	pub Pruned: u64,
}

/// Caller policy for one collection pass.
pub struct Options<'a> {
	/// Cache family label recorded in the shared metadata summary.
	pub Label: &'a str,

	/// Protected entry key never evicted by the pass.
	pub Keep: Option<&'a Key>,

	/// Entries whose backing output is gone and may be evicted immediately.
	pub Dead: Option<&'a dyn Fn(&Envelope) -> bool>,

	/// Decodes surviving entries into referenced content.
	pub Content: &'a dyn Fn(&[Envelope]) -> Content,

	/// Sweep unreferenced canonical files below `objects/`.
	pub Sweep_Objects: bool,

	/// Sweep unreferenced canonical manifests below `trees/`.
	pub Sweep_Trees: bool,
}

/// Run one bounded eviction, GC and orphan sweep pass.
pub fn Run(Manager: &Manager, Options: Options<'_>) -> Report {
	let Limits = Manager.Policy().Limits;

	let Root = Manager.Root().to_path_buf();

	let Keep_Slot = Options.Keep.map(Key::Slot_Of);

	let mut Dead = 0u64;

	if let Some(Predicate) = Options.Dead {
		let mut Victims: Vec<Key> = Vec::new();

		for Envelope in Manager.Entries() {
			let Ok(Entry_Key) = Envelope.Key() else {
				continue;
			};

			if Keep_Slot.as_deref() == Some(Entry_Key.Slot_Of().as_str()) {
				continue;
			}

			if Predicate(&Envelope) {
				Victims.push(Entry_Key);
			}
		}

		for Victim in Victims {
			if matches!(
				Manager.Evict(&Victim),
				super::Manager::Evict::Removed | super::Manager::Evict::Absent
			) {
				Dead = Dead.saturating_add(1);
			}
		}
	}

	// Manager collection with the entry-byte cap disabled: `Max_Bytes` bounds
	// referenced content enforced below, not entry envelope bytes.
	let Count_Policy = Policy {
		Limits: super::Limits::Limits { Max_Bytes: None, ..Limits },

		// The helper manager only runs collection; persistent retention keeps
		// its drop from removing the owning manager's session marker.
		Retention: super::Policy::Retention::Persistent,

		..Manager.Policy().clone()
	};

	let Count_Manager = Manager::New(Root.clone(), Count_Policy);

	let Snapshot = match Options.Keep {
		Some(Keep) => Count_Manager.Collect_Keeping(Keep),

		None => Count_Manager.Collect(),
	};

	let mut Evicted = Dead
		.saturating_add(Snapshot.Expired)
		.saturating_add(Snapshot.Evicted)
		.saturating_add(Snapshot.Corrupt_Removed);

	let mut Entries = Manager.Entries();

	let mut Content = (Options.Content)(&Entries);

	if let Some(Max_Bytes) = Limits.Max_Bytes {
		if Content.Bytes > Max_Bytes {
			let mut Order: Vec<(u64, String, Key)> = Entries
				.iter()
				.filter_map(|Envelope| {
					let Key = Envelope.Key().ok()?;

					Some((Envelope.Updated, Envelope.Name.clone(), Key))
				})
				.collect();

			Order.sort_by(|Left, Right| {
				Left.0.cmp(&Right.0).then_with(|| Left.1.cmp(&Right.1))
			});

			for (_, _, Key) in Order {
				if Content.Bytes <= Max_Bytes {
					break;
				}

				if Keep_Slot.as_deref() == Some(Key.Slot_Of().as_str()) {
					continue;
				}

				if Manager.Evict(&Key) == super::Manager::Evict::Removed {
					Evicted = Evicted.saturating_add(1);

					Entries = Manager.Entries();

					Content = (Options.Content)(&Entries);
				}
			}
		}
	}

	let mut Objects_Removed = 0u64;

	let mut Temps_Removed = Snapshot.Temps_Removed;

	if Options.Sweep_Objects {
		let Swept = super::Object::Sweep_In(
			&Root,
			super::Object::Directory,
			&Content.Objects,
			Limits.Temp_Grace,
		);

		Objects_Removed = Objects_Removed.saturating_add(Swept.Objects);

		Temps_Removed = Temps_Removed.saturating_add(Swept.Temps);
	}

	if Options.Sweep_Trees {
		let Swept = super::Object::Sweep_In(
			&Root,
			super::Object::Trees_Directory,
			&Content.Trees,
			Limits.Temp_Grace,
		);

		Objects_Removed = Objects_Removed.saturating_add(Swept.Objects);

		Temps_Removed = Temps_Removed.saturating_add(Swept.Temps);
	}

	Temps_Removed = Temps_Removed
		.saturating_add(super::Object::Sweep_Temps(&Root, Limits.Temp_Grace));

	let _ = super::Metadata::Record(
		&Root,
		Options.Label,
		&super::Metadata::Last {
			Evicted,

			Expired: Snapshot.Expired,

			Corrupt_Removed: Snapshot.Corrupt_Removed,

			Temps_Removed,

			Objects_Removed,
		},
	);

	if Snapshot.Corrupt_Removed > 0 {
		crate::Cache::Metrics::Shared()
			.Observe_Corrupt_Removed(Snapshot.Corrupt_Removed);
	}

	if Snapshot.Expired > 0 {
		crate::Cache::Metrics::Shared().Observe_Expired(Snapshot.Expired);
	}

	Report {
		Snapshot: Manager.Stats(),

		Dead,

		Evicted,

		Expired: Snapshot.Expired,

		Corrupt_Removed: Snapshot.Corrupt_Removed,

		Temps_Removed,

		Objects_Removed,

		Bytes: Content.Bytes,

		Pruned: Evicted
			.saturating_add(Temps_Removed)
			.saturating_add(Objects_Removed),
	}
}
