//! # Reactive::Schedule::Calendar: ISO-8601 UTC and Unix-second conversion
//!
//! ## Contract
//!
//! - `Convert::Epoch::Fn` and `Convert::Stamp::Fn` convert between ISO-8601 UTC
//!   and Unix seconds.
//! - `Civil::Days_In_Month::Fn`, `Civil::Days_From_Civil::Fn` and
//!   `Civil::Civil_From_Days::Fn` own the pure civil-date arithmetic.
//!
//! ## Limits
//!
//! - Pure arithmetic; no external time crate.

#[path = "Calendar/Civil.rs"]
pub mod Civil;

#[path = "Calendar/Convert.rs"]
pub mod Convert;
