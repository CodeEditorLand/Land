//! # Lexical::Carrier: canonical Container rows for declaration blocks, declarations and compiled tables
//!
//! ## Contract
//!
//! - `BlockKind`, `DeclarationKind` and `TableKind` are the canonical Container
//!   subjects for the lexeme definition compiler; each `*Row` alias is
//!   `Carrier::Container<*Kind>`.
//! - `Block_From`, `Declaration_From` and `Table_From` project existing lexeme
//!   values into canonical rows.
//!
//! ## Limits
//!
//! - Row projection only; lexing, folding, compilation and expansion stay in
//!   the existing modules.

/// Typed body of one declaration block row.
pub mod BlockBody {
	/// One declaration block row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierBlockBody {
		/// True for `L! { local ... }`.
		pub Local: bool,
		/// Local macro name, when stated.
		pub Name: Option<String>,
		/// Number of declarations in source order.
		pub Entries: u64,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one declaration block row body.
pub fn Validate_Block(
	Body: &BlockBody::CarrierBlockBody,
) -> Result<(), String> {
	if Body.Local
		&& Body.Name.as_deref().is_some_and(|Name| Name.trim().is_empty())
	{
		return Err(String::from("block: local macro name must not be empty"));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	BlockKind,
	"Block",
	BlockBody::CarrierBlockBody,
	Validate_Block
);
/// Canonical declaration block Container row alias.
pub type BlockRow = ::Carrier::Container<BlockKind>;
/// Projects one declaration block into its canonical Container row.
pub fn Block_From(Block: &crate::Declare::Block::DeclareBlock) -> BlockRow {
	let ID = format!(
		"block/{}/{}",
		if Block.Local { "local" } else { "shared" },
		Block.Name.clone().unwrap_or_else(|| String::from("lexeme"))
	);
	BlockKind::Row_Of(
		ID,
		BlockBody::CarrierBlockBody {
			Local: Block.Local,
			Name: Block.Name.clone(),
			Entries: Block.Entry.len() as u64,
			Provenance: String::from("Lexical::Declare"),
		},
	)
}

/// Typed body of one atom or shape declaration row.
pub mod DeclarationBody {
	/// One declaration row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierDeclarationBody {
		/// True for an `atom`, false for a `shape`.
		pub Is_Atom: bool,
		/// Declared name.
		pub Name: String,
		/// Declared parameter names.
		pub Parameters: Vec<String>,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one declaration row body.
pub fn Validate_Declaration(
	Body: &DeclarationBody::CarrierDeclarationBody,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("declaration: name must not be empty"));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	DeclarationKind,
	"Declaration",
	DeclarationBody::CarrierDeclarationBody,
	Validate_Declaration
);
/// Canonical declaration Container row alias.
pub type DeclarationRow = ::Carrier::Container<DeclarationKind>;
/// Projects one atom or shape declaration into its canonical Container row.
pub fn Declaration_From(
	Declaration: &crate::Declare::Block::Declaration::BlockDeclaration,
) -> DeclarationRow {
	DeclarationKind::Row_Of(
		format!(
			"{}/{}",
			if Declaration.Is_Atom { "atom" } else { "shape" },
			Declaration.Name
		),
		DeclarationBody::CarrierDeclarationBody {
			Is_Atom: Declaration.Is_Atom,
			Name: Declaration.Name.clone(),
			Parameters: Declaration.Parameter.clone(),
			Provenance: String::from("Lexical::Declare"),
		},
	)
}

/// Typed body of one compiled lexicon table row.
pub mod TableBody {
	/// One compiled table row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierTableBody {
		/// True for `L! { local ... }`.
		pub Local: bool,
		/// Local macro name, when stated.
		pub Name: Option<String>,
		/// Number of atom rows.
		pub Atoms: u64,
		/// Number of shape rows.
		pub Shapes: u64,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one compiled table row body.
pub fn Validate_Table(
	Body: &TableBody::CarrierTableBody,
) -> Result<(), String> {
	if Body.Atoms == 0 && Body.Shapes == 0 {
		return Err(String::from(
			"table: a compiled lexicon needs at least one atom or shape",
		));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	TableKind,
	"Table",
	TableBody::CarrierTableBody,
	Validate_Table
);
/// Canonical compiled lexicon table Container row alias.
pub type TableRow = ::Carrier::Container<TableKind>;
/// Projects one compiled lexicon table into its canonical Container row.
pub fn Table_From(Table: &crate::Pipeline::Table::PipelineTable) -> TableRow {
	let ID = format!(
		"table/{}/{}",
		if Table.Local { "local" } else { "shared" },
		Table.Name.clone().unwrap_or_else(|| String::from("lexeme"))
	);
	TableKind::Row_Of(
		ID,
		TableBody::CarrierTableBody {
			Local: Table.Local,
			Name: Table.Name.clone(),
			Atoms: Table.Atom.len() as u64,
			Shapes: Table.Shape.len() as u64,
			Provenance: String::from("Lexical::Pipeline"),
		},
	)
}
use ::Carrier::ContainerRow;
