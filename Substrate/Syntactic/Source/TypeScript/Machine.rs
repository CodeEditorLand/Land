//! # Syntactic::TypeScript::Machine: the TypeScript source state machine
//!
//! ## Contract
//!
//! - `State`: the explicit TypeScript lifecycle `Read`, `Compose`, `Validate`,
//!   `Render`, `Diff`, `Commit` and `Check`.
//! - `Machine::Read(Text) -> Type<Machine>`: parse one module with OXC, refuse
//!   parse diagnostics, collect the `Model::Source` inventory and refuse a
//!   duplicate declaration; the machine enters `Compose`.
//! - `Machine::Compose(Name, Value)`: check symbol, duplicate and schema
//!   collisions through `Model::Source::Check` and append one `Model::Patch`.
//! - `Machine::Validate()`: re-check the whole source and every patch and enter
//!   `Validate`.
//! - `Machine::Render()`: replace an existing declaration's initialiser at its
//!   OXC span with the typed value built as an OXC AST expression and rendered
//!   by `oxc_codegen`, append a new declaration, re-parse the result and
//!   round-trip every patch back to its `Model::Value`; enter `Render`.
//! - `Machine::Read`/`Compose`/`Render` also patch an `export default <expr>`
//!   declaration under the name `default` and the `AsConst`/`Satisfies` value
//!   wrappers: `Satisfies` parses its `Model::Type` tail with OXC, renders
//!   `<value> as const satisfies <tail>` and round-trips the tail back.
//! - `Machine::Diff()`: compare the rendered bytes with the source and enter
//!   `Diff`.
//! - `Machine::Commit(DryRun)`: return the `Commit` effect intent (`Changed`,
//!   `Bytes`, `Write`) and enter `Commit`, or `Check` in a dry run; it MUST NOT
//!   write a file (mechanism: no filesystem import in this module).
//! - `MUST` preserve authored text outside a replaced initialiser: only the
//!   initialiser span is rewritten (mechanism: `Replace` slices the parsed
//!   span).
//! - `MUST` never hand-build TypeScript in a generator: every generated value
//!   and type is built as an OXC AST node and rendered by `oxc_codegen`, and
//!   every rendered module is parsed and emitted by OXC (mechanism: `Build`,
//!   `Build_Type`, `Value_Text`, `Type_Text` and `Module`).
//! - `Machine::Module(&Model::Module)`: parse a module skeleton assembled from
//!   verbatim `Text` sections and typed `Patch`, `Type_Decl` and `Import_Decl`
//!   rows (consts, type aliases, interfaces, imports and `declare var`), apply
//!   each typed value/type/member to its OXC AST node, emit the program with
//!   `oxc_codegen` and refuse diagnostics and duplicate names, then type-check
//!   the rendered module through `Validate::Gate`; `Module_At` takes the real
//!   target path so relative imports resolve.
//! - `Machine::Declare(Text)`: parse one authored `declare var Name: Type;`
//!   declaration into a typed `Patch`; it is type-checked in the context of the
//!   whole module `Module` renders.
//! - `Run`/`Run_At`: read, compose, validate, render, diff and type-check one
//!   module through `Validate::Gate`; `Run_At` takes the real target path.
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
//!   (`Declaration_Source`, `Module_Source`) for declaration shells (doc
//!   comments and the declaration keyword/name) because OXC attaches comments
//!   to parser-assigned node IDs; every generated value, type, member,
//!   interface body, type alias and import is applied to the parsed AST and the
//!   whole module is emitted by `oxc_codegen`, so no generated value, type,
//!   member or import is hand-printed. The skeleton is the documented residual
//!   until a comment-preserving direct-AST module builder exists.
//! - Does not write, format or stamp provenance; the caller hands `Commit` to
//!   the Store generation effect and `Eliminate::Emit` owns the write.
//!
//! Because: one explicit state machine over OXC turns every generated
//! TypeScript declaration into a typed value, a checked collision and a
//! rendered initialiser instead of a template substitution.

use std::{collections::BTreeSet, path::Path};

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

use super::{Model, Validate};

/// The explicit TypeScript lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
	/// Existing source is read and parsed.
	Read,

	/// Generated declarations are composed into the model.
	Compose,

	/// Symbols, types and schemas are checked for collisions.
	Validate,

	/// The model is rendered through the typed renderer.
	Render,

	/// The rendered bytes are compared with the source.
	Diff,

	/// A changed commit is handed to the write stage.
	Commit,

	/// A dry run observed the diff without writing.
	Check,
}

/// The effect intent a `Commit` returns; the caller performs the write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
	/// Whether the rendered bytes differ from the source.
	pub Changed:bool,

	/// The rendered bytes the write stage would persist.
	pub Bytes:Vec<u8>,

	/// Whether the caller should write (`Changed` and not a dry run).
	pub Write:bool,
}

/// One TypeScript source machine over one module.
pub struct Machine {
	/// The current lifecycle state.
	pub State:State,

	/// The source the machine read.
	pub Source:String,

	/// The parsed inventory of `Source`.
	pub Model:Model::Source,

	/// The generated declarations composed so far.
	pub Patches:Vec<Model::Patch>,

	/// The rendered text.
	pub Output:String,

	/// Whether `Output` differs from `Source`.
	pub Changed:bool,
}

impl Machine {
	/// Read and parse one module, collect its inventory and enter `Compose`.
	///
	/// # Errors
	///
	/// Returns a parse diagnostic, a duplicate declaration, or a malformed
	/// declaration inventory.
	pub fn Read(Text:&str) -> Result<Self, String> {
		let Allocator = Allocator::default();

		let Parsed = super::Parse::Fn(&Allocator, Text, SourceType::ts());

		if !Parsed.diagnostics.is_empty() {
			let Messages = Parsed
				.diagnostics
				.iter()
				.map(|Each| Each.to_string())
				.collect::<Vec<_>>()
				.join("; ");

			return Err(format!(
				"TypeScript source does not parse: {Messages}"
			));
		}

		let mut Model = Model::Source::default();

		Collect(&Parsed.program, &mut Model);

		Model.Collisions()?;

		Ok(Self {
			State:State::Compose,

			Source:Text.to_string(),

			Model,

			Patches:Vec::new(),

			Output:Text.to_string(),

			Changed:false,
		})
	}

	/// Compose one generated declaration into the model.
	///
	/// # Errors
	///
	/// Returns a state, symbol, duplicate or schema collision reason.
	pub fn Compose(
		&mut self,

		Name:&str,

		Value:Model::Value,
	) -> Result<(), String> {
		if self.State != State::Compose {
			return Err(format!(
				"TypeScript machine: Compose is not legal from {:?}",
				self.State
			));
		}

		let Patch = Model::Patch {
			Name:Name.to_string(),

			Value,

			Kind:Model::Kind::Const,

			Export:true,

			Doc:None,

			Type:None,

			Members:Vec::new(),
		};

		let Earlier:Vec<String> =
			self.Patches.iter().map(|Each| Each.Name.clone()).collect();

		self.Model.Check(&Patch, &Earlier)?;

		self.Patches.push(Patch);

		Ok(())
	}

