//! # Style::Keys::Collect::Script_Collector::ImplVisit: the OXC visit
//!
//! ## Contract
//!
//! - `impl Visit for Script_Collector::Struct` MUST collect one object literal
//!   whose properties are all static keys, then walk its children.
//!
//! ## Limits
//!
//! - Skips a container with fewer than two entries or a spread/computed key.

impl<'a> oxc_ast_visit::Visit<'a> for super::Struct<'a> {

	/// Collect one object literal whose properties are all static keys, then
	/// walk its children.
	fn visit_object_expression(
		&mut self,

		Node:&oxc_ast::ast::ObjectExpression<'a>,
	) {
		if Node.properties.len() >= 2 {
			let mut Entries:Vec<super::super::super::Entry::Struct> =
				Vec::new();

			let mut Valid = true;

			for Each in &Node.properties {
				let Property = match Each {
					oxc_ast::ast::ObjectPropertyKind::ObjectProperty(Each) => {
						Each
					},

					_ => {
						Valid = false;

						break;
					},
				};

				let Key = match &Property.key {
					oxc_ast::ast::PropertyKey::StaticIdentifier(Ident) => {
						Ident.name.to_string()
					},

					oxc_ast::ast::PropertyKey::StaticStringLiteral(Text) => {
						Text.value.as_str().unwrap_or("").to_string()
					},

					oxc_ast::ast::PropertyKey::StaticNumericLiteral(Number) => {
						Number.value.to_string()
					},

					_ => {
						Valid = false;

						break;
					},
				};

				Entries.push(super::super::super::Entry::Struct {
					End:Property.span.end as usize,

					Key,

					Start:Property.span.start as usize,
				});
			}

			match Valid && Entries.len() >= 2 {
				true => {
					self.Containers.push(
						super::super::super::Container::Struct { Entries },
					)
				},

				false => {},
			}
		}

		oxc_ast_visit::walk::walk_object_expression(self, Node);
	}
}
