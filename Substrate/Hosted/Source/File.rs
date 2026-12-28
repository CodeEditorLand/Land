//! # Hosted::File: file reads, writes, copies and directory setup
//!
//! ## Contract
//!
//! - Declares the leaves: `Read`, `ReadOptional`, `Bytes`, `Write`,
//!   `WriteChanged`, `WriteChangedAtomic`, `WriteChangedBytes`, `WriteAtomic`,
//!   `WriteAtomicBytes`, `Ensure`, `Clear`, `Copy`, `Canonical`,
//!   `ResolveMarked` and `Workspace_Root` (`Fn`). `WriteAtomic` delegates to
//!   `WriteAtomicBytes`;
//!   `WriteChanged`/`WriteChangedBytes`/`WriteChangedAtomic` write atomically
//!   only when the bytes differ.
//! - `MUST` create parent directories before writing and skip the write when
//!   the bytes already match (mechanism: `WriteChangedBytes::Fn`).
//! - Refuses an unreadable or unwritable path as `Err(String)` (mechanism:
//!   `Result`); `Clear` refuses a removal failure other than a missing
//!   directory, and `Canonical` falls back to the original path.
//!
//! ## Limits
//!
//! - `Canonical` hides a canonicalisation failure behind the original path.
//! - JSON files go through `Hosted::JSON`, which uses this module for I/O.
//!
//! ## Categories
//!
//! - `Reads` groups `Bytes`, `Canonical`, `Read`, `ReadOptional`,
//!   `ResolveMarked` and `Workspace_Root`.
//! - `Writes` groups `Clear`, `Copy`, `Ensure`, `Write`, `WriteAtomic`,
//!   `WriteAtomicBytes`, `WriteChanged`, `WriteChangedAtomic` and
//!   `WriteChangedBytes`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`File::<Child>`) remains valid.
//!
//! Schema index: `File` declares its category routers.

pub mod Reads;

pub mod Writes;

pub use Reads::*;

pub use Writes::*;
