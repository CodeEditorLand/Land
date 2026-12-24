//! # Reactive::Schedule: pure schedule-time arithmetic
//!
//! ## Contract
//!
//! - `Interval::Fn` MUST parse `Every:<seconds>` or `Every:<seconds>@<instant>`
//!   and return the seconds.
//! - `Due::Is_Due::Fn` MUST compare an instant as `<= Now`; an
//!   `Every:<seconds>` with no `@` is due; an `Every:<seconds>@<instant>` is
//!   due when `<instant> <= Now`.
//! - `Due::After::Fn` MUST advance an ISO-8601 UTC instant by seconds;
//!   `Calendar::Convert::Epoch::Fn` and `Calendar::Convert::Stamp::Fn` MUST
//!   convert between ISO-8601 UTC and Unix seconds.
//!
//! ## Limits
//!
//! - Pure string/time arithmetic; no store reads or row types.

#[path = "Calendar.rs"]
pub mod Calendar;

#[path = "Due.rs"]
pub mod Due;

#[path = "Interval.rs"]
pub mod Interval;
