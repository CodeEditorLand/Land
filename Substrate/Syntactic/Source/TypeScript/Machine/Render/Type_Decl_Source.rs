//! # Syntactic::TypeScript::Machine::Render::Type_Decl_Source: Type_Decl_Source

/// Build the parse skeleton source for one typed type alias or interface
/// declaration, including its doc comment, generic parameters and members.
///
/// The declaration text is parsed by OXC and printed through the shared
/// program printer so every member doc comment attaches to a parser node and
/// every member type goes through `Type_Text`; no generator prints this text.
pub(in crate::TypeScript::Machine) fn Fn(
	Declaration: &Model::Declare::Type_Decl::DeclareType_Decl,

	Allocator: &Allocator,
) -> Result<String, String> {
	let mut Out = String::new();

	if let Some(Doc) = &Declaration.Body.Doc {
		Out.push_str(Doc);

		Out.push('\n');
	}

	if Declaration.Body.Export {
		Out.push_str("export ");
	}

	let mut Params = String::new();

	if !Declaration.Body.Type_Params.is_empty() {
		let mut Entries: Vec<String> = Vec::new();

		for Each in &Declaration.Body.Type_Params {
			let mut Entry = String::new();

			Entry.push_str(&Each.Name);

			if let Some(Constraint) = &Each.Constraint {
				Entry.push_str(" extends ");

				Entry.push_str(&Type_Text(Constraint, Allocator)?);
			}

			if let Some(Default) = &Each.Default {
				Entry.push_str(" = ");

				Entry.push_str(&Type_Text(Default, Allocator)?);
			}

			Entries.push(Entry);
		}

		Params.push('<');

		Params.push_str(&Entries.join(", "));

		Params.push('>');
	}

	match &Declaration.Body.Alias {
		Some(Alias) => {
			Out.push_str("type ");

			Out.push_str(&Declaration.Body.Name);

			Out.push_str(&Params);

			Out.push_str(" = ");

			Out.push_str(&Type_Text(Alias, Allocator)?);

			Out.push(';');
		},

		None => {
			Out.push_str("interface ");

			Out.push_str(&Declaration.Body.Name);

			Out.push_str(&Params);

			if !Declaration.Body.Extends.is_empty() {
				Out.push_str(" extends ");

				Out.push_str(&Declaration.Body.Extends.join(", "));
			}

			Out.push_str(" {\n");

			for Each in &Declaration.Body.Members {
				if let Some(Doc) = &Each.Body.Doc {
					Out.push_str(Doc);

					Out.push('\n');
				}

				match &Each.Body.Method {
					Some(Method) => {
						Out.push_str(&Each.Body.Name);

						Out.push('(');

						let mut Entries: Vec<String> = Vec::new();

						for Param in &Method.Params {
							let mut Entry = String::new();

							Entry.push_str(&Param.Name);

							Entry.push_str(": ");

							Entry.push_str(&Type_Text(&Param.Type, Allocator)?);

							Entries.push(Entry);
						}

						Out.push_str(&Entries.join(", "));

						Out.push_str("): ");

						Out.push_str(&Type_Text(&Each.Body.Type, Allocator)?);

						Out.push(';');
					},

					None => {
						if Each.Body.Readonly {
							Out.push_str("readonly ");
						}

						Out.push_str(&Each.Body.Name);

						if Each.Body.Optional {
							Out.push('?');
						}

						Out.push_str(": ");

						Out.push_str(&Type_Text(&Each.Body.Type, Allocator)?);

						Out.push(';');
					},
				}

				Out.push('\n');
			}

			Out.push('}');
		},
	}

	Ok(Out)
}

use oxc_allocator::Allocator;

use crate::TypeScript::{Machine::Render::Type_Text::Fn as Type_Text, Model};
