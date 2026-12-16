//! # Lexicon::Folder::Composition: shape composition text
//!
//! ## What this is
//!
//! Renders a shape body as the composition column of the reference table:
//! `template` for a quote body, or `Atom |> Shape(Arg)` for a pipe.
//!
//! ## Why it exists
//!
//! The reference table is derived from the same body the folder compiles;
//! keeping the text beside the body grammar avoids a second hand list.
//!
//! ## What it refuses
//!
//! Nothing: a template body is reported as `template`.

use crate::Block::Body;

use crate::Render;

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
						.map(|Each| Render::Text(Each))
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
