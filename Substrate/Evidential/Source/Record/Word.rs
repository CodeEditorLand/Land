//! # Evidential::Record::Word: the closed record vocabulary
//!
//! ## Contract
//!
//! - `Enum`: the closed set of record words every verb, build step or
//!   telemetry plane may print.
//! - `Enum::All()` enumerates every record word; `Enum::Parse(<Name>)` returns
//!   the matching word or `None`; `Enum::Name()` returns its lowercase
//!   spelling.
//!
//! ## Limits
//!
//! - The vocabulary names records; it does not decide when a producer emits
//!   one.

pub mod All;

pub mod Enum;

pub mod Name;

pub mod Parse;
