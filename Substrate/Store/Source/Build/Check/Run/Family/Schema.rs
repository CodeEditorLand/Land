//! # LibraryStore::Build::Check::Run::Family::Schema: check-table, family-declaration and schema-migration checks
//!
//! Router for the schema children; each child owns its contract.

#[path = "Check_Consistent.rs"]
pub mod Check_Consistent;

#[path = "Every_Family_Has_A_Digest.rs"]
pub mod Every_Family_Has_A_Digest;

#[path = "Every_Family_Has_A_Reference.rs"]
pub mod Every_Family_Has_A_Reference;

#[path = "Every_Family_Is_Converted.rs"]
pub mod Every_Family_Is_Converted;

#[path = "Every_Schema_Has_A_Major.rs"]
pub mod Every_Schema_Has_A_Major;

#[path = "Family_Consistent.rs"]
pub mod Family_Consistent;

#[path = "Schema_Migration_Safe.rs"]
pub mod Schema_Migration_Safe;
