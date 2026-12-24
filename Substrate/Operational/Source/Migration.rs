//! # Operational::Migration: the closed allow-list of safe schema changes
//!
//! ## Contract
//!
//! - `Safe_Changes::Const` MUST list only adding tables/indexes/auto-inc,
//!   dropping auto-inc/unique, private-to-public, adding reducers and changing
//!   cache policy.
//! - `Safe::Fn` MUST allow only those names; any other change MUST be refused.
//!
//! ## Limits
//!
//! - Pure allow-list only; store reads and drift comparison stay in
//!   `Store::Build::Migration`.
//! - No migration step is invented.

pub mod Safe;

pub mod Safe_Changes;