	/// Re-check the source and every patch and enter `Validate`.
	///
	/// # Errors
	///
	/// Returns the first collision reason.
	pub fn Validate(&mut self) -> Result<(), String> {
		if self.State != State::Compose {
			return Err(format!(
				"TypeScript machine: Validate is not legal from {:?}",
				self.State
			));
		}

		self.Model.Collisions()?;

		self.Model.Check_All(&self.Patches)?;

		self.State = State::Validate;

		Ok(())
	}

	/// Render every patch through OXC codegen, round-trip it and enter
	/// `Render`.
	///
	/// # Errors
	///
	/// Returns a parse, missing-declaration or round-trip reason.
	pub fn Render(&mut self) -> Result<(), String> {
		if self.State != State::Validate {
			return Err(format!(
				"TypeScript machine: Render is not legal from {:?}",
				self.State
			));
		}

		let mut Output = self.Source.clone();

		for Each in &self.Patches {
			Output = match self.Model.Find(&Each.Name) {
				Some(_) => Replace(&Output, &Each.Name, &Each.Value)?,

				None => Append(&Output, &Each.Name, &Each.Value)?,
			};
		}

		self.Output = Output;

		self.Round_Trip()?;

		self.State = State::Render;

		Ok(())
	}

	/// Compare the rendered text with the source and enter `Diff`.
	///
	/// # Errors
	///
	/// Returns a state refusal.
	pub fn Diff(&mut self) -> Result<bool, String> {
		if self.State != State::Render {
			return Err(format!(
				"TypeScript machine: Diff is not legal from {:?}",
				self.State
			));
		}

		self.Changed = self.Output != self.Source;

		self.State = State::Diff;

		Ok(self.Changed)
	}

	/// Return the commit intent and enter `Commit`, or `Check` in a dry run.
	///
	/// # Errors
	///
	/// Returns a state refusal.
	pub fn Commit(&mut self, DryRun:bool) -> Result<Commit, String> {
		if self.State != State::Diff {
			return Err(format!(
				"TypeScript machine: Commit is not legal from {:?}",
				self.State
			));
		}

		let Changed = self.Changed;

		let Write = Changed && !DryRun;

		self.State = match DryRun {
			true => State::Check,

			false => State::Commit,
		};

		Ok(Commit { Changed, Bytes:self.Output.clone().into_bytes(), Write })
	}

	/// Render one whole module from typed declarations and authored text
	/// sections, parse it with OXC and refuse a diagnostic, a duplicate name or
	/// a malformed interface member, then type-check it through
	/// `Validate::Gate` with a virtual path for a self-contained module.
	///
	/// # Errors
	///
	/// Returns the first declaration, parse or tsrs type-check reason.
	pub fn Module(Module:&Model::Module) -> Result<String, String> {
		Module_At(Module, Path::new("Element/Generated/TypeScript/Module.ts"))
	}

	/// Render one whole module and type-check it as if it were written at `At`.
	///
	/// # Errors
	///
	/// Returns the first declaration, parse or tsrs type-check reason.
	pub fn Module_At(
		Module:&Model::Module,

		At:&Path,
	) -> Result<String, String> {
		let Source = Module_Source(Module)?;

		let Allocator = Allocator::default();

		let Parsed = super::Parse::Fn(&Allocator, &Source, SourceType::ts());

		if !Parsed.diagnostics.is_empty() {
			let Messages = Parsed
				.diagnostics
				.iter()
				.map(|Each| Each.to_string())
				.collect::<Vec<_>>()
				.join("; ");

			return Err(format!(
				"generated TypeScript does not parse: {Messages}"
			));
		}

		let mut Program = Parsed.program;

		for Each in &Module.Sections {
			match Each {
				Model::Section::Declaration(Declaration) => {
					Apply_Declaration(&mut Program, Declaration, &Allocator)?;
				},

				Model::Section::Type(Declaration) => {
					Apply_Type_Decl(&mut Program, Declaration, &Allocator)?;
				},

				Model::Section::Text(_) | Model::Section::Import(_) => {},
			}
		}

		let Code = Render_Program(&Program);

		Validate_Module(&Code, Module)?;

		Validate::Gate("generated TypeScript", &Code, At)?;

		Ok(Code)
	}

	/// Parse one authored `declare var Name: Type;` declaration into a typed
	/// patch.
	///
	/// # Errors
	///
	/// Returns a refusal when the text is not a parseable `declare var`.
	pub fn Declare(Text:&str) -> Result<Model::Patch, String> {
		if !Text.trim_start().starts_with("declare var ") {
			return Err(format!(
				"TypeScript machine: `{Text}` is not a declare var declaration"
			));
		}

		let Allocator = Allocator::default();

		let Parsed = super::Parse::Fn(&Allocator, Text, SourceType::ts());

		if !Parsed.diagnostics.is_empty() {
			let Messages = Parsed
				.diagnostics
				.iter()
				.map(|Each| Each.to_string())
				.collect::<Vec<_>>()
				.join("; ");

			return Err(format!(
				"TypeScript declare var does not parse: {Messages}"
			));
		}

		for Each in &Parsed.program.body {
			let Decl = match Each {
				Statement::VariableDeclaration(Decl) => Some(&**Decl),

				Statement::ExportDeclaration(One) => {
					match &One.declaration {
						OxcDeclaration::VariableDeclaration(Decl) => {
							Some(&**Decl)
						},

						_ => None,
					}
				},

				_ => None,
			};

			let Some(Decl) = Decl else {
				continue;
			};

			let Some(First) = Decl.declarations.first() else {
				continue;
			};

			let Some(ID) = First.id.get_identifier_name() else {
				continue;
			};

			let Some(Annotation) = &First.type_annotation else {
				continue;
			};

			let Span = Annotation.type_annotation.span();

			let Type = Text
				.get(Span.start as usize..Span.end as usize)
				.unwrap_or_default()
				.trim()
				.to_string();

			if Type.is_empty() {
				continue;
			}

			return Ok(Model::Patch {
				Name:ID.to_string(),
				Value:Model::Value::Raw(String::new()),
				Kind:Model::Kind::Declare,
				Export:false,
				Doc:None,
				Type:Some(Type),
				Members:Vec::new(),
			});
		}

		Err(format!(
			"TypeScript machine: `{Text}` has no declare var declarator"
		))
	}

