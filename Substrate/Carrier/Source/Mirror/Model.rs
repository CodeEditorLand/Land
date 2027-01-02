//! # Carrier::Mirror::Model: typed rows for the Common TypeScript interface mirrors
//!
//! ## Contract
//!
//! - One `Module` row per generated `Element/Common/TypeScript/Interface`
//!   module: workspace-relative `Path`, authored JSDoc `Header`, ordered
//!   `Imports` and ordered `Declarations`.
//! - `Declaration` rows are typed: `Family` reads its closed labels from the
//!   owning Carrier enum at generation time via a `fn() -> Vec<&'static str>`
//!   pointer; `Record_Map`/`Label_Set`/`Arrow` read owner functions and enum
//!   predicates; `Interface`/`Alias`/`Const`/`Ambient` author only the
//!   TypeScript-facing shape once here.
//! - `Type` maps onto `Syntactic::TypeScript::Model::Type`; `Named` holds one
//!   authored type expression (indexed access, intersection, index-signature
//!   object) that OXC parses and prints, while `Generic`/`Union`/`Tuple`/
//!   `Readonly_Array`/`Array`/`Literal` stay structured.
//! - `Material(Module)` returns the canonical derived-input material strings the
//!   generator digests for the shared stage cache: every owner-read family
//!   label, map entry, label set and const target in declaration order.
//!
//! ## Limits
//!
//! - Data rows only; no emission, parsing, file I/O or generation state.
//! - Authored rows never repeat a closed family label, classification map,
//!   facet field list or score table that the Carrier owner already exposes.

