//! # LibraryStore::Derived::Schema: the typed derived-knowledge schema registry
//!
//! ## Contract
//!
//! - `All::Fn` MUST declare one schema for every `Kind::DerivedKindEnum`: the
//!   kind, its schema version and the closed set of columns producers may
//!   write.
//! - `For::Fn` MUST return the declaration of one kind; `Validate::Fn` MUST
//!   refuse an undeclared column or a column value shape outside the declared
//!   shapes.
//! - `Kind::Schema` MUST render `Land.Derived.<Kind>/<Version>` from the
//!   registry; version 2 adds the canonical Container slot columns and every
//!   kind registers its `1 -> 2` `CanonicalSlots` migration step in
//!   `Derived::Migration::All`, so version 1 stores stay readable.
//! - Producers declare their rows through the registry: the declaration of a
//!   kind is the single list of its columns, and `Publish`/`Replace` validate
//!   every row before opening the write transaction.
//!
//! ## Limits
//!
//! - Registry and validation only; canonical slot columns live in
//!   `Derived::Slot`, row encoding in `Derived::Codec`, metadata sealing in
//!   `Derived::Publish`, migrations in `Derived::Migration`.

pub mod All;

pub mod Column;

pub mod Declaration;

pub mod For;

pub mod Shape;

pub mod Validate;
