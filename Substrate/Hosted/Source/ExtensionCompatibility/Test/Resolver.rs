//! # Hosted::ExtensionCompatibility::Test::Resolver: combined engine, platform, proposal and dependency resolution unit tests
//!
//! ## Contract
//!
//! - One leaf per original unit test; each test function is named `Fn` and
//!   keeps its original body and assertions unchanged.
//!
//! ## Limits
//!
//! - Pure value evaluation; no file system or network access.

mod Combine_Engine_Platform_Proposals_And_Dependencies_In_One_Resolver;
