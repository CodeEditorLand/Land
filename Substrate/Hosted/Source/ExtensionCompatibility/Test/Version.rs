//! # Hosted::ExtensionCompatibility::Test::Version: semver and placement ordering unit tests
//!
//! ## Contract
//!
//! - One leaf per original unit test; each test function is named `Fn` and
//!   keeps its original body and assertions unchanged.
//!
//! ## Limits
//!
//! - Pure value evaluation; no file system or network access.

mod Preserve_Marketplace_And_Placement_Rules_In_Version_Ordering;
