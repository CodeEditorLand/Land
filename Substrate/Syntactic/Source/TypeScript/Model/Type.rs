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
}
