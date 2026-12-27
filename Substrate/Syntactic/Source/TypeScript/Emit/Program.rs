//! # Syntactic::TypeScript::Emit::Program: one OXC-rendered program

/// Print one parsed or generated OXC program through `oxc_codegen`.
pub fn Fn(Program:&Program<'_>) -> String {
	Codegen::new().build(Program).code
}

use oxc_ast::ast::Program;
use oxc_codegen::Codegen;