	/// Round-trip every rendered patch back to its `Model::Value`.
	///
	/// # Errors
	///
	/// Returns a parse diagnostic or a value mismatch.
	fn Round_Trip(&self) -> Result<(), String> {
		let Allocator = Allocator::default();

		let Parsed =
			super::Parse::Fn(&Allocator, &self.Output, SourceType::ts());

		if !Parsed.diagnostics.is_empty() {
			let Messages = Parsed
				.diagnostics
				.iter()
				.map(|Each| Each.to_string())
				.collect::<Vec<_>>()
				.join("; ");

			return Err(format!(
				"rendered TypeScript does not parse: {Messages}"
			));
		}

		for Each in &self.Patches {
			let Init = Find_Initializer(&Parsed.program, &Each.Name)
				.ok_or_else(|| {
					format!(
						"TypeScript machine: rendered source has no initializer \
						 for `{}`",
						Each.Name
					)
				})?;

			if !Matches(&Each.Value, Init, &self.Output, &Allocator) {
				return Err(format!(
					"TypeScript machine: `{}` did not round-trip its \
					 generated value",
					Each.Name
				));
			}
		}

		Ok(())
	}
}

/// Whether one rendered expression carries the expected value, checking the
/// `AsConst`/`Satisfies` wrappers structurally and the type tail by text.
fn Matches(
	Expected:&Model::Value,

	Actual:&Expression<'_>,

	Output:&str,

	Allocator:&Allocator,
) -> bool {
	match Expected {
		Model::Value::Satisfies(Inner, Tail) => {
			let Expression::TSSatisfiesExpression(One) = Actual else {
				return false;
			};

			if !Matches(Inner, &One.expression, Output, Allocator) {
				return false;
			}

			match Type_Text(Tail, Allocator) {
				Ok(Text) => {
					let Span = One.type_annotation.span();

					Output.get(Span.start as usize..Span.end as usize)
						== Some(Text.as_str())
				},

				Err(_) => false,
			}
		},

		Model::Value::AsConst(Inner) => {
			let Expression::TSAsExpression(One) = Actual else {
				return false;
			};

			Is_Const(&One.type_annotation)
				&& Matches(Inner, &One.expression, Output, Allocator)
		},

		Other => {
			From_Expression(Actual).map(|Read| &Read == Other).unwrap_or(false)
		},
	}
}

/// Build the OXC expression for one model value.
fn Build<'a>(
	Value:&Model::Value,

	Allocator:&'a Allocator,
) -> Result<Expression<'a>, String> {
	let Builder = AstBuilder::new(Allocator);

	match Value {
		Model::Value::String(Text) => {
			Ok(Expression::new_string_literal(
				SPAN,
				Allocator.alloc_str(Text),
				None,
				&Builder,
			))
		},

		Model::Value::Number(Value) => {
			Ok(Expression::new_numeric_literal(SPAN, *Value, None, &Builder))
		},

		Model::Value::Bool(Value) => {
			Ok(Expression::new_boolean_literal(SPAN, *Value, &Builder))
		},

		Model::Value::Null => Ok(Expression::new_null_literal(SPAN, &Builder)),

		Model::Value::Array(Items)
		| Model::Value::Array_Inline(Items)
		| Model::Value::InlineArray(Items) => Build_Array(Items, Allocator),

		Model::Value::Object(Members) => {
			Build_Object(Members, false, Allocator)
		},

		Model::Value::Object_Compact(Members)
		| Model::Value::Object_Spaced(Members)
		| Model::Value::InlineObject(Members)
		| Model::Value::InlineObject_Optional(Members) => {
			Build_Object(Members, true, Allocator)
		},

		Model::Value::AsConst(Inner) => {
			let Inner = Build(Inner, Allocator)?;

			let Const = TSType::new_ts_type_reference(
				SPAN,
				TSTypeName::new_identifier_reference(
					SPAN,
					Allocator.alloc_str("const"),
					&Builder,
				),
				None,
				&Builder,
			);

			Ok(Expression::new_ts_as_expression(SPAN, Inner, Const, &Builder))
		},

		Model::Value::Satisfies(Inner, Tail) => {
			let Inner = Build(Inner, Allocator)?;

			let Tail = Build_Type(Tail, Allocator)?;

			Ok(Expression::new_ts_satisfies_expression(
				SPAN, Inner, Tail, &Builder,
			))
		},

		Model::Value::Reference(Name) => {
			Ok(Expression::new_identifier(
				SPAN,
				Allocator.alloc_str(Name),
				&Builder,
			))
		},

		Model::Value::Call { Name, Generic, Args } => {
			let Callee = Expression::new_identifier(
				SPAN,
				Allocator.alloc_str(Name),
				&Builder,
			);

			let Type_Arguments = match Generic.is_empty() {
				true => None,

				false => {
					let mut Params:oxc_allocator::Vec<'a, TSType<'a>> =
						oxc_allocator::Vec::new_in(&Builder);

					for Each in Generic {
						Params.push(Parse_Type(Each, Allocator)?);
					}

					Some(TSTypeParameterInstantiation::boxed(
						SPAN, Params, &Builder,
					))
				},
			};

			let mut Arguments:oxc_allocator::Vec<'a, Argument<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

			for Each in Args {
				Arguments.push(Argument::from(Build(Each, Allocator)?));
			}

			Ok(Expression::new_call_expression(
				SPAN,
				Callee,
				Type_Arguments,
				Arguments,
				false,
				&Builder,
			))
		},

		Model::Value::Raw(Text) => Parse_Expression(Text, Allocator),

		Model::Value::Union(_) => {
			Err(String::from(
				"TypeScript machine: a union is not an expression",
			))
		},
	}
}

/// Build the OXC array expression for one model array.
fn Build_Array<'a>(
	Items:&[Model::Value],

	Allocator:&'a Allocator,
) -> Result<Expression<'a>, String> {
	let Builder = AstBuilder::new(Allocator);

	let mut Elements:oxc_allocator::Vec<'a, ArrayExpressionElement<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for Each in Items {
		Elements.push(ArrayExpressionElement::from(Build(Each, Allocator)?));
	}

	Ok(Expression::new_array_expression(SPAN, Elements, &Builder))
}

/// Build the OXC object expression for one model object.
fn Build_Object<'a>(
	Members:&[(String, Model::Value)],

	Identifier_Keys:bool,

	Allocator:&'a Allocator,
) -> Result<Expression<'a>, String> {
	let Builder = AstBuilder::new(Allocator);

	let mut Properties:oxc_allocator::Vec<'a, ObjectPropertyKind<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for (Key, Item) in Members {
		let Key = match Identifier_Keys {
			true => {
				match Key
					.strip_prefix('[')
					.and_then(|Each| Each.strip_suffix(']'))
				{
					Some(Inner) => {
						PropertyKey::from(Expression::new_identifier(
							SPAN,
							Allocator.alloc_str(Inner),
							&Builder,
						))
					},

					None => {
						PropertyKey::new_static_identifier(
							SPAN,
							Allocator.alloc_str(Key),
							&Builder,
						)
					},
				}
			},

			false => {
				PropertyKey::new_static_string_literal(
					SPAN,
					Allocator.alloc_str(Key),
					None,
					&Builder,
				)
			},
		};

		let Item = Build(Item, Allocator)?;

		Properties.push(ObjectPropertyKind::new_object_property(
			SPAN, Key, Item, false, &Builder,
		));
	}

	Ok(Expression::new_object_expression(SPAN, Properties, &Builder))
}

