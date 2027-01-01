//! # Factory::Test::Library::Report: manifest round-trip
//!
//! ## Contract
//!
//! - `Factory::Report::Manifest::ReportManifest` MUST render, parse and digest back to
//!   the same manifest and refuse a malformed line.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Report/Manifest_Round_Trips.rs"]
pub mod Manifest_Round_Trips;
