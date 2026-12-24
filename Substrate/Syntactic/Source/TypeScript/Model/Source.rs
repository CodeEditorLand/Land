//! # Syntactic::TypeScript::Model::Source: Source

pub mod Check;

pub mod Check_All;

pub mod Collisions;

pub mod Find;

/// The parsed inventory of one module.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Struct {
	/// The module's imports.
	pub Imports:Vec<Import>,

	/// The module's declarations.
	pub Declarations:Vec<Declaration>,
}

use std::collections::BTreeSet;

use crate::TypeScript::Model::Declare::Import::Struct as Import;
use crate::TypeScript::Model::Declare::Declaration::Struct as Declaration;
