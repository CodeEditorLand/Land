//! # LibraryStore::Inventory::S2::Address::Gate: the closure checks over the S2 rows
//!
//! ## Contract
//!
//! - `Check(Shapes, Invocations, Sequences, Flows, Policies)` MUST return every
//!   closure issue: dangling sequence/step/shape edges, stale covers,
//!   non-16-hex policy cells.
//! - `Run(Store)` MUST read the five tables and check them; no issue may be
//!   silently dropped; a stale cover MUST be reported by row id.
//!
//! ## Limits
//!
//! - One check turns a dangling edge into a named issue before rows are
//!   trusted.
//! - Check only; no repair.

use std::path::Path;

use crate::Inventory::S2;

#[path = "Gate/Check.rs"]
pub mod Check;

#[path = "Gate/Run.rs"]
pub mod Run;

