//! # Syntactic::TypeScript: a TypeScript file, read as a tree
//!
//! ## Contract
//!
//! - OXC MUST parse one file into declarations and import specifiers; the
//!   `.tsx` second attempt MUST be explicit in code.
//! - A file with parse errors MUST be refused; no silent reinterpretation.
//! - `SourceType::Fn::Fn`/`From_Extension::Fn` MUST be the one
//!   extension-to-`oxc_span::SourceType` mapping every Element calls;
//!   `Parse::Fn::Fn`/`File::Fn`/`Tokens::Fn` MUST be the one OXC `Parser::new`
//!   boundary and `Parse::Diagnostics::Fn` the one diagnostic-to-string
//!   projection.
//! - Declares the TypeScript children `Model` (the typed value/source inventory
//!   and the whole-module `Module::Struct`/`Section::Enum`/`Patch::Struct`
//!   shape) and `Machine` (the Read -> Compose -> Validate -> Render -> Diff ->
//!   Commit state machine over OXC plus the
//!   `Entry::Module::Fn`/`Entry::Declare::Fn` renderers), and `Validate` (the
//!   shared in-process tsrs type-check gate with the structured diagnostic
//!   sink, in-memory overlay and count validator); `Read::Fn::Fn` remains the
//!   summary reader.
//!
//! ## Limits
//!
//! - One parser shared by every Element; no hand scan.
//! - `Fn` returns the summary shape; `Model`/`Machine` are the generation shape
//!   over the same OXC parser.

pub mod Machine;

pub mod Model;

pub mod Parse;

pub mod Read;

pub mod SourceType;

pub mod Validate;
