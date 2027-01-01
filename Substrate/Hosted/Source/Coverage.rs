//! # Hosted::Coverage: Coverage.json observed-surface loading
//!
//! ## Contract
//!
//! - Declares the leaves: `Error` (a read or parse failure), `Canonical`
//!   (whether a surface name is canonical), `Observed` (lenient `observed`
//!   extraction), `ReadObserved` and `ObservedIn` (the two file-reading
//!   entries).
//! - `MUST` refuse unreadable or malformed coverage files with an
//!   `Error::CoverageErrorEnum` carrying the exact underlying message
//!   (mechanism: `Result`).
//! - `MUST` skip empty and non-canonical names and deduplicate/sort observed
//!   names (mechanism: `Observed::Fn`).
//!
//! ## Limits
//!
//! - Only the top-level `observed` array is read; route, gap and policy keys
//!   are ignored.
//!
//! Schema index: `Coverage` declares its child modules.

pub mod Canonical;

pub mod Error;

pub mod Observed;

pub mod ObservedIn;

pub mod ReadObserved;
