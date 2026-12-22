//! # Hosted::File: file reads, writes, copies and directory setup
//!
//! ## Contract
//!
//! - Declares the leaves: `Read`, `ReadOptional`, `Bytes`, `Write`,
//!   `WriteChanged`, `WriteChangedBytes`, `Ensure`, `Clear`, `Copy`,
//!   `Canonical` and `ResolveMarked` (`Fn`).
//! - `MUST` create parent directories before writing and skip the write when
//!   the bytes already match (mechanism: `WriteChangedBytes::Fn`).
//! - Refuses an unreadable or unwritable path as `Err(String)` (mechanism:
//!   `Result`); `Canonical` and `Clear`'s removal step never error.
//!
//! ## Limits
//!
//! - `Clear` discards the error from removing the old directory.
//! - `Canonical` hides a canonicalisation failure behind the original path.
//! - JSON files go through `Hosted::JSON`, which uses this module for I/O.
//!
//! Schema index: `File` declares its child modules.

pub mod Bytes;

pub mod Canonical;

pub mod Clear;

pub mod Copy;

pub mod Ensure;

pub mod Read;

pub mod ReadOptional;

pub mod ResolveMarked;

pub mod Write;

pub mod WriteChanged;

pub mod WriteChangedBytes;
