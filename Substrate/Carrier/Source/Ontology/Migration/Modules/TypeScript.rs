//! # Carrier::Ontology::Migration::Modules::TypeScript: TypeScript/JavaScript declarations outside the core projections module inventory shard
//!
//! ## Contract
//!
//! - File-granular module inventory rows for 0 module files owned by TypeScript/JavaScript declarations outside the core projections;
//!   each row records the file path, its inline module names and the shared namespace classification.
//!
//! ## Limits
//!
//! - Data only; validation lives in `Validation::Validate_Modules`.
use super::ModuleFileRow;
use super::super::Entry::DeclarationOrigin;


pub static FILES: &[ModuleFileRow::Struct] = &[
];
