//! # Syntactic::TypeScript::Model::Type: Type

/// One TypeScript type tail a `Satisfies` wrapper names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {

	/// A named or authored type expression (`string`, `Readonly<Record<...>>`).
	Named(String),

	/// `readonly <inner>[]`.
	ReadonlyArray(Box<Enum>),

	/// `<Name><<arg>, ...>`.
	Generic(String, Vec<Enum>),

	/// `<inner>[]`.
	Array(Box<Enum>),

	/// `[A, B]`.
	Tuple(Vec<Enum>),

	/// `A | B`.
	Union(Vec<Enum>),

	/// A string literal type (`"Exact"`).
	Literal(String),
}

use std::collections::BTreeSet;
