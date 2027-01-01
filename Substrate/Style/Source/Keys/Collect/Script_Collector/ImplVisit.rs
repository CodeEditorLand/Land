//! # Style::Keys::Collect::Script_Collector::ImplVisit: the OXC visit
//!
//! ## Contract
//!
//! - `impl Visit for Script_Collector::CollectScript_Collector` MUST collect
//!   one object literal whose properties are all static keys, then walk its
//!   children.
//!
//! ## Limits
//!
//! - Skips a container with fewer than two entries or a spread/computed key.

impl<'a> Syntactic::TypeScript::Traverse::Visit<'a>
	for super::CollectScript_Collector<'a>
{
	/// Collect one object literal whose properties are all static keys, then
	/// walk its children.
	fn visit_object_expression(
		&mut self,

		Node: &Syntactic::TypeScript::Oxc::Ast::ast::ObjectExpression<'a>,
	) {
		if Node.properties.len() >= 2 {
			let mut Entries: Vec<super::super::super::Entry::KeysEntryRow> =
				Vec::new();

			let mut Valid = true;

			for Each in &Node.properties {
				let Property = match Each {
					Syntactic::TypeScript::Oxc::Ast::ast::ObjectPropertyKind::ObjectProperty(Each) => {
						Each
					},

					_ => {
						Valid = false;

						break;
					},
				};

				let Key = match &Property.key {
					Syntactic::TypeScript::Oxc::Ast::ast::PropertyKey::StaticIdentifier(Ident) => {
						Ident.name.to_string()
					},

					Syntactic::TypeScript::Oxc::Ast::ast::PropertyKey::StaticStringLiteral(Text) => {
						Text.value.as_str().unwrap_or("").to_string()
					},

					Syntactic::TypeScript::Oxc::Ast::ast::PropertyKey::StaticNumericLiteral(Number) => {
						Number.value.to_string()
					},

					_ => {
						Valid = false;

						break;
					},
				};

				Entries.push(super::super::super::Entry::KeysEntryRow {
					Comment: None,

					End: Property.span.end as usize,

					Key,

					Start: Property.span.start as usize,
				});
			}

			match Valid && Entries.len() >= 2 {
				true => self.Containers.push(
					super::super::super::Object_Literal::KeysObject_Literal {
						Entries,
					},
				),

				false => {},
			}
		}

		Syntactic::TypeScript::Traverse::walk::walk_object_expression(
			self, Node,
		);
	}
}
