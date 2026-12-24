//! # Tabular::Storage::Open: one writer, many read-only readers (redb SingleWriter)
//!
//! ## Contract
//!
//! - `Access::Write::Fn` MUST create if absent in `SingleWriter` mode;
//!   `Access::Read::Fn` MUST open read-only in the same mode, never take the
//!   write lock, never create the file.
//! - Reading an absent store MUST error, never silently create; every process
//!   MUST open in `SingleWriter`.
//! - `Locked(Cause) -> bool`: whether an error is the redb single-writer lock
//!   refusal.
//! - `Lock::Retry::Fn(Op)`: retries a store operation that fails only on
//!   `Locked`, with bounded exponential backoff (12 attempts).
//!
//! ## Limits
//!
//! - A live writer and readers may share the file; readers follow commits.
//! - No mixed concurrency modes.

pub mod Access;

pub mod Lock;
