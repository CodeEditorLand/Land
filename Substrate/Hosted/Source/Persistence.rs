//! # Hosted::Persistence: one typed versioned record persistence owner
//!
//! ## Contract
//!
//! - `Schema_Registry`: one declared `Schema` per persisted domain (`memento`,
//!   `extension-metadata`, `secret-index`, `recently-opened`, `sync-userdata`,
//!   `dynamic-keybindings`, `ui-state`) carrying its schema identifier, current
//!   version, accepted legacy payload shape, fixed entry fields, domain
//!   validation and per-version migration step.
//! - `Codec`: codecs derived from the declared schema: `Validate` runs the
//!   domain invariant on load, `Validate_Write` checks the fixed entry fields
//!   plus the invariant on write, and `Encode`/`Decode` are the one JSON entry
//!   codec pair. No domain hand-writes its own serializer.
//! - `Record::Record`: typed on-disk record with `format`, `schema`, `version`,
//!   `updated` and `entries` fields. `CurrentVersion` is the fallback version
//!   for undeclared schema identifiers; each declared domain uses its own
//!   `Schema.Version`. `Decode` accepts the current envelope, rejects newer or
//!   foreign versions and migrates legacy payloads (version 0: bare JSON object
//!   map, or the schema-declared array shape) through `Migration::Apply`, then
//!   validates the entries.
//! - `Store::Store`: one owner per file path, shared through a process-wide
//!   registry keyed by path. `Open(Path, Options)` returns the existing store
//!   when the schema matches and refuses a different schema for the same path.
//! - `Load` returns `Loaded { Record, Migrated, Missing }`; a missing file is
//!   an empty current record. A parse failure writes a timestamped
//!   `<path>.json.corrupted.<millis>` backup sibling before returning the
//!   serialization error. `Load_Or_Default` yields an empty record on failure.
//! - `Save(Entries)` validates the entries against the declared schema and
//!   atomically writes the versioned record through `Hosted::File::Writes::WriteAtomic`
//!   (unique sibling temporary and rename), sets `updated` and emits typed
//!   `Change::Event` notifications for every key that was set or cleared
//!   relative to the last loaded or saved snapshot.
//! - `Modify(Apply)` is the cross-operation transaction: under the per-store
//!   gate it loads the current entries (empty after a corrupt-payload backup),
//!   applies `Apply(&mut Entries) -> (Value, Changed)`, and when `Changed` is
//!   true validates and atomically writes the entries before releasing the
//!   gate. `Modify`, `Load`, `Save`, `Queue` flushes and other `Modify` calls
//!   for one path are serialized, so domains do not keep local mutexes for
//!   read-modify-write cycles.
//! - `Queue(Entries)` coalesces the latest ready snapshot and
//!   `Queue_Lazy(Snapshot)` coalesces a deferred snapshot provider (run at
//!   timer/flush time), scheduling one debounced flush (`Options.Debounce`);
//!   `Flush` drains pending snapshots and writes them synchronously;
//!   `Flush_All` flushes every live store. Writes are serialized per path and
//!   tagged with a monotonic generation so a late timer or older queued
//!   snapshot can never overwrite a newer `Save`/`Flush`.
//! - `Subscribe` returns a bounded Tokio broadcast receiver of `Change::Event`
//!   (`Set { Key, Old, New }` / `Clear { Key, Old }`), so consumers observe
//!   committed persistence changes without owning a second watcher loop.
//!
//! ## Limits
//!
//! - `Hosted::File::Writes::WriteAtomic` does not fsync the temporary file or parent
//!   directory; power-loss durability is not guaranteed.
//! - Atomic writes are serialized per path within this process only; external
//!   writers that bypass `Store` are not coordinated.
//! - Entries are `serde_json::Value` payloads; domain value codecs (sealing,
//!   compression, TTL envelopes, quotas) remain the owning domain's policy.
//!   Open keyed-map domains keep permissive validators so legacy payloads are
//!   not rejected on load.
//! - Change events are best-effort and coalescing-free: a receiver that lags
//!   behind `Options.NotifyCapacity` observes `Lagged` from the broadcast
//!   channel. Events are emitted only after a successful disk write.

pub mod Change;

pub mod Codec;

pub mod Error;

pub mod Migration;

pub mod Options;

pub mod Record;

pub mod Schema;

pub mod Schema_Registry;

pub mod Store;

#[cfg(test)]
#[path = "Persistence/Test.rs"]
mod Test;