/// One TypeScript type tail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
	/// A named type or authored type expression (`string`, `Subject["Body"]`,
	/// `number & { readonly [Brand]: "X"; }`).
	Named(&'static str),

	/// A string literal type (`"Count"`).
	Literal(&'static str),

	/// `readonly <inner>[]`.
	ReadonlyArray(Box<Type>),

	/// `<inner>[]`.
	Array(Box<Type>),

	/// `<Name><<arg>, ...>`.
	Generic(&'static str, Vec<Type>),

	/// `[A, B]`.
	Tuple(Vec<Type>),

	/// `A | B`.
	Union(Vec<Type>),
}

/// A named type or authored type expression.
pub fn Named(Name: &'static str) -> Type { Type::Named(Name) }

/// A string literal type.
pub fn Literal(Label: &'static str) -> Type { Type::Literal(Label) }

/// `readonly <inner>[]`.
pub fn Readonly_Array(Inner: Type) -> Type { Type::ReadonlyArray(Box::new(Inner)) }

/// `<inner>[]`.
pub fn Array(Inner: Type) -> Type { Type::Array(Box::new(Inner)) }

/// `<Name><<arg>, ...>`.
pub fn Generic(Name: &'static str, Args: Vec<Type>) -> Type { Type::Generic(Name, Args) }

/// `[A, B]`.
pub fn Tuple(Items: Vec<Type>) -> Type { Type::Tuple(Items) }

/// `A | B`.
pub fn Union(Items: Vec<Type>) -> Type { Type::Union(Items) }

/// One generic type parameter (`Name extends Constraint = Default`).
#[derive(Debug, Clone, PartialEq)]
pub struct Type_Param {
	/// The parameter name.
	pub Name: &'static str,

	/// The optional `extends` constraint.
	pub Constraint: Option<Type>,

	/// The optional default type.
	pub Default: Option<Type>,
}

/// One generic type parameter row.
pub fn Param(
	Name: &'static str,
	Constraint: Option<Type>,
	Default: Option<Type>,
) -> Type_Param {
	Type_Param { Name, Constraint, Default }
}

/// One interface member row.
#[derive(Debug, Clone, PartialEq)]
pub enum Member {
	/// One `readonly`/plain property member.
	Property {
		Name: &'static str,
		Doc: Option<&'static str>,
		Readonly: bool,
		Optional: bool,
		Type: Type,
	},

	/// One method member `Name(Param: Type, ...): Return`.
	Method {
		Name: &'static str,
		Doc: Option<&'static str>,
		Params: Vec<(&'static str, Type)>,
		Return: Type,
	},
}

/// One documented readonly property member.
pub fn Property(Name: &'static str, Doc: &'static str, Type: Type) -> Member {
	Member::Property { Name, Doc: Some(Doc), Readonly: true, Optional: false, Type }
}

/// One undocumented readonly property member.
pub fn Bare_Property(Name: &'static str, Type: Type) -> Member {
	Member::Property { Name, Doc: None, Readonly: true, Optional: false, Type }
}

/// One documented optional readonly property member.
pub fn Optional_Property(
	Name: &'static str,
	Doc: &'static str,
	Type: Type,
) -> Member {
	Member::Property { Name, Doc: Some(Doc), Readonly: true, Optional: true, Type }
}

/// One documented method member.
pub fn Method(
	Name: &'static str,
	Doc: &'static str,
	Params: Vec<(&'static str, Type)>,
	Return: Type,
) -> Member {
	Member::Method { Name, Doc: Some(Doc), Params, Return }
}

/// A closed family const-object style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family_Style {
	/// `export const X: { readonly K: "K"; ...; readonly All: readonly X[] } = {...}`.
	Typed_Object,

	/// `export const X = {...} as const;` with no `All` row.
	As_Const,
}

/// A closed family: union type alias plus its label const object.
#[derive(Debug, Clone, Copy)]
pub struct Family {
	/// The exported family name.
	pub Name: &'static str,

	/// The union type alias doc comment.
	pub Doc: &'static str,

	/// The label const doc comment.
	pub Labels_Doc: &'static str,

	/// Owner-read labels in declared order.
	pub Labels: fn() -> Vec<&'static str>,

	/// The const-object style.
	pub Style: Family_Style,
}

/// A type alias declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct Alias {
	/// The exported name.
	pub Name: &'static str,

	/// The declaration doc comment.
	pub Doc: &'static str,

	/// The generic type parameters.
	pub Type_Params: Vec<Type_Param>,

	/// The alias type.
	pub Type: Type,
}

/// An interface declaration.
#[derive(Debug, Clone, PartialEq)]
pub struct Interface {
	/// The exported name.
	pub Name: &'static str,

	/// The declaration doc comment.
	pub Doc: &'static str,

	/// The generic type parameters.
	pub Type_Params: Vec<Type_Param>,

	/// The heritage interface names.
	pub Extends: Vec<&'static str>,

	/// The ordered members.
	pub Members: Vec<Member>,
}

/// A const alias of another const (`export const Name = Target;`).
#[derive(Debug, Clone, Copy)]
pub struct Const {
	/// The exported name.
	pub Name: &'static str,

	/// The declaration doc comment.
	pub Doc: &'static str,

	/// The referenced const.
	pub Target: &'static str,
}

/// A map const annotation wrapper.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Map_Wrapper {
	/// `Readonly<Record<K, V>>`.
	Readonly,

	/// `Partial<Record<K, V>>`.
	Partial,
}

/// One map entry value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Map_Value {
	/// A string literal.
	Text(&'static str),

	/// A numeric literal.
	Number(u32),

	/// A string-literal array.
	Labels(Vec<&'static str>),
}

/// A typed map const (`Readonly<Record<K, V>>` / `Partial<Record<K, V>>`).
#[derive(Debug, Clone, Copy)]
pub struct Record_Map {
	/// The exported name.
	pub Name: &'static str,

	/// The declaration doc comment.
	pub Doc: &'static str,

	/// The key family name.
	pub Key: &'static str,

	/// The `Record` wrapper.
	pub Wrapper: Map_Wrapper,

	/// The value type.
	pub Value: Type,

	/// Owner-read entries; emitted sorted by key.
	pub Entries: fn() -> Vec<(&'static str, Map_Value)>,
}

/// A string-label set const (`readonly Element[]`).
#[derive(Debug, Clone, Copy)]
pub struct Label_Set {
	/// The exported name.
	pub Name: &'static str,

	/// The declaration doc comment.
	pub Doc: &'static str,

	/// The element type name.
	pub Element: &'static str,

	/// Owner-read labels in emission order.
	pub Labels: fn() -> Vec<&'static str>,
}

/// A zero-argument arrow const returning an object of const references.
#[derive(Debug, Clone, Copy)]
pub struct Arrow {
	/// The exported name.
	pub Name: &'static str,

	/// The declaration doc comment.
	pub Doc: &'static str,

	/// The declared return type.
	pub Return_Type: Type,

	/// The returned object entries; emitted sorted by key.
	pub Returns: Vec<(&'static str, &'static str)>,
}

/// An ambient const declaration (`declare const Name: Type;`).
#[derive(Debug, Clone, Copy)]
pub struct Ambient {
	/// The declared name.
	pub Name: &'static str,

	/// The declared type.
	pub Type: Type,
}

/// One module declaration in source order.
#[derive(Debug, Clone)]
pub enum Declaration {
	/// `export * from "<From>";`.
	Export_All { From: &'static str },

	/// `export type { ... }[ from "<From>"];`.
	Export_Types { Names: Vec<&'static str>, From: Option<&'static str> },

	/// A closed family union and label const.
	Family(Family),

	/// A type alias.
	Alias(Alias),

	/// An interface.
	Interface(Interface),

	/// A const alias.
	Const(Const),

	/// A typed map const.
	Record_Map(Record_Map),

	/// A string-label set const.
	Label_Set(Label_Set),

	/// A zero-argument arrow const.
	Arrow(Arrow),

	/// An ambient const declaration.
	Ambient(Ambient),
}

/// One named import binding.
#[derive(Debug, Clone, Copy)]
pub struct Import_Name {
	/// The imported name.
	pub Name: &'static str,

	/// The optional local alias.
	pub Alias: Option<&'static str>,

	/// Whether the specifier carries an inline `type` modifier.
	pub Type_Only: bool,
}

/// One value import binding.
pub fn Value_Import(Name: &'static str) -> Import_Name {
	Import_Name { Name, Alias: None, Type_Only: false }
}

/// One type-only import binding.
pub fn Type_Import(Name: &'static str) -> Import_Name {
	Import_Name { Name, Alias: None, Type_Only: true }
}

/// One aliased type-only import binding.
pub fn Type_Import_As(Name: &'static str, Alias: &'static str) -> Import_Name {
	Import_Name { Name, Alias: Some(Alias), Type_Only: true }
}

/// One import declaration.
#[derive(Debug, Clone)]
pub struct Import {
	/// The ordered import bindings.
	pub Names: Vec<Import_Name>,

	/// The module specifier.
	pub From: &'static str,

	/// Whether the whole import is `import type`.
	pub Type_Only: bool,
}

/// One generated TypeScript module row.
#[derive(Debug, Clone)]
pub struct Module {
	/// Workspace-relative output path.
	pub Path: &'static str,

	/// The authored JSDoc module header (under the generator banner).
	pub Header: &'static str,

	/// The ordered imports.
	pub Imports: Vec<Import>,

	/// The ordered declarations.
	pub Declarations: Vec<Declaration>,
}

/// A type alias declaration row.
pub fn Declare_Alias(
	Name: &'static str,
	Doc: &'static str,
	Type_Params: Vec<Type_Param>,
	Type: Type,
) -> Declaration {
	Declaration::Alias(Alias { Name, Doc, Type_Params, Type })
}

/// An interface declaration row.
pub fn Declare_Interface(
	Name: &'static str,
	Doc: &'static str,
	Type_Params: Vec<Type_Param>,
	Extends: Vec<&'static str>,
	Members: Vec<Member>,
) -> Declaration {
	Declaration::Interface(Interface { Name, Doc, Type_Params, Extends, Members })
}

/// A closed family declaration row.
pub fn Declare_Family(
	Name: &'static str,
	Doc: &'static str,
	Labels_Doc: &'static str,
	Labels: fn() -> Vec<&'static str>,
	Style: Family_Style,
) -> Declaration {
	Declaration::Family(Family { Name, Doc, Labels_Doc, Labels, Style })
}

/// A typed map const declaration row.
pub fn Declare_Record_Map(
	Name: &'static str,
	Doc: &'static str,
	Key: &'static str,
	Wrapper: Map_Wrapper,
	Value: Type,
	Entries: fn() -> Vec<(&'static str, Map_Value)>,
) -> Declaration {
	Declaration::Record_Map(Record_Map { Name, Doc, Key, Wrapper, Value, Entries })
}

/// A string-label set const declaration row.
pub fn Declare_Label_Set(
	Name: &'static str,
	Doc: &'static str,
	Element: &'static str,
	Labels: fn() -> Vec<&'static str>,
) -> Declaration {
	Declaration::Label_Set(Label_Set { Name, Doc, Element, Labels })
}

/// A const alias declaration row.
pub fn Declare_Const(Name: &'static str, Doc: &'static str, Target: &'static str) -> Declaration {
	Declaration::Const(Const { Name, Doc, Target })
}

/// A zero-argument arrow const declaration row.
pub fn Declare_Arrow(
	Name: &'static str,
	Doc: &'static str,
	Return_Type: Type,
	Returns: Vec<(&'static str, &'static str)>,
) -> Declaration {
	Declaration::Arrow(Arrow { Name, Doc, Return_Type, Returns })
}

/// An ambient const declaration row.
pub fn Declare_Ambient(Name: &'static str, Type: Type) -> Declaration {
	Declaration::Ambient(Ambient { Name, Type })
}

/// Canonical derived-input material for one module: paths, names and every
/// owner-read label/map/set entry in declaration order.
pub fn Material(Module: &Module) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	Out.push(Module.Path.to_string());

	for Each in &Module.Imports {
		Out.push(Each.From.to_string());

		for Name in &Each.Names {
			Out.push(Name.Name.to_string());

			if let Some(Alias) = Name.Alias {
				Out.push(Alias.to_string());
			}
		}
	}

	for Each in &Module.Declarations {
		match Each {
			Declaration::Export_All { From } => {
				Out.push(From.to_string());
			},

			Declaration::Export_Types { Names, From } => {
				for Name in Names {
					Out.push(Name.to_string());
				}

				if let Some(From) = From {
					Out.push(From.to_string());
				}
			},

			Declaration::Family(Family) => {
				Out.push(Family.Name.to_string());

				for Label in (Family.Labels)() {
					Out.push(Label.to_string());
				}
			},

			Declaration::Alias(Alias) => {
				Out.push(Alias.Name.to_string());
			},

			Declaration::Interface(Interface) => {
				Out.push(Interface.Name.to_string());

				for Member in &Interface.Members {
					match Member {
						Member::Property { Name, .. } => Out.push(Name.to_string()),

						Member::Method { Name, .. } => Out.push(Name.to_string()),
					}
				}
			},

			Declaration::Const(Const) => {
				Out.push(Const.Name.to_string());

				Out.push(Const.Target.to_string());
			},

			Declaration::Record_Map(Map) => {
				Out.push(Map.Name.to_string());

				for (Key, Value) in (Map.Entries)() {
					Out.push(Key.to_string());

					match Value {
						Map_Value::Text(Text) => Out.push(Text.to_string()),

						Map_Value::Number(Number) => Out.push(Number.to_string()),

						Map_Value::Labels(Labels) => {
							for Label in Labels {
								Out.push(Label.to_string());
							}
						},
					}
				}
			},

			Declaration::Label_Set(Set) => {
				Out.push(Set.Name.to_string());

				for Label in (Set.Labels)() {
					Out.push(Label.to_string());
				}
			},

			Declaration::Arrow(Arrow) => {
				Out.push(Arrow.Name.to_string());

				for (Key, Target) in Arrow.Returns {
					Out.push(Key.to_string());

					Out.push(Target.to_string());
				}
			},

			Declaration::Ambient(Ambient) => {
				Out.push(Ambient.Name.to_string());
			},
		}
	}

	Out
}