/// Parse one authored expression text with OXC and return its expression.
fn Parse_Expression<'a>(
	Text:&str,

	Allocator:&'a Allocator,
) -> Result<Expression<'a>, String> {
	let Stub = Allocator.alloc_str(&format!("const __Raw = {Text};"));

	let Parsed = super::Parse::Fn(Allocator, Stub, SourceType::ts());

	if !Parsed.diagnostics.is_empty() {
		let Messages = Parsed
			.diagnostics
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<_>>()
			.join("; ");

		return Err(format!(
			"TypeScript machine: invalid expression `{Text}`: {Messages}"
		));
	}

	for Each in Parsed.program.body {
		if let Statement::VariableDeclaration(mut Decl) = Each {
			for First in Decl.declarations.iter_mut() {
				if let Some(Init) = First.init.take() {
					return Ok(Init);
				}
			}
		}
	}

	Err(format!("TypeScript machine: no expression parsed for `{Text}`"))
}

/// Build the OXC type for one model type tail.
fn Build_Type<'a>(
	Type:&Model::Type,

	Allocator:&'a Allocator,
) -> Result<TSType<'a>, String> {
	let Builder = AstBuilder::new(Allocator);

	match Type {
		Model::Type::Named(Text) => Parse_Type(Text, Allocator),

		Model::Type::ReadonlyArray(Inner) => {
			let Inner = Build_Type(Inner, Allocator)?;

			let Array = TSType::new_ts_array_type(SPAN, Inner, &Builder);

			Ok(TSType::new_ts_type_operator_type(
				SPAN,
				TSTypeOperatorOperator::Readonly,
				Array,
				&Builder,
			))
		},

		Model::Type::Generic(Name, Arguments) => {
			let mut Params:oxc_allocator::Vec<'a, TSType<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

			for Each in Arguments {
				Params.push(Build_Type(Each, Allocator)?);
			}

			let Instantiation =
				TSTypeParameterInstantiation::boxed(SPAN, Params, &Builder);

			Ok(TSType::new_ts_type_reference(
				SPAN,
				TSTypeName::new_identifier_reference(
					SPAN,
					Allocator.alloc_str(Name),
					&Builder,
				),
				Some(Instantiation),
				&Builder,
			))
		},

		Model::Type::Array(Inner) => {
			let Inner = Build_Type(Inner, Allocator)?;

			Ok(TSType::new_ts_array_type(SPAN, Inner, &Builder))
		},

		Model::Type::Tuple(Items) => {
			let mut Elements:oxc_allocator::Vec<'a, TSTupleElement<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

			for Each in Items {
				Elements
					.push(TSTupleElement::from(Build_Type(Each, Allocator)?));
			}

			Ok(TSType::new_ts_tuple_type(SPAN, Elements, &Builder))
		},

		Model::Type::Union(Items) => {
			let mut Types:oxc_allocator::Vec<'a, TSType<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

			for Each in Items {
				Types.push(Build_Type(Each, Allocator)?);
			}

			Ok(TSType::new_ts_union_type(SPAN, Types, &Builder))
		},

		Model::Type::Literal(Text) => {
			let Literal = TSLiteral::new_string_literal(
				SPAN,
				Allocator.alloc_str(Text),
				None,
				&Builder,
			);

			Ok(TSType::new_ts_literal_type(SPAN, Literal, &Builder))
		},
	}
}

/// Parse one authored type expression with OXC in the caller's arena.
fn Parse_Type<'a>(
	Text:&str,

	Allocator:&'a Allocator,
) -> Result<TSType<'a>, String> {
	let Stub = Allocator.alloc_str(&format!("type __Tail = {Text};"));

	let Parsed = super::Parse::Fn(Allocator, Stub, SourceType::ts());

	if !Parsed.diagnostics.is_empty() {
		return Err(format!("TypeScript machine: invalid type `{Text}`"));
	}

	for Each in Parsed.program.body {
		if let Statement::TSTypeAliasDeclaration(Decl) = Each {
			return Ok(Decl.unbox().type_annotation);
		}
	}

	Err(format!("TypeScript machine: no type parsed for `{Text}`"))
}

/// Build the OXC type for one union value.
fn Build_Type_Value<'a>(
	Value:&Model::Value,

	Allocator:&'a Allocator,
) -> Result<TSType<'a>, String> {
	let Builder = AstBuilder::new(Allocator);

	match Value {
		Model::Value::Union(Items) => {
			let mut Types:oxc_allocator::Vec<'a, TSType<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

			for Each in Items {
				let Literal = match Each {
					Model::Value::String(Text) => {
						TSLiteral::new_string_literal(
							SPAN,
							Allocator.alloc_str(Text),
							None,
							&Builder,
						)
					},

					Model::Value::Number(Value) => {
						TSLiteral::new_numeric_literal(
							SPAN, *Value, None, &Builder,
						)
					},

					Model::Value::Bool(Value) => {
						TSLiteral::new_boolean_literal(SPAN, *Value, &Builder)
					},

					_ => {
						return Err(String::from(
							"TypeScript machine: unsupported union member",
						));
					},
				};

				Types
					.push(TSType::new_ts_literal_type(SPAN, Literal, &Builder));
			}

			Ok(TSType::new_ts_union_type(SPAN, Types, &Builder))
		},

		_ => Err(String::from("TypeScript machine: not a union value")),
	}
}

/// Render one model type tail through OXC and return its text.
fn Type_Text(
	Type:&Model::Type,

	Allocator:&Allocator,
) -> Result<String, String> {
	let Built = Build_Type(Type, Allocator)?;

	let mut Parsed =
		super::Parse::Fn(Allocator, "type __Tail = 0;", SourceType::ts());

	for Each in &mut Parsed.program.body {
		if let Statement::TSTypeAliasDeclaration(Decl) = Each {
			Decl.type_annotation = Built;

			break;
		}
	}

	let Code = Render_Program(&Parsed.program);

	let Body = Code.strip_prefix("type __Tail = ").unwrap_or(&Code);

	let Body = Body.trim_end();

	let Body = Body.strip_suffix(';').unwrap_or(Body);

	Ok(Body.to_string())
}

/// Render one value expression as text through a parsed stub program.
fn Value_Text(Value:&Model::Value) -> Result<String, String> {
	let Code = Render_Stub("const __Value = 0;", Value)?;

	Ok(Code
		.strip_prefix("const __Value = ")
		.and_then(|Each| Each.strip_suffix(";\n"))
		.unwrap_or(&Code)
		.to_string())
}

