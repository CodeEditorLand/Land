//! # Syntactic::TypeScript::Model: the typed TypeScript source model
//!
//! ## Contract
//!
//! - `Value`: the closed value tree a generator constructs from typed facts:
//!   `String`, `Number`, `Bool`, `Null`, `Array` and `Object` (ordered
//!   members), the `AsConst` and `Satisfies` wrappers a table carries around
//!   its value, the expression leaves `Reference`, `Call`, `Raw` and `Union`,
//!   and the authored layouts `InlineObject`, `InlineArray`, `Object_Compact`,
//!   `Object_Spaced` and `Array_Inline`. Layout variants compare equal to their
//!   plain `Object`/`Array` shape so a rendered value round-trips through the
//!   parser's ordinary AST.
//! - `Type`: the closed type tree a generated declaration or a `Satisfies`
//!   wrapper composes: `Named`, `ReadonlyArray`, `Generic`, `Array`, `Tuple`,
//!   `Union` and `Literal`. A `Named` leaf carries authored type text
//!   (`Readonly<Record<string, string>>`); the machine parses it with OXC.
//! - `Source`: the parsed inventory of one module: its `Imports` and its
//!   `Declarations`, each carrying a `Name`, a `Kind` and the optional type
//!   annotation text.
//! - `Kind`: the declaration classes the model recognises: `Interface`,
//!   `TypeAlias`, `Enum`, `Const`, `Object`, `Array`, `Type`, `Diagram`,
//!   `Declare` and `Other` (a const whose initialiser is an object is `Object`,
//!   an array is `Array`, and a declaration named `*Diagram` is `Diagram`).
//! - `Patch`: one generated declaration: its `Name`, `Kind`, `Export`, optional
//!   `Doc` and `Type`, its `Value` for a const/type alias, and the raw
//!   `Members` of an interface.
//! - `Type_Member`, `Type_Decl` and `Import_Decl`: the typed declaration
//!   rows: an interface's named optional members with typed types, a
//!   `type`/`interface` declaration, and a typed import.
//! - `Module`/`Section`: one whole generated module as verbatim `Text` sections
//!   interleaved with typed `Patch`, `Type_Decl` and `Import_Decl` rows, so an
//!   authored tail survives between generated declarations.
//! - `Source::Check`: refuse a duplicate declaration, a patch whose name is
//!   already bound to a non-value declaration (symbol collision), a duplicate
//!   generated name and a patch whose value is malformed (schema collision:
//!   duplicate object keys, or an array whose object elements disagree on their
//!   key set) (mechanism: `BTreeSet` and `Result`).
//! - `MUST` keep the model free of OXC AST lifetimes so a generator can build
//!   it from typed Rust facts before any parser runs (mechanism: owned fields).
//! - `MUST NOT` read files, parse TypeScript or render text; `Machine` owns the
//!   parse, render and commit stages (mechanism: no I/O imports here).
//!
//! ## Limits
//!
//! - Does not model function bodies or expressions beyond the closed `Value`
//!   leaves; `Raw` carries authored expression text the machine validates.
//! - Classifies a const initialiser by its outer shape only; a value wrapped in
//!   `as const` or `satisfies` is classified by its inner expression.
//! - A `Diagram` is an inventory classification (a named object/type diagram),
//!   not a separate renderer.
//!
//! Because: the generator owns typed facts, the model owns names and shapes,
//! and the machine owns the OXC parse/render boundary, so a generator never
//! splices text and a collision is one check for every kind.

use std::collections::BTreeSet;

/// One TypeScript value a generator composes.
#[derive(Debug, Clone)]
pub enum Value {
	/// A string literal.
	String(String),

	/// A numeric literal.
	Number(f64),

	/// A boolean literal.
	Bool(bool),

	/// The `null` literal.
	Null,

	/// An ordered array of values.
	Array(Vec<Value>),

	/// An ordered object of `(key, value)` members.
	Object(Vec<(String, Value)>),

	/// `<value> as const`.
	AsConst(Box<Value>),

	/// `<value> satisfies <type>`.
	Satisfies(Box<Value>, Type),

	/// A bare identifier reference (`LocalFileSystemChannel`).
	Reference(String),

	/// A generic call `Name<Generic>(Args)` (`Pick<Tier...>("...", "...")`).
	Call {
		/// The callee name.
		Name:String,

		/// The generic type arguments.
		Generic:Vec<String>,

		/// The call arguments.
		Args:Vec<Value>,
	},

	/// Verbatim expression text validated by the machine.
	Raw(String),

	/// A type union `A | B`.
	Union(Vec<Value>),

	/// A single-line object `{ Key: value, ... }` with unquoted keys.
	InlineObject(Vec<(String, Value)>),

	/// An object whose rows may omit optional keys; schema checking skips the
	/// cross-element key-set comparison.
	InlineObject_Optional(Vec<(String, Value)>),

	/// A single-line array `[a, b]`.
	InlineArray(Vec<Value>),

