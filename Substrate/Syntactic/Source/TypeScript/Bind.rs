//! # Syntactic::TypeScript::Bind: bind JSON values into placeholder identifiers
//!
//! ## Contract
//!
//! - `Fn(Source, Values) -> Result<String, String>`: parses one compiled script
//!   with `Parse::Fn::Fn`, replaces every identifier expression named in the
//!   JSON object `Values` with that value parsed as a JavaScript expression
//!   through `Parse::Expression::Fn`, and emits the compact script through
//!   `Emit::Program::Minified::Fn`.
//! - A script that does not parse, a binding that is not an object, or a value
//!   that is not serialisable or not an expression is refused as `Err`;
//!   placeholders are never patched as raw text, so occurrences inside strings
//!   or comments are left untouched.
//!
//! ## Limits
//!
//! - Only `Expression::Identifier` references are bound; property names,
//!   declaration ids and labels are not. Binding is all-or-nothing per call:
//!   every provided value is serialised even when the script never references
//!   it.
//! - The check is syntactic; a shadowed local with the same name is bound too.

/// Bind JSON values into the placeholder identifiers of one compiled script.
///
/// # Errors
///
/// Returns a message when `Values` is not an object, the script does not
/// parse, or one binding is not a serialisable JavaScript expression.
pub fn Fn(Source: &str, Values: &serde_json::Value) -> Result<String, String> {
	let Some(Object) = Values.as_object() else {
		return Err(String::from("script bindings must be a JSON object"));
	};

	let Allocator = Allocator::default();

	let Parsed = Parse::Fn::Fn(&Allocator, Source, SourceType::unambiguous());

	let Diagnostics = Parse::Diagnostics::Fn(&Parsed);

	if !Diagnostics.is_empty() {
		return Err(format!(
			"script does not parse: {}",
			Diagnostics.join("; ")
		));
	}

	let mut Program = Parsed.program;

	let Serialized: Vec<(String, String)> = Object
		.iter()
		.map(|(Name, Value)| {
			serde_json::to_string(Value)
				.map(|Text| (Name.clone(), Text))
				.map_err(|Error| {
					format!("value for `{Name}` is not serialisable: {Error}")
				})
		})
		.collect::<Result<_, _>>()?;

	let mut Binder =
		Binder { Allocator: &Allocator, Values: &Serialized, Error: None };

	Binder.visit_program(&mut Program);

	if let Some(Error) = Binder.Error {
		return Err(Error);
	}

	Ok(Emit::Program::Minified::Fn(&Program))
}

/// AST visitor that swaps placeholder identifier expressions for JSON literals.
struct Binder<'a> {
	Allocator: &'a Allocator,

	Values: &'a [(String, String)],

	Error: Option<String>,
}

impl<'a> VisitMut<'a> for Binder<'a> {
	fn visit_expression(&mut self, It: &mut Expression<'a>) {
		let Name = match &*It {
			Expression::Identifier(Identifier) => {
				Some(Identifier.name.as_str())
			},

			_ => None,
		};

		if let Some(Name) = Name {
			let Values = self.Values;

			let JSON = Values
				.iter()
				.find(|(Key, _)| Key.as_str() == Name)
				.map(|(_, JSON)| JSON.as_str());

			if let Some(JSON) = JSON {
				let Allocator = self.Allocator;

				match Parse::Expression::Fn(Allocator, JSON, SourceType::mjs())
				{
					Ok(Value) => {
						*It = Value;
					},

					Err(Diagnostics) => {
						let Messages: Vec<String> = Diagnostics
							.into_iter()
							.map(|Each| Each.Body.Message)
							.collect();

						self.Error = Some(format!(
							"value for `{Name}` is not a JavaScript expression: {}",
							Messages.join("; ")
						));
					},
				}

				return;
			}
		}

		walk_mut::walk_expression(self, It);
	}
}

use oxc_allocator::Allocator;
use oxc_ast::ast::Expression;
use oxc_span::SourceType;

use crate::TypeScript::{
	Emit,
	Parse,
	Traverse::{VisitMut, walk_mut},
};
