//! # Reactive::Schedule::Calendar::Civil: pure civil-date arithmetic
//!
//! ## Contract
//!
//! - `Days_In_Month::Fn` returns the day count for a year and month.
//! - `Days_From_Civil::Fn` and `Civil_From_Days::Fn` convert between civil dates
//!   and days from the Unix epoch.
//!
//! ## Limits
//!
//! - Pure arithmetic; proleptic Gregorian calendar only.

pub mod Civil_From_Days;

pub mod Days_From_Civil;

pub mod Days_In_Month;