	/// A multi-line compact object with tab indent and trailing commas.
	Object_Compact(Vec<(String, Value)>),

	/// A multi-line object with a blank line between members and trailing
	/// commas.
	Object_Spaced(Vec<(String, Value)>),

	/// A multi-line array whose entries are inline values, comma-terminated.
	Array_Inline(Vec<Value>),
}

impl PartialEq for Value {
	fn eq(&self, Other:&Self) -> bool {
		match (self, Other) {
			(Value::String(A), Value::String(B)) => A == B,

			(Value::Number(A), Value::Number(B)) => A == B,

			(Value::Bool(A), Value::Bool(B)) => A == B,

			(Value::Null, Value::Null) => true,

			(
				Value::Array(A)
				| Value::Array_Inline(A)
				| Value::InlineArray(A),
				Value::Array(B)
				| Value::Array_Inline(B)
				| Value::InlineArray(B),
			) => A == B,

			(
				Value::Object(A)
				| Value::Object_Compact(A)
				| Value::Object_Spaced(A)
				| Value::InlineObject(A)
				| Value::InlineObject_Optional(A),
				Value::Object(B)
				| Value::Object_Compact(B)
				| Value::Object_Spaced(B)
				| Value::InlineObject(B)
				| Value::InlineObject_Optional(B),
			) => A == B,

			(Value::AsConst(A), Value::AsConst(B)) => A == B,

			(Value::Satisfies(A, TA), Value::Satisfies(B, TB)) => {
				A == B && TA == TB
			},

			(Value::Reference(A), Value::Reference(B)) => A == B,

			(
				Value::Call { Name: A, Generic: GA, Args: AA },
				Value::Call { Name: B, Generic: GB, Args: AB },
			) => A == B && GA == GB && AA == AB,

			(Value::Raw(A), Value::Raw(B)) => A == B,

			(Value::Union(A), Value::Union(B)) => A == B,

			_ => false,
		}
	}
}

/// One TypeScript type tail a `Satisfies` wrapper names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
	/// A named or authored type expression (`string`, `Readonly<Record<...>>`).
	Named(String),

	/// `readonly <inner>[]`.
	ReadonlyArray(Box<Type>),

	/// `<Name><<arg>, ...>`.
	Generic(String, Vec<Type>),

	/// `<inner>[]`.
	Array(Box<Type>),

	/// `[A, B]`.
	Tuple(Vec<Type>),

	/// `A | B`.
	Union(Vec<Type>),

	/// A string literal type (`"Exact"`).
	Literal(String),
}

/// One typed member of a generated interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type_Member {
	/// The member key.
	pub Name:String,

	/// The member's type.
	pub Type:Type,

	/// Whether the key is optional (`?`).
	pub Optional:bool,
}

/// One typed `type` alias or `interface` declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type_Decl {
	/// The declared name.
	pub Name:String,

	/// Whether the declaration carries `export `.
	pub Export:bool,

	/// The interface members; empty for a type alias.
	pub Members:Vec<Type_Member>,

	/// The alias right-hand side; `Some` for a `type` alias, `None` for an
	/// interface.
	pub Alias:Option<Type>,
}

/// One typed import declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Import_Decl {
	/// The imported binding names.
	pub Names:Vec<String>,

	/// The module specifier text.
	pub From:String,

	/// Whether the import is `import type`.
	pub Type_Only:bool,
}

/// One import the parsed module carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Import {
	/// The module specifier text.
	pub From:String,
}

/// The declaration classes the source model recognises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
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

impl Kind {
	/// The canonical spelling used in collision messages.
	pub fn Text(&self) -> &'static str {
		match self {
			Kind::Interface => "interface",

			Kind::TypeAlias => "type alias",

			Kind::Enum => "enum",

			Kind::Const => "const",

			Kind::Object => "const object",

			Kind::Array => "const array",

			Kind::Type => "type",

			Kind::Diagram => "diagram",

			Kind::Declare => "declare var",

			Kind::Other => "declaration",
		}
	}

	/// Whether a generated value may replace or introduce this declaration.
	pub fn Value(&self) -> bool {
		matches!(self, Kind::Const | Kind::Object | Kind::Array | Kind::Diagram)
	}
}

/// One declaration in the parsed module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
	/// The declared name.
	pub Name:String,

	/// The declaration class.
	pub Kind:Kind,

	/// The type annotation text, when one was written.
	pub Type:Option<String>,
}

/// The parsed inventory of one module.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Source {
	/// The module's imports.
	pub Imports:Vec<Import>,

	/// The module's declarations.
	pub Declarations:Vec<Declaration>,
}

/// One generated declaration to compose into a source or module.
#[derive(Debug, Clone, PartialEq)]
pub struct Patch {
	/// The declaration the value replaces or introduces.
	pub Name:String,

	/// The generated value.
	pub Value:Value,

	/// The declaration class.
	pub Kind:Kind,

	/// Whether the declaration carries `export `.
	pub Export:bool,

