//! # Hosted::ExtensionManifest::Test: extension manifest unit tests
//!
//! ## Contract
//!
//! - One leaf per test; `Sample` builds the shared manifest fixture.
//! - Tests cover activation generators, typed contribution rows, normalization
//!   round-trip, NLS resolution, built-in inventory policy and section
//!   validation.
//!
//! ## Limits
//!
//! - Pure value transformations only: no filesystem, clock, process or
//!   environment access.

mod Sample;

mod Derive_Implicit_Events_From_Every_Generator_Section;

mod Give_Non_Runnable_Manifests_No_Activation_Events;

mod Parse_Identity_Contributions_And_Wire_Rows;

mod Omit_Absent_Optional_Fields_And_Reject_Foreign_Schemas;

mod Fall_Back_To_Directory_Identity_And_Resolve_NLS;

mod Classify_Builtin_Inventory_Policy_Consistently;

mod Derive_And_Validate_Typed_Section_Entries_For_Every_Classified_Section;

mod Emit_Held_Law_Rows_For_Absent_Optional_Wire_Fields;