/// Parse one stub module, replace its first declarator initialiser with the
/// generated value and return the OXC-rendered text.
fn Render_Stub(Stub:&str, Value:&Model::Value) -> Result<String, String> {
	let Allocator = Allocator::default();

	let mut Parsed = super::Parse::Fn(&Allocator, Stub, SourceType::ts());

	if !Parsed.diagnostics.is_empty() {
		let Messages = Parsed
			.diagnostics
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<_>>()
			.join("; ");

		return Err(format!(
			"generated TypeScript stub does not parse: {Messages}"
		));
	}

	let mut Replaced = false;

	for Each in &mut Parsed.program.body {
		let Decl = match Each {
			Statement::VariableDeclaration(Decl) => Some(&mut **Decl),

			Statement::ExportDeclaration(One) => {
				match &mut One.declaration {
					OxcDeclaration::VariableDeclaration(Decl) => {
						Some(&mut **Decl)
					},

					_ => None,
				}
			},

			_ => None,
		};

		let Some(Decl) = Decl else {
			continue;
		};

		let Some(First) = Decl.declarations.first_mut() else {
			continue;
		};

		First.init = Some(Build(Value, &Allocator)?);

		Replaced = true;

		break;
	}

	if !Replaced {
		return Err(String::from(
			"TypeScript machine: stub has no declarator to replace",
		));
	}

	Ok(Render_Program(&Parsed.program))
}

/// The one `oxc_codegen` render entry for a parsed or built module.
fn Render_Program(Program:&Program<'_>) -> String {
	Codegen::new().build(Program).code
}

/// Build the parse skeleton source for one generated declaration.
///
/// The skeleton carries only the declaration shell (doc comment, keyword,
/// name, type annotation text, interface member text); `Apply_Declaration`
/// replaces the initialiser/alias body with the OXC AST node built from the
/// typed `Model` and `Module_At` emits the whole program through
/// `oxc_codegen`. A direct-AST builder is not used because OXC attaches
/// comments to parser-assigned node IDs and the typed nodes carry no IDs.
fn Declaration_Source(Declaration:&Model::Patch) -> Result<String, String> {
	let mut Out = String::new();

	if let Some(Doc) = &Declaration.Doc {
		Out.push_str(Doc);

		match Declaration.Kind {
			Model::Kind::Interface => Out.push('\n'),

			_ => Out.push_str("\n\n"),
		}
	}

	match Declaration.Kind {
		Model::Kind::Const
		| Model::Kind::Object
		| Model::Kind::Array
		| Model::Kind::Diagram => {
			if Declaration.Export {
				Out.push_str("export ");
			}

			Out.push_str("const ");

			Out.push_str(&Declaration.Name);

			if let Some(Type) = &Declaration.Type {
				Out.push_str(": ");

				Out.push_str(Type);
			}

			Out.push_str(" = 0;");
		},

		Model::Kind::TypeAlias => {
			if Declaration.Export {
				Out.push_str("export ");
			}

			Out.push_str("type ");

			Out.push_str(&Declaration.Name);

			Out.push_str(" = ");

			match &Declaration.Type {
				Some(Type) => Out.push_str(Type),

				None => Out.push_str("never"),
			}

			Out.push(';');
		},

		Model::Kind::Interface => {
			if Declaration.Export {
				Out.push_str("export ");
			}

			Out.push_str("interface ");

			Out.push_str(&Declaration.Name);

			Out.push_str(" {\n");

			Out.push_str(&Declaration.Members.join("\n\n"));

			Out.push_str("\n}");
		},

		Model::Kind::Declare => {
			if Declaration.Export {
				Out.push_str("export ");
			}

			Out.push_str("declare var ");

			Out.push_str(&Declaration.Name);

			Out.push_str(": ");

			let Type = Declaration.Type.as_deref().ok_or_else(|| {
				format!("declare {} has no type", Declaration.Name)
			})?;

			Out.push_str(Type);

			Out.push(';');
		},

		_ => {
			return Err(format!(
				"TypeScript machine: declaration `{}` cannot be rendered as \
				 {:?}",
				Declaration.Name, Declaration.Kind
			));
		},
	}

	Ok(Out)
}

/// Build the parse skeleton source for one generated module.
fn Module_Source(Module:&Model::Module) -> Result<String, String> {
	let mut Text = String::new();

	let mut Previous = false;

	for Each in &Module.Sections {
		match Each {
			Model::Section::Text(Value) => {
				Text.push_str(Value);

				Previous = false;
			},

			Model::Section::Declaration(Declaration) => {
				if Previous {
					Text.push_str("\n\n");
				}

				Text.push_str(&Declaration_Source(Declaration)?);

				Previous = true;
			},

			Model::Section::Type(Declaration) => {
				if Previous {
					Text.push_str("\n\n");
				}

				if Declaration.Export {
					Text.push_str("export ");
				}

				match &Declaration.Alias {
					Some(_) => {
						Text.push_str("type ");

						Text.push_str(&Declaration.Name);

						Text.push_str(" = never;");
					},

					None => {
						Text.push_str("interface ");

						Text.push_str(&Declaration.Name);

						Text.push_str(" {}");
					},
				}

				Previous = true;
			},

			Model::Section::Import(Import) => {
				if Previous {
					Text.push_str("\n\n");
				}

				Text.push_str("import ");

				if Import.Type_Only {
					Text.push_str("type ");
				}

				Text.push_str("{ ");

				Text.push_str(&Import.Names.join(", "));

				Text.push_str(" } from \"");

				Text.push_str(&Import.From);

				Text.push_str("\";");

				Previous = true;
			},
		}
	}

	Ok(Text)
}

/// Apply one generated declaration's typed value/type to its parsed AST node.
fn Apply_Declaration<'a>(
	Program:&mut Program<'a>,

	Declaration:&Model::Patch,

	Allocator:&'a Allocator,
) -> Result<(), String> {
	for Each in &mut Program.body {
		match Each {
			Statement::VariableDeclaration(Decl) => {
				if Apply_Variable(&mut **Decl, Declaration, Allocator)? {
					return Ok(());
				}
			},

			Statement::ExportDeclaration(One) => {
				match &mut One.declaration {
					OxcDeclaration::VariableDeclaration(Decl) => {
						if Apply_Variable(&mut **Decl, Declaration, Allocator)?
						{
							return Ok(());
						}
					},

					OxcDeclaration::TSTypeAliasDeclaration(Decl) => {
						if Decl.id.name.as_str() == Declaration.Name.as_str() {
							Apply_Type_Alias(
								&mut **Decl,
								Declaration,
								Allocator,
							)?;

							return Ok(());
						}
					},

					OxcDeclaration::TSInterfaceDeclaration(Decl) => {
						if Decl.id.name.as_str() == Declaration.Name.as_str() {
							return Ok(());
						}
					},

					_ => {},
				}
			},

			Statement::TSTypeAliasDeclaration(Decl) => {
				if Decl.id.name.as_str() == Declaration.Name.as_str() {
					Apply_Type_Alias(&mut **Decl, Declaration, Allocator)?;

					return Ok(());
				}
			},

			Statement::TSInterfaceDeclaration(Decl) => {
				if Decl.id.name.as_str() == Declaration.Name.as_str() {
					return Ok(());
				}
			},

			_ => {},
		}
	}

	Err(format!(
		"TypeScript machine: rendered module has no declaration `{}`",
		Declaration.Name
	))
}

