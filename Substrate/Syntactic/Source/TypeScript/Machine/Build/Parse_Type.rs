//! # Syntactic::TypeScript::Machine::Build::Parse_Type: Parse_Type

/// Parse one authored type expression with OXC in the caller's arena through
/// the one shared `Parse::Type::Fn` boundary.
pub(in crate::TypeScript::Machine) fn Fn<'a>(
	Text:&str,

	Allocator:&'a Allocator,
) -> Result<TSType<'a>, String> {

	match crate::TypeScript::Parse::Type::Fn(Allocator, Text) {
		Ok(Type) => Ok(Type),

		Err(Diagnostics) => {
			Err(format!(
				"TypeScript machine: {}",

				Diagnostics
					.first()
					.map(|Each| Each.Body.Message.as_str())
					.unwrap_or("invalid type")
			))
		},
	}
}

use oxc_allocator::Allocator;

use oxc_ast::ast::TSType;
