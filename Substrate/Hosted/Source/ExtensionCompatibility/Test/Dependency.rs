//! # Hosted::ExtensionCompatibility::Test::Dependency: dependency parsing and missing-dependency refusals unit tests
//!
//! ## Contract
//!
//! - One leaf per original unit test; each test function is named `Fn` and
//!   keeps its original body and assertions unchanged.
//!
//! ## Limits
//!
//! - Pure value evaluation; no file system or network access.

mod Preserve_Dependency_Order_And_Refuse_Missing_Entries;
