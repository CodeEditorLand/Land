//! # Syntactic::TypeScript::Machine: the TypeScript source state machine
//!
//! ## Contract
//!
//! - `Contract::State::ContractStateEnum`: the explicit TypeScript lifecycle
//!   `Read`, `Compose`, `Validate`, `Render`, `Diff`, `Commit` and `Check`.
//! - `Machine::TypeScriptMachine::Read(Text) ->
//!   Result<Machine::TypeScriptMachine, String>`: parse one module with OXC,
//!   refuse parse diagnostics, collect the `Model::Source::ModelSourceRow`
//!   inventory and refuse a duplicate declaration; the machine enters
//!   `Compose`.
//! - `Machine::TypeScriptMachine::Compose(Name, Value)`: check symbol,
//!   duplicate and schema collisions through `Model::Source::Check` and append
//!   one `Model::Declare::Patch::DeclarePatch`.
//! - `Machine::TypeScriptMachine::Validate()`: re-check the whole source and
//!   every patch and enter `Validate`.
//! - `Machine::TypeScriptMachine::Render()`: replace an existing declaration's
//!   initialiser at its OXC span with the typed value built as an OXC AST
//!   expression and rendered by `oxc_codegen`, append a new declaration,
//!   re-parse the result and round-trip every patch back to its
//!   `Model::Value::ModelValueEnum`; enter `Render`.
//! - `Machine::TypeScriptMachine::Read`/`Compose`/`Render` also patch an
//!   `export default <expr>` declaration under the name `default` and the
//!   `AsConst`/`Satisfies` value wrappers: `Satisfies` parses its
//!   `Model::Type::Enum` tail with OXC, renders `<value> as const satisfies
//!   <tail>` and round-trips the tail back.
//! - `Machine::TypeScriptMachine::Diff()`: compare the rendered bytes with the
//!   source and enter `Diff`.
//! - `Machine::TypeScriptMachine::Commit(DryRun)`: return the `Commit` effect
//!   intent (`Changed`, `Bytes`, `Write`) and enter `Commit`, or `Check` in a
//!   dry run; it MUST NOT write a file (mechanism: no filesystem import in this
//!   module).
//! - `MUST` preserve authored text outside a replaced initialiser: only the
//!   initialiser span is rewritten (mechanism: `Apply::Replace::Fn` slices the
//!   parsed span).
//! - `MUST` never hand-build TypeScript in a generator: every generated value
//!   and type is built as an OXC AST node and rendered by `oxc_codegen`, and
//!   every rendered module is parsed and emitted by OXC (mechanism:
//!   `Build::Fn`, `Build_Type::Fn`, `Value_Text::Fn`, `Type_Text::Fn` and
//!   `Module::Fn`).
//! - `Machine::TypeScriptMachine::Module(&Model::Module::ModelModule)`: parse a
//!   module skeleton assembled from verbatim `Text` sections and typed
//!   `Model::Declare::Patch::DeclarePatch`,
//!   `Model::Declare::Type_Decl::DeclareType_Decl` and
//!   `Model::Declare::Import_Decl::DeclareImport_Decl` rows (consts, type
//!   aliases, interfaces, imports and `declare var`), apply each typed
//!   value/type/member to its OXC AST node, emit the program with `oxc_codegen`
//!   and refuse diagnostics and duplicate names, then type-check the rendered
//!   module through `Validate::Gate::Fn`; `Module_At` takes the real target
//!   path so relative imports resolve.
//! - `Machine::TypeScriptMachine::Render_Module(&Model::Module::ModelModule)`:
//!   render the same module without the tsrs gate for a caller whose shared
//!   write stage type-checks the final emitted text at its real path;
//!   `Module_At` calls it and then gates the rendered text once.
//! - `Machine::TypeScriptMachine::Declare(Text)`: parse one authored `declare
//!   var Name: Type;` declaration into a typed `Patch`; it is type-checked in
//!   the context of the whole module `Module` renders.
//! - `Entry::Run::Fn`/`Entry::Run_At::Fn`: read, compose, validate, render,
//!   diff and type-check one module through `Validate::Gate::Fn`; `Run_At`
//!   takes the real target path.
//! - `Entry::Render::Fn`/`Entry::Render_Module::Fn`: the render-only entries
//!   for a caller whose shared write stage type-checks the final emitted text
//!   at its real path (no tsrs gate inside the machine).
//! - Refuses a state transition out of order, a missing declaration, a
//!   declaration without an initialiser and a round-trip mismatch (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - `Read`/`Compose`/`Render` replace or append a `const`/`let`/`var`
//!   declaration only; `Module` renders a whole module (consts, type aliases,
//!   interfaces, typed imports and `declare var`) from verbatim text sections
//!   and typed declarations. Enums stay authored text.
//! - Appends a new declaration at the end of the module without a type
//!   annotation; the caller supplies the annotation in the authored skeleton or
//!   patches an existing declaration.
//! - `Module`/`Module_At` still assemble a parse skeleton
//!   (`Render::Declaration_Source::Fn`, `Render::Module_Source::Fn`) for
//!   declaration shells (doc comments and the declaration keyword/name) because
//!   OXC attaches comments to parser-assigned node IDs; every generated value,
//!   type, member, interface body, type alias and import is applied to the
//!   parsed AST and the whole module is emitted by `oxc_codegen`, so no
//!   generated value, type, member or import is hand-printed. The skeleton is
//!   the documented residual until a comment-preserving direct-AST module
//!   builder exists.
//! - Does not write, format or stamp provenance; the caller hands `Commit` to
//!   the Store generation effect and `Eliminate::Stage::Emit` owns the write.
//!
//! Because: one explicit state machine over OXC turns every generated
//! TypeScript declaration into a typed value, a checked collision and a
//! rendered initialiser instead of a template substitution.

pub mod Apply;

pub mod Build;

pub mod Contract;

pub mod Convert;

pub mod Entry;

pub mod Impl;

pub mod Read;

pub mod Render;

/// One TypeScript source machine over one module.
pub struct TypeScriptMachine {
	/// The current lifecycle state.
	pub State: State,

	/// The source the machine read.
	pub Source: String,

	/// The parsed inventory of `Source`.
	pub Model: Model::Source::ModelSourceRow,

	/// The generated declarations composed so far.
	pub Patches: Vec<Model::Declare::Patch::DeclarePatch>,

	/// The rendered text.
	pub Output: String,

	/// Whether `Output` differs from `Source`.
	pub Changed: bool,
}

use std::path::Path;

use oxc_allocator::Allocator;
use oxc_ast::{
	ast::{
		Argument,
		ArrayExpressionElement,
		Declaration as OxcDeclaration,
		Expression,
		ObjectExpression,
		ObjectPropertyKind,
		Program,
		PropertyKey,
		Statement,
		TSInterfaceBody,
		TSLiteral,
		TSSignature,
		TSTupleElement,
		TSType,
		TSTypeAliasDeclaration,
		TSTypeAnnotation,
		TSTypeName,
		TSTypeOperatorOperator,
		TSTypeParameterInstantiation,
		VariableDeclaration,
	},
	builder::AstBuilder,
};
use oxc_codegen::Codegen;
use oxc_span::{GetSpan, SPAN, SourceType};

use crate::TypeScript::{
	Machine::Contract::State::ContractStateEnum as State,
	Model,
};
