//! # Hosted::ErrorTaxonomy::Test: ErrorTaxonomy unit tests
//!
//! ## Contract
//!
//! - One leaf per test; asserts code/variant uniqueness, legacy round-trips,
//!   unknown-code classification, template rendering, wire mappings and
//!   boundary helpers.
//!
//! ## Limits
//!
//! - Pure; runs inside `cargo test -p Hosted`.

mod Keep_Codes_Unique_And_Well_Formed;

mod Map_Every_Legacy_Variant_Once_And_Round_Trip;

mod Classify_Unknown_Code_To_Catch_All_And_Preserve_Raw;

mod Render_Templates_Through_Shared_Placeholder_Owner_And_Keep_Unknown;

mod Resolve_Wire_Mappings_And_Unknown_Statuses_To_Catch_All;

mod Classify_Boundary_Text_Into_Typed_Failure_And_Project_Canonical_Row;
