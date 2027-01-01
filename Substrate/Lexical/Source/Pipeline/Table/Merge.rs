//! # Lexical::Pipeline::Table::Merge: Merge

/// Return this base table with one local table laid over it.
///
/// Local atoms and shapes win on name; every base row not shadowed stays
/// available, so a local lexeme (`A!`, `V!`) can use both its own shapes
/// and the shared Factory shapes in one call or pipe.
pub fn Fn(
	Base: &super::PipelineTable,

	Local: &super::PipelineTable,
) -> super::PipelineTable {
	let mut Atom = Local.Body.Atom.clone();

	let mut Atom_Names: Vec<String> =
		Atom.iter().map(|Each| Each.Name.clone()).collect();

	for Each in &Base.Body.Atom {
		if !Atom_Names.iter().any(|Name| Name == &Each.Name) {
			Atom_Names.push(Each.Name.clone());

			Atom.push(Each.clone());
		}
	}

	let mut Shape = Local.Body.Shape.clone();

	let mut Shape_Names: Vec<String> =
		Shape.iter().map(|Each| Each.Name.clone()).collect();

	for Each in &Base.Body.Shape {
		if !Shape_Names.iter().any(|Name| Name == &Each.Name) {
			Shape_Names.push(Each.Name.clone());

			Shape.push(Each.clone());
		}
	}

	for (Index, Each) in Shape.iter_mut().enumerate() {
		Each.ID = (Index + 1) as u16;
	}

	super::New::Fn(Local.Body.Local, Local.Body.Name.clone(), Atom, Shape)
}

use crate::Pipeline::Table::{
	Atom::TableAtom as Atom,
	Shape::TableShapeRow as Shape,
};
