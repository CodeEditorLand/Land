//! # Syntactic::TypeScript::Emit::String: JavaScript string literals

/// Render one string as a double-quoted JavaScript string literal.
pub fn Fn(Text:&str) -> String {

	crate::TypeScript::Emit::String::Quote::Fn(Text, false)
}

pub mod Quote;
