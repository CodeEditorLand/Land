//! # Hosted::Walk: directory listing and recursive file walking (walkdir)
//!
//! ## Contract
//!
//! - Declares the leaves: `Files`, `FilesAnySkipping`, `FilesAnyResult`,
//!   `FilesAny`, `Entries` and `Directories` (`Fn`).
//! - `MUST` return every listing sorted so callers get a deterministic order
//!   (mechanism: `sort` in each leaf).
//! - `MUST` keep `Files`, `FilesAny`, `FilesAnySkipping` and `Entries` free of
//!   walk errors; only `FilesAnyResult` reports them (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Directories` counts the entries `Entries` returns, not a separate walk.
//! - Extensions are compared without the leading dot.
//!
//! Schema index: `Walk` declares its child modules.

pub mod Directories;

pub mod Entries;

pub mod Files;

pub mod FilesAny;

pub mod FilesAnyResult;

pub mod FilesAnySkipping;
