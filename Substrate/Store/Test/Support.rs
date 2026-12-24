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

#[path = "Support/Build.rs"]
pub mod Build;

#[path = "Support/Contract.rs"]
pub mod Contract;

#[path = "Support/Flow.rs"]
pub mod Flow;

#[path = "Support/Foundation.rs"]
pub mod Foundation;

#[path = "Support/Interface.rs"]
pub mod Interface;

#[path = "Support/Inventory.rs"]
pub mod Inventory;

#[path = "Support/Lifecycle.rs"]
pub mod Lifecycle;

#[path = "Support/Projection.rs"]
pub mod Projection;

#[path = "Support/Runtime.rs"]
pub mod Runtime;

#[path = "Support/Workflow.rs"]
pub mod Workflow;

#[path = "Support/Shared.rs"]
pub mod Shared;
