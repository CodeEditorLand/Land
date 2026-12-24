//! # Composite::Test::Catalogue::Material: categorized test leaves
//!
//! Schema index: declares the test leaves under `Material/`; each leaf owns one
//! test.

#[path = "Material/Material_Validates_And_Round_Trips.rs"]
pub mod Material_Validates_And_Round_Trips;

#[path = "Material/Material_Refuses_Invalid_Fields.rs"]
pub mod Material_Refuses_Invalid_Fields;

#[path = "Material/Assembly_Builds_And_Validates.rs"]
pub mod Assembly_Builds_And_Validates;

#[path = "Material/Assembly_Refuses_Empty_And_Duplicates.rs"]
pub mod Assembly_Refuses_Empty_And_Duplicates;

#[path = "Material/Assembly_Normalise_Sorts_Every_List_And_Digest_Is_Stable.rs"]
pub mod Assembly_Normalise_Sorts_Every_List_And_Digest_Is_Stable;
