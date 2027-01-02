//! # Syntactic::TypeScript::Model::Module: one whole generated module Container row
//!
//! ## Contract
//!
//! - One whole generated module is the canonical
//!   `Carrier::Container<ModuleKind>` row; its typed fields live in `Body` and
//!   hold the ordered verbatim and typed module sections.
//! - `Section_Links` projects the canonical `Link<Contains>` relation from the
//!   module row to every typed section row.
//!
//! ## Limits
//!
//! - Data row only; the machine renders and validates the module.

pub mod Section;

/// Typed body of one generated module Container row.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Body {
	/// The ordered module sections.
	pub Sections: Vec<Section::ModuleSection>,
}

/// Validates one generated module row body.
pub fn Validate_Module_Row(Body: &Body) -> Result<(), String> {
	for Each in &Body.Sections {
		match Each {
			Section::ModuleSection::Declaration(Declaration) => {
				Declaration.Validate()?
			},

			Section::ModuleSection::Type(Declaration) => {
				Declaration.Validate()?
			},

			Section::ModuleSection::Import(Import) => Import.Validate()?,

			Section::ModuleSection::Text(_) => {},

			Section::ModuleSection::Export_All(Export) => {
				if Export.From.trim().is_empty() {
					return Err(String::from(
						"TypeScript module: re-export source must be stated",
					));
				}
			},

			Section::ModuleSection::Export_Types(Export) => {
				if Export.Names.is_empty()
					|| Export
						.Names
						.iter()
						.any(|Each| Each.trim().is_empty())
				{
					return Err(String::from(
						"TypeScript module: re-exported type names must be stated",
					));
				}
			},

			Section::ModuleSection::Ambient(Declaration) => {
				if Declaration.Name.trim().is_empty() {
					return Err(String::from(
						"TypeScript module: ambient declaration name must be stated",
					));
				}
			},

			Section::ModuleSection::Arrow(Declaration) => {
				if Declaration.Name.trim().is_empty() {
					return Err(String::from(
						"TypeScript module: arrow const name must be stated",
					));
				}
			},
		}
	}

	Ok(())
}

::Carrier::Define_Container_Kind!(
	ModuleKind,
	"TypeScriptModule",
	Body,
	Validate_Module_Row
);

/// Canonical generated module Container row alias.
pub type ModelModule = ::Carrier::Container<ModuleKind>;

/// Builds one generated module row with a content-addressed identity.
pub fn New(Body: Body) -> ModelModule {
	let Digest =
		Hosted::Digest::Bytes::Fn(format!("{:?}", Body.Sections).as_bytes());

	ModuleKind::Row_Of(format!("TypeScriptModule/{Digest}"), Body)
}

/// Canonical Contains links from one module row to each typed section row.
pub fn Section_Links(
	Module: &ModelModule,
) -> Vec<::Carrier::Link<::Carrier::Contains>> {
	Module
		.Body
		.Sections
		.iter()
		.filter_map(|Each| {
			match Each {
				Section::ModuleSection::Declaration(Declaration) => {
					Some(Declaration.NoticeID.clone())
				},

				Section::ModuleSection::Type(Declaration) => {
					Some(Declaration.NoticeID.clone())
				},

				Section::ModuleSection::Import(Import) => {
					Some(Import.NoticeID.clone())
				},

				Section::ModuleSection::Text(_)
				| Section::ModuleSection::Export_All(_)
				| Section::ModuleSection::Export_Types(_)
				| Section::ModuleSection::Ambient(_)
				| Section::ModuleSection::Arrow(_) => None,
			}
		})
		.map(|Each| {
			::Carrier::Link::New(
				Module.NoticeID.clone(),
				Each,
				String::from("section"),
			)
		})
		.collect()
}

use ::Carrier::ContainerRow;
