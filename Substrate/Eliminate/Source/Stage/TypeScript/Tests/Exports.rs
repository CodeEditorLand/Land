//! # Eliminate::Stage::TypeScript::Tests::Exports: categorized test leaves
//!
//! Schema index: declares the test leaves under `Exports/`; each leaf owns one
//! test.

#[path = "Exports/ExportedSpecifierKept.rs"]
pub mod ExportedSpecifierKept;

#[path = "Exports/ExportedAliasKept.rs"]
pub mod ExportedAliasKept;

#[path = "Exports/ExportedDefaultKept.rs"]
pub mod ExportedDefaultKept;

#[path = "Exports/ExportedFunctionKept.rs"]
pub mod ExportedFunctionKept;

#[path = "Exports/FunctionExportedByNameKept.rs"]
pub mod FunctionExportedByNameKept;

#[path = "Exports/DefaultInitializerInlined.rs"]
pub mod DefaultInitializerInlined;

#[path = "Exports/DefaultInitializerShapes.rs"]
pub mod DefaultInitializerShapes;

#[path = "Exports/DefaultInitializerKept.rs"]
pub mod DefaultInitializerKept;