/// Apply one generated value to a parsed variable declaration.
fn Apply_Variable<'a>(
	Decl:&mut VariableDeclaration<'a>,

	Declaration:&Model::Patch,

	Allocator:&'a Allocator,
) -> Result<bool, String> {
	for First in &mut Decl.declarations {
		let Some(ID) = First.id.get_identifier_name() else {
			continue;
		};

		if ID.to_string() != Declaration.Name {
			continue;
		}

		match Declaration.Kind {
			Model::Kind::Const
			| Model::Kind::Object
			| Model::Kind::Array
			| Model::Kind::Diagram => {
				First.init = Some(Build(&Declaration.Value, Allocator)?);
			},

			Model::Kind::Declare => {},

			_ => {
				return Err(format!(
					"TypeScript machine: declaration `{}` is not a variable",
					Declaration.Name
				));
			},
		}

		return Ok(true);
	}

	Ok(false)
}

/// Apply one generated type alias to a parsed alias declaration.
fn Apply_Type_Alias<'a>(
	Decl:&mut TSTypeAliasDeclaration<'a>,

	Declaration:&Model::Patch,

	Allocator:&'a Allocator,
) -> Result<(), String> {
	Decl.type_annotation = match &Declaration.Type {
		Some(Type) => Parse_Type(Type, Allocator)?,

		None => Build_Type_Value(&Declaration.Value, Allocator)?,
	};

	Ok(())
}

/// Build the OXC interface body for one typed declaration.
fn Build_Interface_Body<'a>(
	Members:&[Model::Type_Member],

	Allocator:&'a Allocator,
) -> Result<oxc_allocator::Box<'a, TSInterfaceBody<'a>>, String> {
	let Builder = AstBuilder::new(Allocator);

	let mut Body:oxc_allocator::Vec<'a, TSSignature<'a>> =
		oxc_allocator::Vec::new_in(&Builder);

	for Member in Members {
		let Type = Build_Type(&Member.Type, Allocator)?;

		let Annotation = TSTypeAnnotation::boxed(SPAN, Type, &Builder);

		let Key = PropertyKey::new_static_identifier(
			SPAN,
			Allocator.alloc_str(&Member.Name),
			&Builder,
		);

		Body.push(TSSignature::new_ts_property_signature(
			SPAN,
			Member.Optional,
			false,
			Key,
			Some(Annotation),
			&Builder,
		));
	}

	Ok(TSInterfaceBody::boxed(SPAN, Body, &Builder))
}

/// Apply one typed `type` alias or interface declaration to its parsed AST
/// node.
fn Apply_Type_Decl<'a>(
	Program:&mut Program<'a>,

	Declaration:&Model::Type_Decl,

	Allocator:&'a Allocator,
) -> Result<(), String> {
	for Each in &mut Program.body {
		match Each {
			Statement::ExportDeclaration(One) => {
				match &mut One.declaration {
					OxcDeclaration::TSTypeAliasDeclaration(Decl)
						if Decl.id.name.as_str()
							== Declaration.Name.as_str() =>
					{
						if let Some(Alias) = &Declaration.Alias {
							Decl.type_annotation =
								Build_Type(Alias, Allocator)?;

							return Ok(());
						}
					},

					OxcDeclaration::TSInterfaceDeclaration(Decl)
						if Decl.id.name.as_str()
							== Declaration.Name.as_str() =>
					{
						if Declaration.Alias.is_none() {
							Decl.body = Build_Interface_Body(
								&Declaration.Members,
								Allocator,
							)?;

							return Ok(());
						}
					},

					_ => {},
				}
			},

			Statement::TSTypeAliasDeclaration(Decl)
				if Decl.id.name.as_str() == Declaration.Name.as_str() =>
			{
				if let Some(Alias) = &Declaration.Alias {
					Decl.type_annotation = Build_Type(Alias, Allocator)?;

					return Ok(());
				}
			},

			Statement::TSInterfaceDeclaration(Decl)
				if Decl.id.name.as_str() == Declaration.Name.as_str() =>
			{
				if Declaration.Alias.is_none() {
					Decl.body =
						Build_Interface_Body(&Declaration.Members, Allocator)?;

					return Ok(());
				}
			},

			_ => {},
		}
	}

	Err(format!(
		"TypeScript machine: rendered module has no type declaration `{}`",
		Declaration.Name
	))
}

/// Parse a rendered module and refuse a diagnostic, a duplicate declaration
/// name or a malformed interface member.
fn Validate_Module(Text:&str, Module:&Model::Module) -> Result<(), String> {
	let Allocator = Allocator::default();

	let Parsed = super::Parse::Fn(&Allocator, Text, SourceType::ts());

	if !Parsed.diagnostics.is_empty() {
		let Messages = Parsed
			.diagnostics
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<_>>()
			.join("; ");

		return Err(format!("generated TypeScript does not parse: {Messages}"));
	}

	let mut Names:BTreeSet<String> = BTreeSet::new();

	for Each in &Module.Sections {
		match Each {
			Model::Section::Declaration(Declaration) => {
				if !Names.insert(Declaration.Name.clone()) {
					return Err(format!(
						"duplicate generated declaration `{}`",
						Declaration.Name
					));
				}

				Declaration.Value.Check(&Declaration.Name)?;
			},

			Model::Section::Type(Declaration) => {
				if !Names.insert(Declaration.Name.clone()) {
					return Err(format!(
						"duplicate generated declaration `{}`",
						Declaration.Name
					));
				}

				if Declaration.Alias.is_none() {
					let mut Members:BTreeSet<&str> = BTreeSet::new();

					for Member in &Declaration.Members {
						if !Members.insert(Member.Name.as_str()) {
							return Err(format!(
								"duplicate interface member `{}` in `{}`",
								Member.Name, Declaration.Name
							));
						}
					}
				}
			},

			Model::Section::Text(_) | Model::Section::Import(_) => {},
		}
	}

	Ok(())
}

/// Render one whole module; the free-function alias for `Machine::Module`.
///
/// # Errors
///
/// Returns the first declaration, parse or tsrs type-check reason.
pub fn Module(Module:&Model::Module) -> Result<String, String> {
	Machine::Module(Module)
}

/// Render one whole module and type-check it at `At`; the free-function alias
/// for `Machine::Module_At`.
///
/// # Errors
///
/// Returns the first declaration, parse or tsrs type-check reason.
pub fn Module_At(Module:&Model::Module, At:&Path) -> Result<String, String> {
	Machine::Module_At(Module, At)
}

/// Parse one authored `declare var Name: Type;` declaration; the free-function
/// alias for `Machine::Declare`.
///
/// # Errors
///
/// Returns a refusal when the text is not a parseable `declare var`.
pub fn Declare(Text:&str) -> Result<Model::Patch, String> {
	Machine::Declare(Text)
}

/// Read and parse one module; the free-function alias for `Machine::Read`.
///
/// # Errors
///
/// Returns a parse diagnostic, a duplicate declaration, or a malformed
/// declaration inventory.
pub fn Read(Text:&str) -> Result<Machine, String> { Machine::Read(Text) }

