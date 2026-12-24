//! # LibraryStore::Build::Migration: the schema-drift gate
//!
//! ## Contract
//!
//! - `Safe` MUST allow only `Safe_Changes`; any other change MUST be refused by
//!   name.
//! - `Stored_Schema` MUST read the recorded `Schema` from
//!   `Metadata/<projection>` and skip a family with no projection or no
//!   metadata row.
//! - `Drift` MUST compare stored and current `SCHEMA` for every public family
//!   with a projection and return `(Family, Stored, Current)` on mismatch.
//!
//! ## Limits
//!
//! - Closed allow-list only; automatic migration never invents a migration
//!   step.
//! - A store with no metadata row yet is skipped, not drifted.

use std::path::Path;

pub mod Stored_Schema;

pub mod Apply;

pub mod Drift;

