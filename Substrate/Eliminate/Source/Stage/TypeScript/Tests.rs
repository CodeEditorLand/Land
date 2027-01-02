//! # Eliminate::Stage::TypeScript::Tests: the script inliner behaviours

//! Schema index: declares the test leaves under `Tests/`; each leaf owns one
//! test.

#[path = "Tests/Bindings.rs"]
pub mod Bindings;

#[path = "Tests/Exports.rs"]
pub mod Exports;

#[path = "Tests/Functions.rs"]
pub mod Functions;

#[path = "Tests/FreeNames.rs"]
pub mod FreeNames;

#[path = "Tests/Imports.rs"]
pub mod Imports;

#[path = "Tests/Propagate.rs"]
pub mod Propagate;

#[path = "Tests/Promotion.rs"]
pub mod Promotion;

#[path = "Tests/Returns.rs"]
pub mod Returns;

#[path = "Tests/Support.rs"]
pub mod Support;