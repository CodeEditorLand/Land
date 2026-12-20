//! # Lexical::Table: the compiled lexicon
//!
//! ## Contract
//!
//! - One compiled block MUST hold each atom's template and each shape's `ID`,
//!   parameters, folded template and composition text.
//! - `Expand` MUST turn one call/pipe into pieces; `Reference` MUST render the
//!   how-to; a fold error MUST return shape name and cycle path;
//!   duplicate/unknown names MUST be reported by name.
//!
//! ## Limits
//!
//! - Folded once, read many times; expansion is a pure function of lexicon and
//!   call.
//! - No I/O in the table.

use crate::{
	Block::{Block, Body, Declaration},
	Expand,
	Folder::{Composition, Folder},
	Piece,
};

/// One granular atom row.
#[derive(Debug, Clone)]
pub struct Atom {

	/// The atom name.
	pub Name:String,

	/// Its parameter names.
	pub Parameter:Vec<String>,

	/// Its template pieces (`#Input` and `#Param` holes).
	pub Template:Vec<Piece::Piece>,
}

/// One callable shape row.
#[derive(Debug, Clone)]
pub struct Shape {

	/// Stable declaration-order id (1-based).
	pub ID:u16,

	/// The shape name.
	pub Name:String,

	/// Its parameter names.
	pub Parameter:Vec<String>,

	/// Its folded template pieces.
	pub Template:Vec<Piece::Piece>,

	/// Its composition text for the reference table.
	pub Composition:String,
}

/// A compiled lexicon block.
#[derive(Debug, Clone)]
pub struct Table {

	/// True for `L! { local ... }`.
	pub Local:bool,

	/// The local macro name, when stated.
	pub Name:Option<String>,

	/// The atom rows.
	pub Atom:Vec<Atom>,

	/// The shape rows in declaration order.
	pub Shape:Vec<Shape>,
}

impl Table {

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
						Template:Piece::Neutralize(&Each.Template),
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
						Template:Piece::Neutralize(&Each.Template),
						..Each.clone()
					}
				})
				.collect(),
		}
	}
}

/// Compile one parsed block into a table.
pub fn From_Block(Block:Block) -> Result<Table, String> {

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

/// Refuse panic-prone tokens inside a lexeme body.
///
/// A lexicon is the one place that may not reintroduce `.expect(`,
/// `.unwrap(`, `panic!`, `todo!`, `unimplemented!` or `unreachable!`: a
/// refusal is returned by the expander instead. The explicit `Fatal` and
/// `Invariant` declarations are the only allowlisted names.
fn Check_Declaration(Each:&Declaration) -> Result<(), String> {

	if matches!(Each.Name.as_str(), "Fatal" | "Invariant") {
		return Ok(());
	}

	match &Each.Body {
		Body::Template(Pieces) => Check_Panic(&Each.Name, Pieces),

		Body::Pipe(Steps) => {
			for Step in Steps {
				for Argument in &Step.Argument {
					Check_Panic(&Each.Name, Argument)?;
				}
			}

			Ok(())
		},
	}
}

fn Check_Panic(Name:&str, Pieces:&[Piece::Piece]) -> Result<(), String> {

	let mut Previous:Option<String> = None;

	let mut Index = 0;

	while Index < Pieces.len() {
		match &Pieces[Index] {
			Piece::Piece::Group(Group) => Check_Panic(Name, &Group.Pieces)?,

			Piece::Piece::Leaf(Leaf) => {
				let Text = Leaf.Text.as_str();

				if Leaf.Kind == crate::Piece::Kind::Ident {
					if matches!(
						Text,

						"panic" | "todo" | "unimplemented" | "unreachable"
					) {
						if let Some(Piece::Piece::Leaf(Next)) =
							Pieces.get(Index + 1)

						{
							if Next.Text == "!" {
								return Err(format!(
									"lexeme `{Name}` uses forbidden panic \
									 token `{Text}!`; return a refusal or \
									 call `Fatal`/`Invariant`"
								));
							}
						}
					}

					if matches!(
						Text,

						"expect" | "unwrap" | "expect_err" | "unwrap_err"
					) && Previous.as_deref() == Some(".")

					{
						return Err(format!(
							"lexeme `{Name}` uses forbidden panic token \
							 `.{Text}`; return a refusal or call \
							 `Fatal`/`Invariant`"
						));
					}
				}

				if !Leaf.Trivia() {
					Previous = Some(Leaf.Text.clone());
				}
			},
		}

		Index += 1;
	}

	Ok(())
}

impl Table {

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

	/// Expand one call or pipe against this table.
	pub fn Expand(
		&self,

		Input:&[Piece::Piece],
	) -> Result<Vec<Piece::Piece>, String> {
		Expand::Fn(self, Input)
	}

	/// Render the lexicon reference table.
	pub fn Reference(&self) -> String {
		let mut Table = Hosted::Markdown::Table::New(&[
			"ID",

			"Lexeme",

			"Parameter",

			"Composition",
		])
		.Align(&["---:", "---", "---", "---"]);

		for Each in &self.Shape {
			Table = Table.Row(&[
				Each.ID.to_string(),

				format!("`{}`", Each.Name),

				format!("`{}`", Each.Parameter.join(", ")),

				format!("`{}`", Each.Composition),
			]);
		}

		let mut Output = Hosted::Text::Builder::New();

		Output.Text(&Table.Text());

		Output.Text("\nAtom: ");

		Output.Text(
			&self
				.Atom
				.iter()
				.map(|Each| {
					match Each.Parameter.is_empty() {
						true => Each.Name.clone(),

						false => {
							format!(
								"{}({})",

								Each.Name,

								Each.Parameter.join(", ")
							)
						},
					}
				})
				.collect::<Vec<String>>()
				.join(", "),
		);

		Output.Line("");

		Output.Line("");

		Output.Line("Examples:");

		for Each in &self.Shape {
			Output.Line(&format!(
				"- `T!({}({}))`",

				Each.Name,

				Each.Parameter.join(", ")
			));
		}

		Output.Finish()
	}
}
