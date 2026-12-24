//! # Evidential::Field: fold a field to one line and test its shape
//!
//! ## Contract
//!
//! - `Clean::Fn(<Value>)` MUST fold tabs, newlines and carriage returns to
//!   single spaces.
//! - `Single_Line::Fn(<Value>)` MUST answer whether `Value` contains no tab,
//!   newline or carriage return.
//!
//! ## Limits
//!
//! - Pure string helpers; no I/O and no record vocabulary.

pub mod Clean;

pub mod Single_Line;
