//! # Syntactic::TypeScript::Model: the typed TypeScript source model
//!
//! ## Contract
//!
//! - `Value`: the closed value tree a generator constructs from typed facts:
//!   `String`, `Number`, `Bool`, `Null`, `Array` and `Object` (ordered members).
//! - `Source`: the parsed inventory of one module: its `Imports` and its
//!   `Declarations`, each carrying a `Name`, a `Kind` and the optional type
//!   annotation text.
//! - `Kind`: the declaration classes the model recognises: `Interface`,
//!   `TypeAlias`, `Enum`, `Const`, `Object`, `Array`, `Type`, `Diagram` and
//!   `Other` (a const whose initialiser is an object is `Object`, an array is
//!   `Array`, and a declaration named `*Diagram` is `Diagram`).
//! - `Patch`: one generated `Name` and its `Value` to replace or append.
//! - `Source::Check`: refuse a duplicate declaration, a patch whose name is
//!   already bound to a non-value declaration (symbol collision), a duplicate
//!   generated name and a patch whose value is malformed (schema collision:
//!   duplicate object keys, or an array whose object elements disagree on
//!   their key set) (mechanism: `BTreeSet` and `Result`).
//! - `MUST` keep the model free of OXC AST lifetimes so a generator can build
//!   it from typed Rust facts before any parser runs (mechanism: owned fields).
//! - `MUST NOT` read files, parse TypeScript or render text; `Machine` owns the
//!   parse, render and commit stages (mechanism: no I/O imports here).
//!
//! ## Limits
//!
//! - Does not model function bodies, expressions or JSDoc; declarations are
//!   inventory entries, not a full syntax tree.
//! - Classifies a const initialiser by its outer shape only; a value wrapped
//!   in `as const` or `satisfies` is classified by its inner expression.
//! - A `Diagram` is an inventory classification (a named object/type diagram),
//!   not a separate renderer.
//!
//! Because: the generator owns typed facts, the model owns names and shapes,
//! and the machine owns the OXC parse/render boundary, so a generator never
//! splices text and a collision is one check for every kind.

use std::collections::BTreeSet;

/// One TypeScript value a generator composes.
#[derive(Debug, Clone, PartialEq)]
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

			Kind::Other => "declaration",
		}
	}

	/// Whether a generated value may replace or introduce this declaration.
	pub fn Value(&self) -> bool {
		matches!(
			self,
			Kind::Const | Kind::Object | Kind::Array | Kind::Diagram
		)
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

/// One generated declaration value to compose into the source.
#[derive(Debug, Clone, PartialEq)]
pub struct Patch {
	/// The declaration the value replaces or introduces.
	pub Name:String,

	/// The generated value.
	pub Value:Value,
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
			Value::Object(Members) => {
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

			Value::Array(Items) => {
				let mut Schema:Option<Vec<&str>> = None;

				for (Index, Item) in Items.iter().enumerate() {
					Item.Check(&format!("{Path}[{Index}]"))?;

					if let Value::Object(Members) = Item {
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
