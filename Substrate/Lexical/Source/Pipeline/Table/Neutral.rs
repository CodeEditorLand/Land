//! # Lexical::Pipeline::Table::Neutral: Neutral

use crate::Pipeline::Table::Atom::Struct as Atom;
use crate::Pipeline::Table::Shape::Struct as Shape;
use crate::Pipeline::Table::Struct as Table;
use crate::Lexeme::Piece as Piece;

impl super::Struct {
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
