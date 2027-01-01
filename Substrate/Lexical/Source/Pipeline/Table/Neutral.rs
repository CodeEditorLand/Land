//! # Lexical::Pipeline::Table::Neutral: Neutral

/// A copy whose templates carry only call-site spans. Safe to cache in a
/// proc macro across invocations, where the expander stamps each token
/// with the call-site shape span anyway.
pub fn Fn(Table:&super::PipelineTable) -> super::PipelineTable {

	super::New::Fn(
		Table.Body.Local,

		Table.Body.Name.clone(),

		Table
			.Body
			.Atom
			.iter()
			.map(|Each| {
				Atom {
					Template:Piece::Text::Neutralize::Fn(&Each.Template),
					..Each.clone()
				}
			})
			.collect(),

		Table
			.Body
			.Shape
			.iter()
			.map(|Each| {
				Shape {
					Template:Piece::Text::Neutralize::Fn(&Each.Template),
					..Each.clone()
				}
			})
			.collect(),
	)
}

use crate::{
	Lexeme::Piece,
	Pipeline::Table::{
		Atom::TableAtom as Atom,
		Shape::TableShapeRow as Shape,
	},
};
