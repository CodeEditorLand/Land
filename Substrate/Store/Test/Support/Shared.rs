//! # LibraryStore::Test::Support::Shared: scratch store paths and fixture directories
//!
//! ## Contract
//!
//! - `Scratch::Fn(<Name>)` MUST return a non-existent
//!   `<temp>/land-store-<Name>-<pid>.redb` path after removing any leftover
//!   file at that path.
//! - `Fixture::Struct::New(<Name>)` MUST create a fresh
//!   `<temp>/land-fixture-<Name>-<pid>.dir` containing `tree/one.js`, and
//!   `Drop` MUST remove the directory tree.
//! - `Need::Fn(<From>, <Kind>, <Variant>)` builds a `Poll::Need` row with no
//!   variant constraint.
//!
//! ## Limits
//!
//! - Names are scoped by process id, not by uniqueness within one process;
//!   tests must pass distinct names to avoid sharing paths.

#[path = "Shared/Fixture.rs"]
pub mod Fixture;

#[path = "Shared/Need.rs"]
pub mod Need;

#[path = "Shared/Scratch.rs"]
pub mod Scratch;
