//! # LibraryStore::Derived: typed derived Container rows in redb and BBTreeMap views
//!
//! ## Contract
//!
//! - A derived row is a Container row: `Kind` is the Container subject, `Key`
//!   the canonical `NoticeID`, `Values` the typed Body slots, and `Provenance`/
//!   `Source_Digest` the Origin; `Derived::Kind::DerivedKindEnum` is the closed
//!   set of derived Container subjects and `Derived::Row::Origin` projects
//!   `Carrier::OriginFields`.
//! - `Publish::Fn` MUST replace each derived kind's table in one redb write
//!   transaction and seal `Metadata/derived/<Kind>` with the kind's schema
//!   (`Land.Derived.<Kind>/<Version>` rendered from `Schema::All`), scope
//!   `global`, provenance, row count and the canonical row digest
//!   (`Hosted::Digest::Rows`, shared with family tables); `Publish` applies the
//!   shared `Foundation::Family::Row_Diff` changed-key pass so unchanged rows
//!   and unchanged kinds stay untouched.
//! - Rows MUST be the typed `Row::DerivedRowType` encoded by `Codec::Encode` as
//!   versioned compact binary (`LDK1`), never JSON blobs.
//! - `Schema::All::Fn` MUST declare every kind's closed column set and schema
//!   version; `Publish`/`Replace` MUST validate every row against its kind's
//!   declaration, and `Kind::Schema` MUST render the metadata tag from that
//!   registry.
//! - `Read::Snapshot::Fn` MUST open the store read-only once and hold one read
//!   transaction for every kind read through it; `Read::Fn` is its one-kind
//!   wrapper. `Read::Fn`, `Read::All::Fn` and `View::Fn` MUST verify the stored
//!   schema and digest, decode every row back into typed records, and migrate a
//!   behind-version kind in memory through `Migration`; `View::From_Rows`
//!   builds the same BBTreeMap index purely in memory.
//! - Consumers read `View::Rows(<Kind>)` (sorted rows), `View::Get(<Kind>,
//!   <Key>)` or `View::Index(<Kind>, <Column>)`; producers publish from their
//!   Rest/Maintain derivation step, never through a manual script.
//! - `Ontology` owns the persisted `TypeDescriptor` rows and derives the typed
//!   `TypeRegistry`/`TypeGraph` read models from those canonical rows; they are
//!   never parallel tables.
//! - `TextRow` is the shared lossless length-prefixed text encoding of one
//!   typed row inside a `TextList` column.
//! - `Migration::Run` persists pending schema migrations atomically;
//!   `Compact::Fn` schedules redb compaction through the threshold scheduler
//!   (reclaimable bytes, free-page ratio and write amplification, with no-op
//!   suppression and process-local metrics); `Collect::Fn` removes orphan
//!   metadata and retired derived tables; `Repair::Fn` verifies the file and
//!   re-seals derived metadata from rows; `Audit::Fn` reports problems without
//!   writing.
//!
//! ## Limits
//!
//! - Owns row transport, validation, schema metadata and read models only; the
//!   derivation logic and the typed Rust/TS source projections stay in their
//!   producing lanes.

pub mod Alembic;

pub mod Audit;

pub mod Codec;

pub mod Collect;

pub mod Column;

pub mod Compact;

pub mod Digest;

pub mod Kind;

pub mod Migration;

pub mod Ontology;

pub mod Publish;

pub mod Read;

pub mod Repair;

pub mod Replace;

pub mod Row;

pub mod Schema;

pub mod Slot;

pub mod SourceInventory;

pub mod TextRow;

pub mod Value;

pub mod View;
