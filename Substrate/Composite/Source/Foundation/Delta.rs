//! # Composite::Delta: one reversible change between two values
//!
//! ## Contract
//!
//! - `Delta` is a pure change record; `Changed`, `Is_Unchanged`, `Between`,
//!   `Reverse` and `Digest` read or derive it.
//!
//! ## Limits
//!
//! - Value only; applying a delta is the caller's job.

pub mod Delta;
