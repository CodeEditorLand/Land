//! # Lexical::Pipeline::Table::Merge: Merge

impl super::PipelineTable {
	/// Return this base table with one local table laid over it.
	///
	/// Local atoms and shapes win on name; every base row not shadowed stays
	/// available, so a local lexeme (`A!`, `V!`) can use both its own shapes
	/// and the shared Factory shapes in one call or pipe.
	pub fn Merge(&self, Local:&Table) -> Table {
		let mut Atom = Local.Atom.clone();

		let mut Atom_Names:Vec<String> =
			Atom.iter().map(|Each| Each.Name.clone()).collect();

		for Each in &self.Atom {
			if !Atom_Names.iter().any(|Name| Name == &Each.Name) {
				Atom_Names.push(Each.Name.clone());

				Atom.push(Each.clone());
			}
		}

		let mut Shape = Local.Shape.clone();

		let mut Shape_Names:Vec<String> =
			Shape.iter().map(|Each| Each.Name.clone()).collect();

		for Each in &self.Shape {
			if !Shape_Names.iter().any(|Name| Name == &Each.Name) {
				Shape_Names.push(Each.Name.clone());

				Shape.push(Each.clone());
			}
		}

		for (Index, Each) in Shape.iter_mut().enumerate() {
			Each.ID = (Index + 1) as u16;
		}

		Table { Atom, Local:Local.Local, Name:Local.Name.clone(), Shape }
	}
}

use crate::Pipeline::Table::{
	Atom::TableAtom as Atom,
	Shape::TableShapeRow as Shape,
	PipelineTable as Table,
};
