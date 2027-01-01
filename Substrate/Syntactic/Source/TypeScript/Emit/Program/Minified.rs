//! # Syntactic::TypeScript::Emit::Program::Minified: one compact OXC-rendered program

/// Print one parsed or generated OXC program with `oxc_codegen`'s minified
/// options.
pub fn Fn(Program:&Program<'_>) -> String {

	Codegen::new().with_options(CodegenOptions::minify()).build(Program).code
}

use oxc_ast::ast::Program;

use oxc_codegen::{Codegen, CodegenOptions};
