//! # Hosted::Object: the one per-object ownership registry keyed by stable object id
//!
//! ## Contract
//!
//! - `Key`: one stable object identity across every family: a contract family
//!   slug (`status-item`, `scm-provider`, `command`, `webview`, `terminal`,
//!   `test`, `debug`, `language-provider`, `diagnostic`, `decoration`, `task`,
//!   `comment`, `notebook`, `chat`) plus the object's stable id or handle text.
//!   `Key::Text` renders the canonical `<Family>:<ID>` key.
//! - `Owner`: the single owner string of an object (`extension:<id>`,
//!   `stock:renderer`, `mountain:<subsystem>`, `core:<subsystem>`,
//!   `test:<name>`). One object has exactly one owner.
//! - `Registry<Value = ()>`: one thread-safe, ordered ownership ledger. Every
//!   registered object carries its family, id, owner, optional DOM handle and
//!   monotonic sequence. `Register` is exclusive (a duplicate attempt is
//!   refused with `Rejection::Duplicate` and counted); `Upsert` replaces the
//!   value of the same owner and refuses a different owner; `Update` requires
//!   the same owner; `Dispose` removes only for the owning owner;
//!   `Dispose_Owner` removes every object of one owner; `Release` removes one
//!   object without an owner check for owning-state teardown. `Sequence`
//!   returns the last issued registration instance sequence. `Attach_Dom` associates
//!   one unique DOM handle with the object (a handle already owned by another
//!   object is refused with `Rejection::Dom_Conflict`); `Audit_Dom` reports
//!   observed DOM handles with no registered owner (orphans), registered DOM
//!   handles not observed, and duplicate observed handles.
//! - `MUST` be the only per-object ownership ledger: object payload maps stay
//!   with their existing runtime registries, which call this ledger for
//!   registration, update and disposal; the contract family rows live in
//!   `Common::ObjectOwnership` and are projected to Rust/TypeScript by
//!   `Maintain Codegen ObjectOwnership`.
//! - `MUST NOT` store payloads, render DOM or emit protocol events here.
//!
//! ## Limits
//!
//! - In-memory only; never persisted across process restarts.
//! - Keys are ordered (`Ord`) in a `BBTreeMap`, not hashed; iteration order is
//!   deterministic (ascending family then id).
//! - A sequence is a monotonic registration instance number; clearing the
//!   ledger never reuses an earlier sequence. A disposed object may be
//!   registered again under a new sequence.
//! - DOM auditing is caller-driven: the ledger cannot observe the DOM itself;
//!   `Audit_Dom` compares the handles the caller observed with the registered
//!   associations.

#[path = "Object/Dom.rs"]
pub mod Dom;

#[path = "Object/Entry.rs"]
pub mod Entry;

#[path = "Object/Key.rs"]
pub mod Key;

#[path = "Object/Owner.rs"]
pub mod Owner;

#[path = "Object/Rejection.rs"]
pub mod Rejection;

#[path = "Object/Registry.rs"]
pub mod Registry;

#[cfg(test)]
#[path = "Object/Test.rs"]
mod Test;

pub use Dom::Audit as Dom_Audit;