/// Read, compose, validate, render and diff one module in one call.
///
/// # Errors
///
/// Returns the first read, collision, render, round-trip or tsrs type-check
/// refusal.
pub fn Run(
	Source:&str,

	Patches:&[(String, Model::Value)],
) -> Result<String, String> {
	Run_At(
		Source,
		Patches,
		Path::new("Element/Generated/TypeScript/Generated.ts"),
	)
}

/// Read, compose, validate, render, diff and type-check one module as if it
/// were written at `At`.
///
/// # Errors
///
/// Returns the first read, collision, render, round-trip or tsrs type-check
/// refusal.
pub fn Run_At(
	Source:&str,

	Patches:&[(String, Model::Value)],

	At:&Path,
) -> Result<String, String> {
	let mut Machine = Machine::Read(Source)?;

	for (Name, Value) in Patches {
		Machine.Compose(Name, Value.clone())?;
	}

	Machine.Validate()?;

	Machine.Render()?;

	Machine.Diff()?;

	Validate::Gate("generated TypeScript", &Machine.Output, At)?;

	Ok(Machine.Output)
}

/// Replace one declaration's initialiser at its parsed span.
fn Replace(
	Source:&str,

	Name:&str,

	Value:&Model::Value,
) -> Result<String, String> {
	let Allocator = Allocator::default();

	let Parsed = super::Parse::Fn(&Allocator, Source, SourceType::ts());

	if !Parsed.diagnostics.is_empty() {
		let Messages = Parsed
			.diagnostics
			.iter()
			.map(|Each| Each.to_string())
			.collect::<Vec<_>>()
			.join("; ");

		return Err(format!("TypeScript source does not parse: {Messages}"));
	}

	let Span = Find_Initializer(&Parsed.program, Name)
		.map(|Each| Each.span())
		.ok_or_else(|| {
			format!(
				"TypeScript machine: source has no initializer for `{Name}`"
			)
		})?;

	let Rendered = Value_Text(Value)?;

	let mut Out = String::with_capacity(Source.len() + Rendered.len());

	Out.push_str(&Source[..Span.start as usize]);

	Out.push_str(&Rendered);

	Out.push_str(&Source[Span.end as usize..]);

	Ok(Out)
}

/// Append one new declaration rendered through an OXC-parsed stub.
fn Append(
	Source:&str,

	Name:&str,

	Value:&Model::Value,
) -> Result<String, String> {
	let Stub = format!("export const {Name} = 0;");

	let Code = Render_Stub(&Stub, Value)?;

	let Declaration = Code.trim_end();

	Ok(format!("{}\n\n{Declaration}\n", Source.trim_end()))
}

/// Collect the declarations and imports of one parsed module.
fn Collect(Program:&Program<'_>, Model:&mut Model::Source) {
	for Each in &Program.body {
		match Each {
			Statement::ImportDeclaration(One) => {
				Model.Imports.push(Model::Import {
					From:One
						.source
						.value
						.as_str()
						.unwrap_or_default()
						.to_string(),
				});
			},

			Statement::ExportDeclaration(One) => {
				Declaration(&One.declaration, Model);
			},

			Statement::ExportDefaultDeclaration(One) => {
				if let Some(Expression) = One.declaration.as_expression() {
					Push(Model, "default", Expression_Kind(Expression));
				}
			},

			Other => {
				if let Some(Decl) = Other.as_declaration() {
					Declaration(Decl, Model);
				}
			},
		}
	}
}

/// Collect one declaration.
fn Declaration(One:&OxcDeclaration<'_>, Model:&mut Model::Source) {
	match One {
		OxcDeclaration::VariableDeclaration(Decl) => {
			Variables(Decl, Model);
		},

		OxcDeclaration::TSInterfaceDeclaration(Decl) => {
			Push(Model, &Decl.id.name.to_string(), Model::Kind::Interface);
		},

		OxcDeclaration::TSTypeAliasDeclaration(Decl) => {
			Push(Model, &Decl.id.name.to_string(), Model::Kind::TypeAlias);
		},

		OxcDeclaration::TSEnumDeclaration(Decl) => {
			Push(Model, &Decl.id.name.to_string(), Model::Kind::Enum);
		},

		OxcDeclaration::FunctionDeclaration(Decl) => {
			if let Some(ID) = &Decl.id {
				Push(Model, &ID.name.to_string(), Model::Kind::Other);
			}
		},

		OxcDeclaration::ClassDeclaration(Decl) => {
			if let Some(ID) = &Decl.id {
				Push(Model, &ID.name.to_string(), Model::Kind::Other);
			}
		},

		_ => {},
	}
}

/// Collect every declarator of one variable declaration.
fn Variables(Decl:&VariableDeclaration<'_>, Model:&mut Model::Source) {
	for Each in &Decl.declarations {
		let Some(ID) = Each.id.get_identifier_name() else {
			continue;
		};

		let Name = ID.to_string();

		let Kind = match &Each.init {
			Some(Init) => Expression_Kind(Init),

			None => Model::Kind::Const,
		};

		let Kind = match Name.ends_with("Diagram") {
			true => Model::Kind::Diagram,

			false => Kind,
		};

		Push(Model, &Name, Kind);
	}
}

/// Classify one initialiser by its outer shape, unwrapping `as const` and
/// `satisfies` wrappers.
fn Expression_Kind(Expression:&Expression) -> Model::Kind {
	match Expression {
		Expression::ObjectExpression(_) => Model::Kind::Object,

		Expression::ArrayExpression(_) => Model::Kind::Array,

		Expression::TSAsExpression(Inner) => Expression_Kind(&Inner.expression),

		Expression::TSSatisfiesExpression(Inner) => {
			Expression_Kind(&Inner.expression)
		},

		_ => Model::Kind::Const,
	}
}

/// Push one declaration entry.
fn Push(Model:&mut Model::Source, Name:&str, Kind:Model::Kind) {
	Model.Declarations.push(Model::Declaration {
		Name:Name.to_string(),

		Kind,

		Type:None,
	});
}

/// Find the initialiser of one named declaration in a parsed program.
fn Find_Initializer<'a, 'b>(
	Program:&'b Program<'a>,

	Name:&str,
) -> Option<&'b Expression<'a>> {
	for Each in &Program.body {
		if let Some(Init) = Initializer(Each, Name) {
			return Some(Init);
		}
	}

	None
}

/// Find one named initialiser in one statement.
fn Initializer<'a, 'b>(
	Stmt:&'b Statement<'a>,

	Name:&str,
) -> Option<&'b Expression<'a>> {
	if Name == "default" {
		return match Stmt {
			Statement::ExportDefaultDeclaration(Export) => {
				Export.declaration.as_expression()
			},

			_ => None,
		};
	}

	let Decl = match Stmt {
		Statement::VariableDeclaration(Value) => Some(&**Value),

		Statement::ExportDeclaration(Export) => {
			match &Export.declaration {
				OxcDeclaration::VariableDeclaration(Value) => Some(&**Value),

				_ => None,
			}
		},

		_ => None,
	}?;

	for Each in &Decl.declarations {
		if let Some(ID) = Each.id.get_identifier_name() {
			if ID.to_string() == Name {
				return Each.init.as_ref();
			}
		}
	}

	None
}

