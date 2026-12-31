//! # Lexical::Pipeline::Table::Neutral: Neutral

impl super::PipelineTable {
	/// A copy whose templates carry only call-site spans. Safe to cache in a
	/// proc macro across invocations, where the expander stamps each token
	/// with the call-site shape span anyway.
	pub fn Neutral(&self) -> Table {
		Table {
			Atom:self
				.Atom
				.iter()
				.map(|Each| {
					Atom {
						Template:Piece::Text::Neutralize::Fn(&Each.Template),
						..Each.clone()
					}
				})
				.collect(),

			Local:self.Local,

			Name:self.Name.clone(),

			Shape:self
				.Shape
				.iter()
				.map(|Each| {
					Shape {
						Template:Piece::Text::Neutralize::Fn(&Each.Template),
						..Each.clone()
					}
				})
				.collect(),
		}
	}
}

use crate::{
	Lexeme::Piece,
	Pipeline::Table::{
		Atom::TableAtom as Atom,
		Shape::TableShapeRow as Shape,
		PipelineTable as Table,
	},
};
