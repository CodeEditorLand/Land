//! # Syntactic::TypeScript::Model: the typed TypeScript source model
//!
//! ## Contract
//!
//! - `Value::Enum`: the closed value tree a generator constructs from typed facts:
//!   `String`, `Number`, `Bool`, `Null`, `Array` and `Object` (ordered
//!   members), the `AsConst` and `Satisfies` wrappers a table carries around
//!   its value, the expression leaves `Reference`, `Call`, `Raw` and `Union`,
//!   and the authored layouts `InlineObject`, `InlineArray`, `Object_Compact`,
//!   `Object_Spaced` and `Array_Inline`. Layout variants compare equal to their
//!   plain `Object`/`Array` shape so a rendered value round-trips through the
//!   parser's ordinary AST.
//! - `Type::Enum`: the closed type tree a generated declaration or a `Satisfies`
//!   wrapper composes: `Named`, `ReadonlyArray`, `Generic`, `Array`, `Tuple`,
//!   `Union` and `Literal`. A `Named` leaf carries authored type text
//!   (`Readonly<Record<string, string>>`); the machine parses it with OXC.
//! - `Source::Struct`: the parsed inventory of one module: its `Imports` and its
//!   `Declarations`, each carrying a `Name`, a `Kind` and the optional type
//!   annotation text.
//! - `Declare::Kind::Enum`: the declaration classes the model recognises: `Interface`,
//!   `TypeAlias`, `Enum`, `Const`, `Object`, `Array`, `Type`, `Diagram`,
//!   `Declare` and `Other` (a const whose initialiser is an object is `Object`,
//!   an array is `Array`, and a declaration named `*Diagram` is `Diagram`).
//! - `Declare::Patch::Struct`: one generated declaration: its `Name`, `Kind`, `Export`, optional
//!   `Doc` and `Type`, its `Value` for a const/type alias, and the raw
//!   `Members` of an interface.
//! - `Declare::Type_Member::Struct`, `Type_Decl::Struct` and `Import_Decl::Struct`: the typed declaration rows:
//!   an interface's named optional members with typed types, a
//!   `type`/`interface` declaration, and a typed import.
//! - `Module::Struct`/`Section::Enum`: one whole generated module as verbatim `Text` sections
//!   interleaved with typed `Patch`, `Type_Decl` and `Import_Decl` rows, so an
//!   authored tail survives between generated declarations.
//! - `Source::Struct::Check`: refuse a duplicate declaration, a patch whose name is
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

pub mod Declare;

pub mod Module;

pub mod Source;

pub mod Type;

pub mod Value;
