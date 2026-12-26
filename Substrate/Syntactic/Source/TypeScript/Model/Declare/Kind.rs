//! # Syntactic::TypeScript::Model::Declare::Kind: Kind

pub mod Text;

pub mod Value;

/// The declaration classes the source model recognises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {

	/// `interface Name { ... }`.
	Interface,

	/// `type Name = ...`.
	TypeAlias,

	/// `enum Name { ... }`.
	Enum,

	/// A `const` whose initialiser is neither an object nor an array.
	Const,

	/// A `const` whose initialiser is an object literal.
	Object,

	/// A `const` whose initialiser is an array literal.
	Array,

	/// A type declaration outside the interface/alias classes.
	Type,

	/// A named object/type diagram.
	Diagram,

	/// `declare var Name: Type;`.
	Declare,

	/// Any other declaration (function, class, namespace, ...).
	Other,
}

use std::collections::BTreeSet;

use crate::TypeScript::Model::Type::Enum as Type;
