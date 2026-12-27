//! # TestSupport::Scratch: temporary paths for tests
//!
//! ## Contract
//!
//! - Declares `Dir` (a fresh directory), `File` (a fresh file path) and
//!   `Clean` (best-effort removal).
//!
//! ## Limits
//!
//! - Keyed by process id and a caller-owned prefix/name pair; two tests in one
//!   process that share both collide.

pub mod Clean;

pub mod Dir;

pub mod File;
