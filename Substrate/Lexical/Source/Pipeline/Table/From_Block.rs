//! # Lexical::Pipeline::Table::From_Block: From_Block

use crate::Pipeline::Table::Atom::Struct as Atom;
use crate::Pipeline::Table::Shape::Struct as Shape;
use crate::Pipeline::Table::Struct as Table;
use crate::Pipeline::Table::Check_Declaration::Fn as Check_Declaration;
use crate::Declare::Block::Struct as Block;
use crate::Declare::Block::Body::Enum as Body;
use crate::Declare::Block::Declaration::Struct as Declaration;
use crate::Declare::Folder::Struct as Folder;
use crate::Declare::Folder::Composition as Composition;

/// Compile one parsed block into a table.
pub fn Fn(Block:Block) -> Result<Table, String> {
	let Atom_List:Vec<Declaration> =
		Block.Entry.iter().filter(|Each| Each.Is_Atom).cloned().collect();

	let Shape_List:Vec<&Declaration> =
		Block.Entry.iter().filter(|Each| !Each.Is_Atom).collect();

	let mut Atom_Seen:Vec<(&str, usize)> = Vec::new();

	for Each in &Atom_List {
		let Key = (Each.Name.as_str(), Each.Parameter.len());

		if Atom_Seen.contains(&Key) {
			return Err(format!(
				"atom `{}` with {} parameters is declared more than once",
				Each.Name,
				Each.Parameter.len()
			));
		}

		Atom_Seen.push(Key);
	}

	let mut Shape_Seen:Vec<&str> = Vec::new();

	for Each in &Shape_List {
		if Shape_Seen.contains(&Each.Name.as_str()) {
			return Err(format!(
				"shape `{}` is declared more than once",
				Each.Name
			));
		}

		Shape_Seen.push(&Each.Name);
	}

	let Folder = Folder::New(&Atom_List, &Shape_List);

	let mut Atom = Vec::new();

	for Each in &Atom_List {
		Check_Declaration(Each)?;

		let Body::Template(Template) = &Each.Body else {
			return Err(format!(
				"atom `{}` must be a `quote {{ ... }}` template",
				Each.Name
			));
		};

		Atom.push(Atom {
			Name:Each.Name.clone(),

			Parameter:Each.Parameter.clone(),

			Template:Template.clone(),
		});
	}

	let mut Shape = Vec::new();

	for (Index, Each) in Shape_List.iter().enumerate() {
		Check_Declaration(Each)?;

		let Template = Folder.Fold(Each)?;

		Shape.push(Shape {
			Composition:Composition::Fn(&Each.Body),

			ID:(Index + 1) as u16,

			Name:Each.Name.clone(),

			Parameter:Each.Parameter.clone(),

			Template,
		});
	}

	Ok(Table { Atom, Local:Block.Local, Name:Block.Name, Shape })
}
