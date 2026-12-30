//! # TestSupport::Scratch: temporary paths for tests
//!
//! ## Contract
//!
//! - Declares `Dir` (a fresh directory), `File` (a fresh file path), `Clean`
//!   (best-effort removal), `Write` (create parents, write one file, return its
//!   path) and `Temp` (a scratch directory guard removed on drop).
//!
//! ## Limits
//!
//! - Keyed by process id and a caller-owned prefix/name pair; two tests in one
//!   process that share both collide.

pub mod Clean;

pub mod Dir;

pub mod File;

pub mod Temp;

pub mod Write;
