//! # Reactive::Schedule::Calendar::Civil: pure civil-date arithmetic
//!
//! ## Contract
//!
//! - `Days_In_Month::Fn` returns the day count for a year and month.
//! - `Days_From_Civil::Fn` and `Civil_From_Days::Fn` convert between civil
//!   dates and days from the Unix epoch.
//!
//! ## Limits
//!
//! - Pure arithmetic; proleptic Gregorian calendar only.

#[path = "Civil/Civil_From_Days.rs"]
pub mod Civil_From_Days;

#[path = "Civil/Days_From_Civil.rs"]
pub mod Days_From_Civil;

#[path = "Civil/Days_In_Month.rs"]
pub mod Days_In_Month;
