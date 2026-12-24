//! # Syntactic::TypeScript::Model::Module: one whole generated module
//!
//! ## Contract
//!
//! - `Struct` MUST hold the ordered verbatim and typed module sections;
//!   `Section::Enum` is one text, patch, type declaration or import section.
//!
//! ## Limits
//!
//! - Data only; the machine renders and validates the module.

use std::collections::BTreeSet;

use crate::TypeScript::Model::Module::Section::Enum as Section;

pub mod Section;

/// One whole generated module: verbatim text sections interleaved with typed
/// declarations.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Struct {
	/// The ordered module sections.
	pub Sections:Vec<Section>,
}
