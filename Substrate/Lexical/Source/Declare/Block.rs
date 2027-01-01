//! # Lexical::Declare::Block: one `L!` declaration block Container row
//!
//! ## Contract
//!
//! - One whole `L!` block is the canonical `Carrier::Container<BlockKind>`
//!   row; its typed fields `Local`, `Name` and `Entry` live in
//!   `DeclareBlockBody`, its identity derives from the local flag and macro
//!   name, and its provenance lives in the canonical `Origin` slot.
//! - The grammar MUST parse optional `local`/macro name, `atom Name(Params) =
//!   quote { ... };` and `shape Name(Params) = quote { ... } | pipe;` from
//!   `proc_macro2` pieces.
//! - A kind neither `atom` nor `shape`, a body neither `quote { ... }` nor
//!   pipe, or a missing `=`/`;`/malformed parameter list MUST be refused.
//! - `Entry_Links` projects the canonical `Link<Contains>` relation from one
//!   block row to every declaration row; `Entry_Count` measures those rows.
//!
//! ## Limits
//!
//! - One grammar for shared and local lexicons.
//! - Independent of any Rust AST crate.

pub mod Argument;

pub mod Body;

pub mod Declaration;

pub mod Declaration_Fn;

pub mod Fn;

pub mod New;

pub mod Parameters;

pub mod Pipe;

pub mod Step;

/// Typed body of one declaration block Container row.
#[derive(Debug, Clone)]
pub struct DeclareBlockBody {

	/// True for `L! { local ... }`.
	pub Local:bool,

	/// The local macro name (`local V`), when one is stated.
	pub Name:Option<String>,

	/// Every declaration in source order.
	pub Entry:Vec<Declaration::BlockDeclaration>,
}

/// Validates one declaration block row body.
pub fn Validate_Block(Body:&DeclareBlockBody) -> Result<(), String> {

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

	DeclareBlockBody,

	Validate_Block
);

/// Canonical declaration block Container row alias.
pub type DeclareBlock = ::Carrier::Container<BlockKind>;

/// Canonical Contains links from one block row to each declaration row.
pub fn Entry_Links(
	Block:&DeclareBlock,
) -> Vec<::Carrier::Link<::Carrier::Contains>> {

	Block
		.Body
		.Entry
		.iter()
		.map(|Each| {
			::Carrier::Link::New(
				Block.NoticeID.clone(),

				Each.NoticeID.clone(),

				String::from("declares"),
			)
		})
		.collect()
}

/// Counts the declaration rows carried by one block row.
pub fn Entry_Count(Block:&DeclareBlock) -> ::Carrier::ContainerCount {

	DeclarationKind::Row_Count(&Block.Body.Entry)
}

use ::Carrier::ContainerRow;

use crate::Declare::Block::Declaration::DeclarationKind;
