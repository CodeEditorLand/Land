//! # TestSupport::Scratch: temporary paths for tests
//!
//! ## Contract
//!
//! - Declares `Dir` (a fresh directory), `File` (a fresh file path), `Clean`
//!   (best-effort removal), `Write` (create parents, write one file, return its
//!   path) and `Temp` (a scratch directory guard removed on drop); `Next` owns
//!   the process-local monotonic suffix, `Unique` and `Unique_Dir` add a unique
//!   per-call suffix to a guard or directory path, and `Target` also creates
//!   `<Root>/Target`.
//!
//! ## Limits
//!
//! - Keyed by process id and a caller-owned prefix/name pair; two tests in one
//!   process that share both collide.

pub mod Clean;

pub mod Dir;

pub mod File;

pub mod Next;

pub mod Target;

pub mod Temp;

pub mod Unique;

pub mod Unique_Dir;

pub mod Write;

pub mod Write_Bytes;