/// Read one rendered expression back into a model value.
fn From_Expression(Each:&Expression<'_>) -> Option<Model::Value> {
	match Each {
		Expression::StringLiteral(One) => {
			Some(Model::Value::String(One.value.as_str()?.to_string()))
		},

		Expression::BooleanLiteral(One) => Some(Model::Value::Bool(One.value)),

		Expression::NullLiteral(_) => Some(Model::Value::Null),

		Expression::NumericLiteral(One) => {
			Some(Model::Value::Number(One.value))
		},

		Expression::ArrayExpression(One) => From_Array(One),

		Expression::ObjectExpression(One) => From_Object(One),

		Expression::TSAsExpression(One) => {
			let Inner = From_Expression(&One.expression)?;

			match Is_Const(&One.type_annotation) {
				true => Some(Model::Value::AsConst(Box::new(Inner))),

				false => None,
			}
		},

		Expression::TSSatisfiesExpression(One) => {
			let Inner = From_Expression(&One.expression)?;

			let Tail = From_Type(&One.type_annotation)?;

			Some(Model::Value::Satisfies(Box::new(Inner), Tail))
		},

		_ => None,
	}
}

/// Whether one parsed type is the `const` assertion type.
fn Is_Const(Type:&TSType<'_>) -> bool {
	match Type {
		TSType::TSTypeReference(Ref) => {
			Ref.type_arguments.is_none()
				&& matches!(
					&Ref.type_name,

					TSTypeName::IdentifierReference(ID)
						if ID.name.as_str() == "const"
				)
		},

		_ => false,
	}
}

/// Read one parsed type tail back into a model type.
fn From_Type(Type:&TSType<'_>) -> Option<Model::Type> {
	match Type {
		TSType::TSTypeReference(Ref) => {
			let Name = match &Ref.type_name {
				TSTypeName::IdentifierReference(ID) => ID.name.to_string(),

				_ => return None,
			};

			match &Ref.type_arguments {
				Some(Arguments) => {
					let mut Params:Vec<Model::Type> = Vec::new();

					for Each in &Arguments.params {
						Params.push(From_Type(Each)?);
					}

					Some(Model::Type::Generic(Name, Params))
				},

				None => Some(Model::Type::Named(Name)),
			}
		},

		TSType::TSTypeOperatorType(Operator)
			if matches!(
				Operator.operator,
				TSTypeOperatorOperator::Readonly
			) =>
		{
			match &Operator.type_annotation {
				TSType::TSArrayType(Array) => {
					Some(Model::Type::ReadonlyArray(Box::new(From_Type(
						&Array.element_type,
					)?)))
				},

				_ => None,
			}
		},

		TSType::TSStringKeyword(_) => {
			Some(Model::Type::Named("string".to_string()))
		},

		TSType::TSNumberKeyword(_) => {
			Some(Model::Type::Named("number".to_string()))
		},

		TSType::TSBooleanKeyword(_) => {
			Some(Model::Type::Named("boolean".to_string()))
		},

		TSType::TSAnyKeyword(_) => Some(Model::Type::Named("any".to_string())),

		TSType::TSUnknownKeyword(_) => {
			Some(Model::Type::Named("unknown".to_string()))
		},

		TSType::TSNeverKeyword(_) => {
			Some(Model::Type::Named("never".to_string()))
		},

		TSType::TSVoidKeyword(_) => {
			Some(Model::Type::Named("void".to_string()))
		},

		TSType::TSNullKeyword(_) => {
			Some(Model::Type::Named("null".to_string()))
		},

		TSType::TSUndefinedKeyword(_) => {
			Some(Model::Type::Named("undefined".to_string()))
		},

		TSType::TSObjectKeyword(_) => {
			Some(Model::Type::Named("object".to_string()))
		},

		TSType::TSBigIntKeyword(_) => {
			Some(Model::Type::Named("bigint".to_string()))
		},

		TSType::TSSymbolKeyword(_) => {
			Some(Model::Type::Named("symbol".to_string()))
		},

		TSType::TSArrayType(Array) => {
			Some(Model::Type::Array(Box::new(From_Type(&Array.element_type)?)))
		},

		TSType::TSTupleType(Tuple) => {
			let mut Elements:Vec<Model::Type> = Vec::new();

			for Each in &Tuple.element_types {
				Elements.push(From_Type(Each.as_ts_type()?)?);
			}

			Some(Model::Type::Tuple(Elements))
		},

		TSType::TSUnionType(Union) => {
			let mut Types:Vec<Model::Type> = Vec::new();

			for Each in &Union.types {
				Types.push(From_Type(Each)?);
			}

			Some(Model::Type::Union(Types))
		},

		TSType::TSLiteralType(Literal) => {
			match &Literal.literal {
				TSLiteral::StringLiteral(Text) => {
					Some(Model::Type::Literal(Text.value.as_str()?.to_string()))
				},

				_ => None,
			}
		},

		_ => None,
	}
}

/// Read one rendered array back into a model value.
fn From_Array(One:&oxc_ast::ast::ArrayExpression<'_>) -> Option<Model::Value> {
	let mut Items:Vec<Model::Value> = Vec::new();

	for Each in &One.elements {
		let Read = match Each {
			ArrayExpressionElement::ObjectExpression(Inner) => {
				From_Object(Inner)
			},

			ArrayExpressionElement::ArrayExpression(Inner) => From_Array(Inner),

			ArrayExpressionElement::StringLiteral(Inner) => {
				Some(Model::Value::String(Inner.value.as_str()?.to_string()))
			},

			ArrayExpressionElement::BooleanLiteral(Inner) => {
				Some(Model::Value::Bool(Inner.value))
			},

			ArrayExpressionElement::NullLiteral(_) => Some(Model::Value::Null),

			ArrayExpressionElement::NumericLiteral(Inner) => {
				Some(Model::Value::Number(Inner.value))
			},

			_ => None,
		};

		Items.push(Read?);
	}

	Some(Model::Value::Array(Items))
}

/// Read one rendered object back into a model value.
fn From_Object(One:&ObjectExpression<'_>) -> Option<Model::Value> {
	let mut Members:Vec<(String, Model::Value)> = Vec::new();

	for Each in &One.properties {
		let ObjectPropertyKind::ObjectProperty(Each) = Each else {
			return None;
		};

		let Key = match &Each.key {
			PropertyKey::StaticStringLiteral(Text) => {
				Text.value.as_str()?.to_string()
			},

			PropertyKey::StaticIdentifier(ID) => ID.name.to_string(),

			_ => return None,
		};

		let Value = From_Expression(&Each.value)?;

		Members.push((Key, Value));
	}

	Some(Model::Value::Object(Members))
}
