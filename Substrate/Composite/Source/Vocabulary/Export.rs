//! # Composite::Export: one Element-agnostic export declaration
//!
//! ## Contract
//!
//! - `Export` carries `ID`, `Owner`, `Dialect`, `Operation`, `Schema`,
//!   `Version`, `Inputs`, `Outputs`, `Requires`, `Provides` and `Source`.
//! - `Check` MUST refuse an empty field, an id not prefixed by `<Owner>/`, a
//!   dialect without a namespace dot, an operation with whitespace, and a
//!   duplicate entry in any list.
//! - `Text`/`Parse` MUST round-trip; `Digest` is SHA-256 over `Text`.
//!
//! ## Limits
//!
//! - Pure value only: no registry, no store, no Element import, no I/O.
//! - A dialect/operation pair names the vocabulary; conformance to a dialect
//!   registry is the Exchange Element's check.

pub mod Export;
