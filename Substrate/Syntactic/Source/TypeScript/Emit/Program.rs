//! # Syntactic::TypeScript::Emit::Program: one OXC-rendered program
//!
//! ## Contract
//!
//! - `Fn` prints a parsed or generated OXC program through `oxc_codegen`'s
//!   default options.
//! - `Minified::Fn` is the one compact emitter for build-time compiled scripts
//!   that are embedded as string payloads; it uses `CodegenOptions::minify()`.

pub mod Minified;

/// Print one parsed or generated OXC program through `oxc_codegen`.
pub fn Fn(Program: &Program<'_>) -> String {
	Codegen::new().build(Program).code
}

use oxc_ast::ast::Program;
use oxc_codegen::Codegen;
