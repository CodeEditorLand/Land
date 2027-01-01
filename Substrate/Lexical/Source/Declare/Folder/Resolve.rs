//! # Lexical::Declare::Folder::Resolve: Resolve

impl<'a> super::DeclareFolder<'a> {
	pub(in crate::Declare::Folder) fn Resolve(
		&self,

		Shape: &Declaration,

		Stack: &mut Vec<String>,
	) -> Result<Vec<Piece>, String> {
		let Name = Shape.Body.Name.clone();

		if Stack.iter().any(|Each| Each == &Name) {
			let mut Path = Stack.clone();

			Path.push(Name.clone());

			return Err(format!(
				"shape `{Name}` folds into itself: {}",
				Path.join(" -> ")
			));
		}

		if Stack.len() >= Max_Depth {
			return Err(format!(
				"shape `{Name}` exceeds the fold depth of {Max_Depth}"
			));
		}

		Stack.push(Name);

		let Output = match &Shape.Body.Body {
			Body::Template(Template) => Ok(Template.clone()),

			Body::Pipe(Step_List) => self.Compose(Shape, Step_List, Stack),
		};

		Stack.pop();

		Output
	}
}

use crate::{
	Declare::{
		Block::{
			Body::BlockBodyEnumType as Body,
			Declaration::BlockDeclaration as Declaration,
		},
		Folder::Max_Depth::Const as Max_Depth,
	},
	Lexeme::Piece::LexemePiece as Piece,
};
