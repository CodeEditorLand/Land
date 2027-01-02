//! # LibraryStore::Derived::Migration: versioned schema migration steps for derived kinds
//!
//! ## Contract
//!
//! - `Step::Type` MUST name the kind, the `From` and `To` schema versions, the
//!   change name and the row transform; `All::Fn` MUST be the closed registry
//!   of steps.
//! - `Steps::Fn(<Kind>, <From>, <To>)` MUST return a contiguous chain from
//!   `From` to `To`, refuse a downgrade and refuse a gap by naming the missing
//!   schema version range.
//! - `Stored::Fn(<Store>, <Kind>)` MUST return the stored schema version, or
//!   `None` when the store or the kind metadata is absent.
//! - `Apply::Fn(<Store>, <Kind>)` MUST persist a pending migration atomically
//!   through `Derived::Replace`, re-encoding the migrated rows and sealing the
//!   current schema tag, digest and row count in one transaction; it MUST be a
//!   no-op when the stored version already equals the declared version.
//! - `Read::Fn` MUST apply the same steps in memory for a stored version behind
//!   the declared one, so a store stays readable before it is migrated.
//!
//! ## Limits
//!
//! - Steps only transform typed rows; they never invent a missing source or
//!   silently drop a row. A schema bump MUST update the canonical
//!   `Define_Derived_Kind_Table!` declaration row in the same change.

pub mod All;

pub mod Apply;

pub mod Canonicalize;

pub mod Pending;

pub mod Run;

pub mod Step;

pub mod Steps;

pub mod Stored;

pub mod Transform;

pub mod Version;
