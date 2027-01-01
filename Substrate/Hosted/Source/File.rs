//! # Hosted::File: file reads, writes, copies and directory setup
//!
//! ## Contract
//!
//! - Declares the leaves: `Read`, `ReadOptional`, `Bytes`, `Write`,
//!   `WriteChanged`, `WriteChangedBytes`, `WriteAtomic`, `WriteAtomicBytes`,
//!   `WriteAtomicStream`, `Ensure`, `Clear`, `Copy`, `CopyChanged`,
//!   `Canonical`, `ResolveMarked`, `Same` and `Workspace_Root` (`Fn`).
//!   `WriteAtomic` delegates to `WriteAtomicBytes`, which delegates to
//!   `WriteAtomicStream`; `WriteAtomicStream` owns the sibling temporary,
//!   streaming copy, permission preservation and atomic replace.
//!   `WriteChanged`/`WriteChangedBytes` write atomically only when the bytes
//!   differ; `CopyChanged` streams one file over another only when their bytes
//!   differ.
//! - `Port` owns the one typed file-operation contract (`Request`, `Response`,
//!   `Error`, `Kind`, `Metadata`, `Entry`) with the `Local`, `Virtual` and
//!   `Remote` adapters, the asynchronous execution facet (`Async`) and the
//!   filtered watch scope (`Watch`); `Local::Atomic_Replace` reuses
//!   `WriteAtomicBytes` and `Local::Canonical` reuses `Canonical`.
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
//! - `Writes` groups `Clear`, `Copy`, `CopyChanged`, `Ensure`, `Same`, `Write`,
//!   `WriteAtomic`, `WriteAtomicBytes`, `WriteAtomicStream`, `WriteChanged` and
//!   `WriteChangedBytes`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`File::<Child>`) remains valid.
//!
//! Schema index: `File` declares its category routers.

pub mod Reads;

pub mod Writes;

pub mod Port;

pub use Reads::*;

pub use Writes::*;
