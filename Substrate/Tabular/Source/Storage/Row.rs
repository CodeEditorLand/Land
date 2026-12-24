//! # Tabular::Storage::Row: one table read into owned bytes, then parsed in parallel
//!
//! ## Contract
//!
//! - Every `Read::Fn` MUST drain a redb cursor into owned key/value bytes, then
//!   parse each row; the answer MUST keep cursor order; `Digest::Fn` MUST hash rows
//!   as sorted `(key, JSON bytes)` pairs.
//! - A borrowed value across threads MUST be refused (copy before parse); an
//!   absent table MUST yield an empty answer, not an error; a reordered answer
//!   MUST be refused.
//!
//! ## Limits
//!
//! - Parse runs on the rayon pool without holding the cursor across threads.
//! - CPU pass over owned bytes; async waits belong on the async runtime.

pub mod Bytes;

pub mod Digest;

pub mod Parse;
