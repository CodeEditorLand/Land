//! # Hosted::Coverage::Canonical: whether a surface name is canonical
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> bool`: reports whether `Name` is a canonical path surface
//!   containing `/` (e.g. `VSCodeAPI/...`, `ExtHostRPC/...`, `Node/...`); bare
//!   schema symbols are not canonical.
//! - `MUST` classify by the presence of `/` only (mechanism: `contains('/')`).
//!
//! ## Limits
//!
//! - Does not validate the prefix or the segments; any string with `/` is
//!   canonical.

/// Whether `Name` is a canonical path surface containing `/` (e.g.
/// `VSCodeAPI/...`, `ExtHostRPC/...`, `Node/...`).
pub fn Fn(Name: &str) -> bool { Name.contains('/') }
