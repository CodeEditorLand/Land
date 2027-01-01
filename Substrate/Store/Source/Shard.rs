//! # LibraryStore::Shard: typed knowledge shards over the store's family tables
//!
//! ## Contract
//!
//! - Every declared Store family belongs to exactly one typed knowledge shard
//!   derived from its declaration module (`Family!` records the module path
//!   segment in `Tabular::Record::Descriptor::RecordDescriptor::Shard`), so the
//!   shard membership has one source: `Foundation::Family::All::Fn`. The
//!   derived knowledge tables (`Store::Derived::Kind::All`) form the `Derived`
//!   shard, whose members are the derived kinds and whose digest covers their
//!   sealed `Metadata/derived/<Kind>/digest` rows.
//! - A shard is a partition of the knowledge tree, not a second table: its
//!   families keep their own tables, schemas, keys and digests in
//!   `Target/Knowledge.redb`.
//! - `Digest::Fn` is the canonical content digest of one shard: SHA-256 over
//!   the sorted `Family|Digest` lines of its families' table digests.
//! - `Seal::Fn` publishes one shard's manifest row at `Metadata/shard/<Name>`
//!   (`Schema`, `Scope`, `Shard`, `Digest`, `Families`) inside the active
//!   transaction (or its own); `Seal::All::Fn` seals every shard in one
//!   transaction.
//! - `Publish::Fn` runs one shard's writes and seals its manifest in the same
//!   redb transaction; `Publish::Group::Fn` does the same for a pass that spans
//!   several shards. Both join an active transaction when one exists; nested
//!   `Publish::Fn`/`Publish::Group` calls inside a group defer their shard
//!   seals to the outermost group's single seal pass over the union of touched
//!   shards.
//! - `Verify::Fn` checks the partition covers every registered family and
//!   compares every sealed manifest with the content digest of its tables.
//! - `Merkle::Root`/`Merkle::Roots`/`Merkle::Root_All` fold the same shard
//!   member digests into per-shard and whole-store Merkle roots, and
//!   `Merkle::Changed_Shards` names the shards whose roots differ; roots are
//!   additional verification identities and never change manifest bytes.
//! - `Migrate::Fn` adopts shard manifests on an existing store without
//!   rewriting rows; it is idempotent.
//!
//! ## Limits
//!
//! - The store stays one redb database: shards partition tables, metadata and
//!   transactions; redb still serializes writers of the one file. Parallel
//!   readers share one read snapshot through the family read scope.
//! - The fact-scan cache is a separate Store-owned database below the cache
//!   directory; its source-group sharding is a follow-up task.
//!
//! Because: Rest Fact publishes many independent fact domains into one store;
//! grouping them into typed shards lets a pass commit and seal one shard at a
//! time, skip unchanged tables and verify cross-shard consistency without a
//! second hand-maintained registry.

pub mod All;

pub mod Derived;

pub mod Digest;

pub mod Enum;

pub mod Family;

pub mod Manifest;

pub mod Member;

pub mod Merkle;

pub mod Migrate;

pub mod Of;

pub mod Publish;

pub mod Seal;

pub mod Verify;
