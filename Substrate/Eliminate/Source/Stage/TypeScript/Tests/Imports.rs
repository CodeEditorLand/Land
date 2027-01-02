//! # Eliminate::Stage::TypeScript::Tests::Imports: categorized lazy-import test leaves
//!
//! Schema index: declares the test leaves under `Imports/`; each leaf owns one
//! test.

#[path = "Imports/LazyDefaultConverted.rs"]
pub mod LazyDefaultConverted;

#[path = "Imports/CallerAwaitPropagated.rs"]
pub mod CallerAwaitPropagated;

#[path = "Imports/KeptImports.rs"]
pub mod KeptImports;
