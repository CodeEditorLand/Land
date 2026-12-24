//! # Factory::Report: one expansion record on the shared grammar
//!
//! ## Contract
//!
//! - A record MUST carry `Report::Word`, shape name, stable shape ID, call-site
//!   path, origin and input/output digests; `Record::Text::Fn` MUST render one
//!   tab-separated line through `Report::Join`.
//! - A format string at the call site MUST be refused; a non-deterministic
//!   field MUST be refused (no clock or filesystem reads).
//!
//! ## Limits
//!
//! - One record shape lets manifest, refusal and telemetry join on the same
//!   words and IDs.
//! - `Report::Join` owns the separator and cleans tabs/newlines.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DigestOf;

pub mod Manifest;

pub mod Record;
