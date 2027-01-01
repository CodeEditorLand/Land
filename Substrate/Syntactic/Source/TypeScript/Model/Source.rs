//! # Syntactic::TypeScript::Model::Source: the parsed inventory of one module Container row
//!
//! ## Contract
//!
//! - The parsed inventory of one module is the canonical
//!   `Carrier::Container<SourceKind>` row; its typed fields live in `Body` and
//!   its identity is content-addressed from the parsed source text.
//! - `Declaration_Links` and `Import_Links` project the canonical
//!   `Link<Contains>` and `Link<References>` relations of that row.

pub mod Check;

pub mod Check_All;

pub mod Collisions;

pub mod Find;

/// Typed body of one parsed module inventory Container row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Body {
	/// The module's imports.
	pub Imports: Vec<Import>,

	/// The module's declarations.
	pub Declarations: Vec<Declaration>,
}

/// Validates one parsed module inventory row body.
pub fn Validate_Source(Body: &Body) -> Result<(), String> {
	for Each in &Body.Declarations {
		Each.Validate()?;
	}

	for Each in &Body.Imports {
		Each.Validate()?;
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	SourceKind,
	"TypeScriptSource",
	Body,
	Validate_Source
);

/// Canonical parsed module inventory Container row alias.
pub type ModelSourceRow = ::Carrier::Container<SourceKind>;

/// Builds one parsed module inventory row with a content-addressed identity.
pub fn New(Text: &str, Body: Body) -> ModelSourceRow {
	let Digest = Hosted::Digest::Bytes::Fn(Text.as_bytes());

	SourceKind::Row_Of(format!("TypeScriptSource/{Digest}"), Body)
}

/// Canonical Contains links from one parsed inventory row to each declaration.
pub fn Declaration_Links(
	Source: &ModelSourceRow,
) -> Vec<::Carrier::Link<::Carrier::Contains>> {
	Source
		.Body
		.Declarations
		.iter()
		.map(|Each| {
			::Carrier::Link::New(
				Source.NoticeID.clone(),
				Each.NoticeID.clone(),
				String::from("declaration"),
			)
		})
		.collect()
}

/// Canonical References links from one parsed inventory row to each import.
pub fn Import_Links(
	Source: &ModelSourceRow,
) -> Vec<::Carrier::Link<::Carrier::References>> {
	Source
		.Body
		.Imports
		.iter()
		.map(|Each| {
			::Carrier::Link::New(
				Source.NoticeID.clone(),
				Each.NoticeID.clone(),
				String::from("import"),
			)
		})
		.collect()
}

use ::Carrier::ContainerRow;

use crate::TypeScript::Model::Declare::{
	Declaration::DeclareDeclaration as Declaration,
	Import::DeclareImport as Import,
};
