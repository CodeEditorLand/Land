//! # Syntactic::TypeScript::Model::Value: Value

pub mod Check;

pub mod ImplPartialEq;

/// One TypeScript value a generator composes.
#[derive(Debug, Clone)]
pub enum Enum {

	/// A string literal.
	String(String),

	/// A numeric literal.
	Number(f64),

	/// A boolean literal.
	Bool(bool),

	/// The `null` literal.
	Null,

	/// An ordered array of values.
	Array(Vec<Enum>),

	/// An ordered object of `(key, value)` members.
	Object(Vec<(String, Enum)>),

	/// `<value> as const`.
	AsConst(Box<Enum>),

	/// `<value> satisfies <type>`.
	Satisfies(Box<Enum>, Type),

	/// A bare identifier reference (`LocalFileSystemChannel`).
	Reference(String),

	/// A generic call `Name<Generic>(Args)` (`Pick<Tier...>("...", "...")`).
	Call {
		/// The callee name.
		Name:String,

		/// The generic type arguments.
		Generic:Vec<String>,

		/// The call arguments.
		Args:Vec<Enum>,
	},

	/// Verbatim expression text validated by the machine.
	Raw(String),

	/// A type union `A | B`.
	Union(Vec<Enum>),

	/// A single-line object `{ Key: value, ... }` with unquoted keys.
	InlineObject(Vec<(String, Enum)>),

	/// An object whose rows may omit optional keys; schema checking skips the
	/// cross-element key-set comparison.
	InlineObject_Optional(Vec<(String, Enum)>),

	/// A single-line array `[a, b]`.
	InlineArray(Vec<Enum>),

	/// A multi-line compact object with tab indent and trailing commas.
	Object_Compact(Vec<(String, Enum)>),

	/// A multi-line object with a blank line between members and trailing
	/// commas.
	Object_Spaced(Vec<(String, Enum)>),

	/// A multi-line array whose entries are inline values, comma-terminated.
	Array_Inline(Vec<Enum>),
}

use std::collections::BTreeSet;

use crate::TypeScript::Model::Type::Enum as Type;
