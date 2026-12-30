//! # LibraryStore::Derived::Schema::Column: one declared column and its allowed shapes
//!
//! ## Contract
//!
//! - `Type` MUST name one column and list every shape a producer may emit for
//!   it; a column with one shape declares exactly that shape, and `Reactor`
//!   declares both `Text` and `Flag` because the feature node and profile node
//!   rows of `FeatureGraph` carry it in those two shapes.
//! - The `Text`, `Flag`, `Unsigned`, `TextList` and `Text_Or_Flag` constructors
//!   MUST build the declared column for that shape.
//!
//! ## Limits
//!
//! - Declarations only; row validation lives in `Derived::Schema::Declaration`.

/// One declared column: its name and the value shapes a producer may emit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Type {

	/// The column name written into `Derived::Column::Type::Name`.
	pub Name:&'static str,

	/// The closed set of shapes the column may carry.
	pub Shapes:&'static [Shape::Enum],
}

/// The allowed shapes for a text column.
pub const TEXT_SHAPES:&[Shape::Enum] = &[Shape::Enum::Text];

/// The allowed shapes for a flag column.
pub const FLAG_SHAPES:&[Shape::Enum] = &[Shape::Enum::Flag];

/// The allowed shapes for an unsigned column.
pub const UNSIGNED_SHAPES:&[Shape::Enum] = &[Shape::Enum::Unsigned];

/// The allowed shapes for a text-list column.
pub const TEXT_LIST_SHAPES:&[Shape::Enum] = &[Shape::Enum::TextList];

/// The allowed shapes for a column that is text on one row kind and a flag on
/// another (`FeatureGraph::Reactor`).
pub const TEXT_OR_FLAG_SHAPES:&[Shape::Enum] =
	&[Shape::Enum::Text, Shape::Enum::Flag];

/// Declare a text column.
pub const fn Text(Name:&'static str) -> Type {

	Type { Name, Shapes:TEXT_SHAPES }
}

/// Declare a flag column.
pub const fn Flag(Name:&'static str) -> Type {

	Type { Name, Shapes:FLAG_SHAPES }
}

/// Declare an unsigned column.
pub const fn Unsigned(Name:&'static str) -> Type {

	Type { Name, Shapes:UNSIGNED_SHAPES }
}

/// Declare a text-list column.
pub const fn TextList(Name:&'static str) -> Type {

	Type { Name, Shapes:TEXT_LIST_SHAPES }
}

/// Declare a column that may be text or a flag.
pub const fn Text_Or_Flag(Name:&'static str) -> Type {

	Type { Name, Shapes:TEXT_OR_FLAG_SHAPES }
}

use super::Shape;
