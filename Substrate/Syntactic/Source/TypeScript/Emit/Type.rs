//! # Syntactic::TypeScript::Emit::Type: typed type-tail text through OXC
//!
//! ## Contract
//!
//! - `Text(Type)` renders one `Model::Type` tail through the machine's OXC
//!   type printer and returns its canonical text; generators and sections never
//!   assemble type-expression text themselves.
//!
//! ## Limits
//!
//! - Text rendering only; declaration/module assembly stays with
//!   `Emit::Section`/`Emit::Module`.

/// Render one model type tail as text through OXC.
pub fn Text(Type: &Type) -> Result<String, String> {
	let Allocator = Allocator::default();

	crate::TypeScript::Machine::Render::Type_Text::Fn(Type, &Allocator)
}

use oxc_allocator::Allocator;

use crate::TypeScript::Model::Type::TypeScriptModelEnum as Type;
