//! # Lexical::Declare::Folder::Resolve: Resolve

impl<'a> super::Struct<'a> {
	pub(in crate::Declare::Folder) fn Resolve(
		&self,

		Shape:&Declaration,

		Stack:&mut Vec<String>,
	) -> Result<Vec<Piece>, String> {
		let Name = Shape.Name.clone();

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

		let Output = match &Shape.Body {
			Body::Template(Template) => Ok(Template.clone()),

			Body::Pipe(Step_List) => self.Compose(Shape, Step_List, Stack),
		};

		Stack.pop();

		Output
	}
}

use crate::Declare::Folder::Max_Depth::Const as Max_Depth;
use crate::Declare::Block::Body::Enum as Body;
use crate::Declare::Block::Declaration::Struct as Declaration;
use crate::Lexeme::Piece::Enum as Piece;
