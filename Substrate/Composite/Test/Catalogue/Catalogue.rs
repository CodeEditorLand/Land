//! # Composite::Test::Catalogue::Catalogue: categorized test leaves
//!
//! Schema index: declares the test leaves under `Catalogue/`; each leaf owns
//! one test.

#[path = "Catalogue/Catalogue_Validates_Twelve_By_Four.rs"]
pub mod Catalogue_Validates_Twelve_By_Four;

#[path = "Catalogue/Catalogue_Resolves_And_Rejects_Unknown_Addresses.rs"]
pub mod Catalogue_Resolves_And_Rejects_Unknown_Addresses;

#[path = "Catalogue/Division_Numbers_Names_Operations_And_Find.rs"]
pub mod Division_Numbers_Names_Operations_And_Find;
