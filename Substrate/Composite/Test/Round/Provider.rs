//! # Composite::Test::Round::Provider: categorized test leaves
//!
//! Schema index: declares the test leaves under `Provider/`; each leaf owns one
//! test.

#[path = "Provider/Providers_Qualify_And_Round_Trip.rs"]
pub mod Providers_Qualify_And_Round_Trip;

#[path = "Provider/From_Materials_Builds_Declaration.rs"]
pub mod From_Materials_Builds_Declaration;

#[path = "Provider/Native_Traits_Are_Pure.rs"]
pub mod Native_Traits_Are_Pure;

#[path = "Provider/Predicates_Compose.rs"]
pub mod Predicates_Compose;

#[path = "Provider/Catalogue_Resolves_Every_Address.rs"]
pub mod Catalogue_Resolves_Every_Address;
