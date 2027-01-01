//! # Tabular::Storage::Open::Access: open the store and its writer handle
//!
//! ## Contract
//!
//! - `Write::Fn` MUST create if absent in `SingleWriter` mode; `Read::Fn` MUST
//!   open read-only and never create the file; `Write_Db::AccessWrite_Db` removes the
//!   store from the in-process open set when dropped.
//!
//! ## Limits
//!
//! - One writer, many readers; no mixed concurrency modes.

pub mod Read;

pub mod Read_Inner;

pub mod Repair;

pub mod Write;

pub mod Write_Db;

pub mod Write_Inner;
