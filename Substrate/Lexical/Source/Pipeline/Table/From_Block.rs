//! # Lexical::Pipeline::Table::From_Block: From_Block

/// Compile one parsed block into a table.
pub fn Fn(Block: Block) -> Result<Table, String> {
	let Atom_List: Vec<Declaration> = Block
		.Body
		.Entry
		.iter()
		.filter(|Each| Each.Body.Is_Atom)
		.cloned()
		.collect();

	let Shape_List: Vec<&Declaration> =
		Block.Body.Entry.iter().filter(|Each| !Each.Body.Is_Atom).collect();

	let mut Atom_Seen: Vec<(&str, usize)> = Vec::new();

	for Each in &Atom_List {
		let Key = (Each.Body.Name.as_str(), Each.Body.Parameter.len());

		if Atom_Seen.contains(&Key) {
			return Err(format!(
				"atom `{}` with {} parameters is declared more than once",
				Each.Body.Name,
				Each.Body.Parameter.len()
			));
		}

		Atom_Seen.push(Key);
	}

	let mut Shape_Seen: Vec<&str> = Vec::new();

	for Each in &Shape_List {
		if Shape_Seen.contains(&Each.Body.Name.as_str()) {
			return Err(format!(
				"shape `{}` is declared more than once",
				Each.Body.Name
			));
		}

		Shape_Seen.push(&Each.Body.Name);
	}

	let Folder = Folder::New(&Atom_List, &Shape_List);

	let mut Atom = Vec::new();

	for Each in &Atom_List {
		Check_Declaration(Each)?;

		let Body::Template(Template) = &Each.Body.Body else {
			return Err(format!(
				"atom `{}` must be a `quote {{ ... }}` template",
				Each.Body.Name
			));
		};

		Atom.push(Atom {
			Name: Each.Body.Name.clone(),

			Parameter: Each.Body.Parameter.clone(),

			Template: Template.clone(),
		});
	}

	let mut Shape = Vec::new();

	for (Index, Each) in Shape_List.iter().enumerate() {
		Check_Declaration(Each)?;

		let Template = Folder.Fold(Each)?;

		Shape.push(Shape {
			Composition: Composition::Fn(&Each.Body.Body),

			ID: (Index + 1) as u16,

			Name: Each.Body.Name.clone(),

			Parameter: Each.Body.Parameter.clone(),

			Template,
		});
	}

	Ok(super::New::Fn(Block.Body.Local, Block.Body.Name.clone(), Atom, Shape))
}

use crate::{
	Declare::{
		Block::{
			Body::BlockBodyEnumType as Body,
			Declaration::BlockDeclaration as Declaration,
			DeclareBlock as Block,
		},
		Folder::{Composition, DeclareFolder as Folder},
	},
	Pipeline::Table::{
		Atom::TableAtom as Atom,
		Check_Declaration::Fn as Check_Declaration,
		PipelineTable as Table,
		Shape::TableShapeRow as Shape,
	},
};
