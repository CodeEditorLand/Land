//! # Lexical::Declare::Folder::Composition: shape composition text
//!
//! ## Contract
//!
//! - `Fn` MUST render a shape body as the reference composition column:
//!   `template` for a quote body, or `Atom |> Shape(Arg)` for a pipe.
//! - A template body MUST be reported as `template`.
//!
//! ## Limits
//!
//! - Text derives from the same body the folder compiles; no hand list.
//! - Reference table only.

/// The composition text of a shape's body for the reference table.
pub fn Fn(Body:&Body) -> String {
	match Body {
		Body::Template(_) => String::from("template"),

		Body::Pipe(Step_List) => {
			Step_List
				.iter()
				.map(|Step| {
					let Argument:Vec<String> = Step
						.Argument
						.iter()
						.map(|Each| Render::Text::Fn(Each))
						.collect();

					match Argument.is_empty() {
						true => Step.Name.clone(),

						false => {
							format!("{}({})", Step.Name, Argument.join(", "))
						},
					}
				})
				.collect::<Vec<String>>()
				.join(" |> ")
		},
	}
}

use crate::Declare::Block::Body::Enum as Body;
use crate::Lexeme::Render as Render;
