//! # Syntactic::TypeScript::Traverse: one shared OXC traversal entry
//!
//! ## Contract
//!
//! - `Visit`, `walk`, `VisitMut` and `walk_mut` MUST be OXC's own traversal
//!   re-exported under one shared path, so Elements do not carry parallel
//!   walkers.
//! - `Fn(Program, Visitor)` MUST run `visit_program` once over the parsed AST.
//! - A visitor file imports `Visit`/`walk`/`walk_mut` from here and never names
//!   `oxc_ast_visit`; `Traverse::Fn(Program, &mut Visitor)` is the shared walk
//!   entry (equivalent to `Visitor.visit_program(Program)`).
//!
//! ## Limits
//!
//! - Traversal only; no semantic scoping. Use OXC's `SemanticBuilder` when a
//!   pass needs resolved symbols.

/// Run one OXC visitor over a parsed program.
pub fn Fn<'a, V: Visit<'a>>(Program: &Program<'a>, Visitor: &mut V) {
	Visitor.visit_program(Program);
}

pub use oxc_ast_visit::{Visit, VisitMut, walk, walk_mut};
use oxc_ast::ast::Program;
