//! # LibraryStore::Test::Support: shared scratch store paths, fixture directories and per-target helper leaves
//!
//! ## Contract
//!
//! - `Support::Shared::Scratch::Fn(<Name>)` MUST return a non-existent
//!   `<temp>/land-store-<Name>-<pid>.redb` path after removing any leftover
//!   file at that path.
//! - `Support::Shared::Fixture::Struct::New(<Name>)` MUST create a fresh
//!   `<temp>/land-fixture-<Name>-<pid>.dir` containing `tree/one.js`, and
//!   `Drop` MUST remove the directory tree.
//! - `Fixture::Store()`, `Tree()`, `Dir(<Relative>)` and `File(<Relative>,
//!   <Text>)` MUST return paths under the fixture root, creating directories or
//!   writing files as needed.
//! - Refuses an I/O failure when creating or writing fixture entries
//!   (mechanism: panic from `expect`).
//! - Per-target helper leaves under `Support::<Category>::<Target>` hold the
//!   fixtures and row builders used by the Store test targets.
//!
//! ## Limits
//!
//! - Names are scoped by process id, not by uniqueness within one process;
//!   tests must pass distinct names to avoid sharing paths.
//! - `Scratch` removes only the store file, not sibling fixture directories.
//!
//! Because: every integration test needs an isolated store and repeated scratch
//! setup was duplicated across the test files.

#![allow(dead_code)]

pub mod Build;

pub mod Contract;

pub mod Flow;

pub mod Foundation;

pub mod Interface;

pub mod Inventory;

pub mod Lifecycle;

pub mod Projection;

pub mod Runtime;

pub mod Workflow;

pub mod Shared;
