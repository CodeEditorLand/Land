//! # Syntactic::TypeScript::Emit::Node: one OXC-rendered AST node
//!
//! ## Contract
//!
//! - `Fn(Node, Context)` MUST print one OXC AST node through `oxc_codegen`'s
//!   `Gen::print` with the caller's `Context` and return the generated text.
//! - It is the shared form of the former per-Element `Codegen::new()` +
//!   `Node.print(&mut Codegen, Context::default().with_typescript())` +
//!   `into_source_text()` sequence, so no Element names `oxc_codegen` directly.
//!
//! ## Limits
//!
//! - One node only; `Program::Fn`/`Program::Minified::Fn` own whole-program
//!   emission and `Expression::Fn` owns parse-and-print of expression text.
//! - The caller chooses the `Context` (for example
//!   `Context::default().with_typescript()`); no option is guessed here.

/// Print one OXC AST node through `oxc_codegen` with the given context.
pub fn Fn<T: Gen>(Node: &T, Context: Context) -> String {
	let mut Generator = Codegen::new();

	Node.print(&mut Generator, Context);

	Generator.into_source_text()
}

use oxc_codegen::{Codegen, Context, Gen};
