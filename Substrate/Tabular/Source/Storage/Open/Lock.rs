//! # Tabular::Storage::Open::Lock: single-writer lock helpers
//!
//! ## Contract
//!
//! - `Locked::Fn` MUST recognise the redb single-writer lock refusal;
//!   `Retry::Fn` MUST retry only lock failures with bounded exponential backoff
//!   (12 attempts); `Open_Set::Fn`/`Canonical::Fn` track this process's open
//!   stores.
//!
//! ## Limits
//!
//! - Lock policy only; no store reads or writes.

pub mod Canonical;

pub mod Lock_Attempts;

pub mod Locked;

pub mod Open_Set;

pub mod Retry;
