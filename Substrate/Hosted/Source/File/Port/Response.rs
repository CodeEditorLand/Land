//! # Hosted::File::Port::Response: the typed file-operation response
//!
//! ## Contract
//!
//! - `PortResponseEnum` is the closed response set: `Bytes`, `Written`, `Metadata`,
//!   `Entries`, `Matches`, `Exists` and `Canonical`.
//! - Every successful `Request` maps to exactly one response variant: `Read` ->
//!   `Bytes`, `Write`/`Atomic_Replace`/`Create_Directory`/`Delete`/
//!   `Rename`/`Copy` -> `Written`, `Stat`/`Link_Stat` -> `Metadata`,
//!   `Read_Directory` -> `Entries`, `Glob` -> `Matches`, `Exists` -> `Exists`,
//!   `Canonical` -> `Canonical`.
//!
//! ## Limits
//!
//! - No streaming response; every payload is materialized in memory.

/// One typed file-operation response.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PortResponseEnum {

	/// The whole file bytes.
	Bytes(Vec<u8>),

	/// A mutating operation completed.
	Written,

	/// Metadata for one path.
	Metadata(Metadata::PortMetadataRow),

	/// Direct directory entries in ascending name order.
	Entries(Vec<Entry::PortEntryRow>),

	/// Glob matches in ascending path order.
	Matches(Vec<PathBuf>),

	/// Whether the path exists.
	Exists(bool),

	/// The canonical path.
	Canonical(PathBuf),
}

use std::path::PathBuf;

use super::{Entry, Metadata};
