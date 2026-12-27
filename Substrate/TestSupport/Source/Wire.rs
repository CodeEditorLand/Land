//! # TestSupport::Wire: wire-key assertions on serialized JSON
//!
//! ## Contract
//!
//! - Declares `Key` (a required canonical wire key) and `Absent` (a legacy
//!   wire key that must not be emitted).
//!
//! ## Limits
//!
//! - Operates on `serde_json::Value` objects only.

pub mod Absent;

pub mod Key;
