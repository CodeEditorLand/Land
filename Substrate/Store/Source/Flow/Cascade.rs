//! # LibraryStore::Flow::Cascade: the reducer fixed point
//!
//! ## Contract
//!
//! - Declares the child `Run`, which owns `Order` and `Run`.
//! - `Cascade::Run::Order(<Store>) -> Vec<String>`: every `Kind: Reduce`
//!   reducer (except `Cascade::Run`) in dependency order derived from `Reducer`
//!   `Reads`/`Writes`; ties break by `Reducer::Defaults()` order, then id.
//! - `Cascade::Run::Fn(<Store>) -> Vec<String>`: runs each pass through
//!   `Kernel::Fix::Run::Fn` with at most 4 passes; MUST return the steps that
//!   appended rows, and MUST return an empty list when the store is already at
//!   the fixed point.
//! - MUST refuse a cycle in the reducer graph with `Order` naming the cycle.
//! - MUST refuse a runaway after 4 passes naming the steps
//!   (`Kernel::Fix::Error::Enum::Unsettled`).
//! - MUST return any reducer error with its step name.
//!
//! ## Limits
//!
//! - Order is a property of the declared `Reducer` table, not a literal list; a
//!   new reducer joins by declaring its `Reads` and `Writes`.
//! - `After` edges run in their own transactions after commit; a failing
//!   `After` target does not roll the source step back.
//! - Schema index: declaration file only; `Run` owns the ordering and the fixed
//!   point. Callers name the leaves `Cascade::Run::Fn` and
//!   `Cascade::Run::Order`.

#[path = "Cascade/Run.rs"]
pub mod Run;