	/// The raw comment text emitted before the declaration.
	pub Doc:Option<String>,

	/// The type annotation, declare type or alias right-hand side.
	pub Type:Option<String>,

	/// The raw interface member text, joined with blank lines.
	pub Members:Vec<String>,
}

/// One section of a generated module.
#[derive(Debug, Clone, PartialEq)]
pub enum Section {
	/// Verbatim authored text (a header, a between-declaration tail or a final
	/// newline).
	Text(String),

	/// One typed generated declaration.
	Declaration(Patch),

	/// One typed `type` alias or `interface` declaration.
	Type(Type_Decl),

	/// One typed import declaration.
	Import(Import_Decl),
}

/// One whole generated module: verbatim text sections interleaved with typed
/// declarations.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Module {
	/// The ordered module sections.
	pub Sections:Vec<Section>,
}

impl Value {
	/// Refuse a malformed value: a duplicate object key or an array whose
	/// object elements disagree on their key set.
	///
	/// # Errors
	///
	/// Returns the path and reason of the first schema collision.
	pub fn Check(&self, Path:&str) -> Result<(), String> {
		match self {
			Value::Object(Members)
			| Value::Object_Compact(Members)
			| Value::Object_Spaced(Members)
			| Value::InlineObject(Members)
			| Value::InlineObject_Optional(Members) => {
				let mut Keys:BTreeSet<&str> = BTreeSet::new();

				for (Key, Item) in Members {
					if !Keys.insert(Key.as_str()) {
						return Err(format!(
							"{Path}: duplicate object key `{Key}`"
						));
					}

					Item.Check(&format!("{Path}.{Key}"))?;
				}
			},

			Value::Array(Items)
			| Value::Array_Inline(Items)
			| Value::InlineArray(Items) => {
				let mut Schema:Option<Vec<&str>> = None;

				for (Index, Item) in Items.iter().enumerate() {
					Item.Check(&format!("{Path}[{Index}]"))?;

					if let Value::Object(Members)
					| Value::Object_Compact(Members)
					| Value::Object_Spaced(Members)
					| Value::InlineObject(Members) = Item
					{
						let Keys:Vec<&str> = Members
							.iter()
							.map(|(Key, _)| Key.as_str())
							.collect();

						match &Schema {
							Some(First) => {
								if *First != Keys {
									return Err(format!(
										"{Path}: array element {Index} \
										 changes the object schema"
									));
								}
							},

							None => Schema = Some(Keys),
						}
					}
				}
			},

			Value::AsConst(Inner) => {
				Inner.Check(Path)?;
			},

			Value::Satisfies(Inner, _) => {
				Inner.Check(Path)?;
			},

			Value::Call { Args, .. } => {
				for (Index, Arg) in Args.iter().enumerate() {
					Arg.Check(&format!("{Path}({Index})"))?;
				}
			},

			Value::Union(Items) => {
				for (Index, Item) in Items.iter().enumerate() {
					Item.Check(&format!("{Path}[{Index}]"))?;
				}
			},

			_ => {},
		}

		Ok(())
	}
}

impl Source {
	/// Find one declaration by name.
	pub fn Find(&self, Name:&str) -> Option<&Declaration> {
		self.Declarations.iter().find(|Each| Each.Name == Name)
	}

	/// Refuse duplicate declarations in the parsed module.
	///
	/// # Errors
	///
	/// Returns the name and classes of the first duplicated symbol.
	pub fn Collisions(&self) -> Result<(), String> {
		let mut Seen:BTreeSet<&str> = BTreeSet::new();

		for Each in &self.Declarations {
			if !Seen.insert(Each.Name.as_str()) {
				return Err(format!(
					"duplicate declaration `{}` ({})",
					Each.Name,
					Each.Kind.Text()
				));
			}
		}

		Ok(())
	}

	/// Refuse one patch that collides with the source or with an earlier
	/// generated patch.
	///
	/// # Errors
	///
	/// Returns the symbol or schema collision reason.
	pub fn Check(&self, Patch:&Patch, Earlier:&[String]) -> Result<(), String> {
		if Earlier.iter().any(|Each| Each == &Patch.Name) {
			return Err(format!(
				"duplicate generated declaration `{}`",
				Patch.Name
			));
		}

		if let Some(Each) = self.Find(&Patch.Name) {
			if !Each.Kind.Value() {
				return Err(format!(
					"symbol collision: `{}` is already a {}",
					Patch.Name,
					Each.Kind.Text()
				));
			}
		}

		Patch.Value.Check(&Patch.Name)?;

		Ok(())
	}

	/// Refuse every patch in one pass.
	///
	/// # Errors
	///
	/// Returns the first collision reason.
	pub fn Check_All(&self, Patches:&[Patch]) -> Result<(), String> {
		let mut Earlier:Vec<String> = Vec::new();

		for Each in Patches {
			self.Check(Each, &Earlier)?;

			Earlier.push(Each.Name.clone());
		}

		Ok(())
	}
}
