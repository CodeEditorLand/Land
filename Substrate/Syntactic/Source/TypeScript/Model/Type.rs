//! # Syntactic::TypeScript::Model::Type: Type

/// One TypeScript type tail a `Satisfies` wrapper names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeScriptModelEnum {
	/// A named or authored type expression (`string`, `Readonly<Record<...>>`).
	Named(String),

	/// `readonly <inner>[]`.
	ReadonlyArray(Box<TypeScriptModelEnum>),

	/// `<Name><<arg>, ...>`.
	Generic(String, Vec<TypeScriptModelEnum>),

	/// `<inner>[]`.
	Array(Box<TypeScriptModelEnum>),

	/// `[A, B]`.
	Tuple(Vec<TypeScriptModelEnum>),

	/// `A | B`.
	Union(Vec<TypeScriptModelEnum>),

	/// A string literal type (`"Exact"`).
	Literal(String),

	/// An inline object type literal (`{ readonly A: "A"; ... }`).
	Object(Vec<Type_Property>),
}

/// One property of an inline object type literal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type_Property {
	/// The property key.
	pub Name: String,

	/// The property type.
	pub Type: TypeScriptModelEnum,

	/// Whether the property is `readonly`.
	pub Readonly: bool,

	/// Whether the property is optional (`?`).
	pub Optional: bool,
}
