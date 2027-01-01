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
//!   and the whole-module
//!   `Module::ModelModule`/`Section::ModuleSection`/`Patch::DeclarePatch`
//!   shape) and `Machine` (the Read -> Compose -> Validate -> Render -> Diff ->
//!   Commit state machine over OXC plus the
//!   `Entry::Module::Fn`/`Entry::Declare::Fn` renderers and the render-only
//!   `Entry::Render::Fn`/`Entry::Render_Module::Fn` entries for callers whose
//!   shared write stage type-checks the final emitted text), and `Validate`
//!   (the shared in-process tsrs type-check gate with the structured diagnostic
//!   sink, in-memory overlay and count validator); `Read::Fn::Fn` remains the
//!   summary reader.
//! - Declares `Traverse` (the shared OXC visitor re-export), `Rewrite` (parse
//!   once, locate AST nodes through OXC, collect drift-proof span edits and
//!   apply them through `Text::Patch`), `Bind` (the one OXC JSON-literal
//!   binding pass for build-time compiled scripts) and `Emit`
//!   (OXC/serde_json/lightningcss emission for strings, expressions, programs,
//!   JSON, CSS string literals and HTML).
//! - Declares `Oxc`, the one raw-toolkit re-export boundary: OXC AST nodes,
//!   allocator, spans, semantic/syntax data, codegen, parser, transformer,
//!   diagnostics, source maps, `lightningcss` and tsrs items are reached
//!   through `Oxc::*`; no Element imports an upstream crate directly (the
//!   Maintain `oxc-facade` validator ratchets it).
//! - `Traverse::Fn(Program, Visitor)` is the shared program-walk entry and
//!   `Emit::Node::Fn(Node, Context)` is the shared single-node emitter.
//!
//! ## Limits
//!
//! - One parser shared by every Element; no hand scan.
//! - `Fn` returns the summary shape; `Model`/`Machine` are the generation shape
//!   over the same OXC parser.
//! - `Rewrite` is the span-preserving edit shape; `Emit` is the emission shape.
//!   Neither resolves modules or writes files.

pub mod Bind;

pub mod Emit;

pub mod Machine;

pub mod Model;

/// Raw-toolkit re-export boundary (`oxc_*`, tsrs, `lightningcss`).
pub mod Oxc;

pub mod Parse;

pub mod Read;

pub mod Rewrite;

pub mod SourceType;

pub mod Traverse;

pub mod Validate;
