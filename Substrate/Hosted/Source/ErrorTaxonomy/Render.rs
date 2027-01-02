//! # Hosted::ErrorTaxonomy::Render: pure renderers for the generated Rust and TypeScript projections
//!
//! ## Contract
//!
//! - `Rust::Fn` renders the generated Rust `Common::Generated::ErrorTaxonomy`
//!   projection; `TypeScript::Fn` renders the main `ErrorTaxonomy.ts`
//!   projection; `TypeScriptConstants::Fn` renders the compact
//!   `ErrorTaxonomy/Constants.ts` module.
//! - All are pure functions of `Entry::Table::Const`; Common's build script
//!   owns writing the checked-in files.
//!
//! ## Limits
//!
//! - Pure rendering only: no I/O, no clock, no serialization crate; string
//!   literals escape through `crate::Code::Literal::TypeScript_Fn`.

pub mod Rust;

pub mod TypeScript;

pub mod TypeScriptConstants;

mod Intern;

mod RustMessageFormatters;

mod TypeScriptMessageCatalog;
