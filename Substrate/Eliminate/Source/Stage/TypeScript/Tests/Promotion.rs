//! # Eliminate::Stage::TypeScript::Tests::Promotion: categorized promotion-diff test leaves
//!
//! Schema index: declares the test leaves under `Promotion/`; each leaf owns
//! one test.

#[path = "Promotion/DefaultExportPromoted.rs"]
pub mod DefaultExportPromoted;

#[path = "Promotion/ExportedAliasPromoted.rs"]
pub mod ExportedAliasPromoted;
