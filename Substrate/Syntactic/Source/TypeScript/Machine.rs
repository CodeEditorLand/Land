//! # Syntactic::TypeScript::Machine: the TSrc source state machine
//!
//! ## Contract
//!
//! - `State`: the explicit TSrc lifecycle `Read`, `Compose`, `Validate`,
//!   `Render`, `Diff`, `Commit` and `Check`.
//! - `Machine::Read(Text) -> Type<Machine>`: parse one module with OXC, refuse
//!   parse diagnostics, collect the `Model::Source` inventory and refuse a
//!   duplicate declaration; the machine enters `Compose`.
//! - `Machine::Compose(Name, Value)`: check symbol, duplicate and schema
//!   collisions through `Model::Source::Check` and append one `Model::Patch`.
//! - `Machine::Validate()`: re-check the whole source and every patch and enter
//!   `Validate`.
//! - `Machine::Render()`: replace an existing declaration's initialiser at its
//!   OXC span with the value expression rendered by `oxc_codegen`, append a new
//!   declaration rendered through an OXC-parsed stub, re-parse the result and
//!   round-trip every patch back to its `Model::Value`; enter `Render`.
//! - `Machine::Diff()`: compare the rendered bytes with the source and enter
//!   `Diff`.
//! - `Machine::Commit(DryRun)`: return the `Commit` effect intent (`Changed`,
//!   `Bytes`, `Write`) and enter `Commit`, or `Check` in a dry run; it MUST NOT
//!   write a file (mechanism: no filesystem import in this module).
//! - `MUST` preserve authored text outside a replaced initialiser: only the
//!   initialiser span is rewritten (mechanism: `Replace` slices the parsed
//!   span).
//! - `MUST` never hand-build TypeScript: every generated value is an OXC AST
//!   expression rendered by `oxc_codegen` (mechanism: `Expression` and
//!   `Value_Text`).
//! - Refuses a state transition out of order, a missing declaration, a
//!   declaration without an initialiser and a round-trip mismatch (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Replaces or appends a `const`/`let`/`var` declaration only; does not
//!   rewrite interfaces, type aliases, enums or imports.
//! - Appends a new declaration at the end of the module without a type
//!   annotation; the caller supplies the annotation in the authored template
//!   or patches an existing declaration.
//! - Does not write, format or stamp provenance; the caller hands `Commit` to
//!   the Store generation effect and `Eliminate::Emit` owns the write.
//!
//! Because: one explicit state machine over OXC turns every generated TypeScript
//! declaration into a typed value, a checked collision and an AST-rendered
//! initialiser instead of a template substitution.

use oxc_allocator::Allocator;
use oxc_ast::ast::{
	ArrayExpressionElement,
	Declaration as OxcDeclaration,
	Expression,
	ObjectExpression,
	ObjectPropertyKind,
	Program,
	PropertyKey,
	Statement,
	VariableDeclaration,
};
use oxc_ast::builder::DummyAstBuilder;
use oxc_codegen::Codegen;
use oxc_parser::Parser;
use oxc_span::{GetSpan, SPAN, SourceType};

use super::Model;

/// The explicit TSrc lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
	/// Existing source is read and parsed.
	Read,

	/// Generated declarations are composed into the model.
	Compose,

	/// Symbols, types and schemas are checked for collisions.
	Validate,

	/// The model is rendered through OXC codegen.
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

/// One TSrc source machine over one module.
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

		let Parsed = Parser::new(&Allocator, Text, SourceType::ts()).parse();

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
	pub fn Compose(&mut self, Name:&str, Value:Model::Value) -> Result<(), String> {
		if self.State != State::Compose {
			return Err(format!(
				"TypeScript machine: Compose is not legal from {:?}",
				self.State
			));
		}

		let Patch = Model::Patch { Name:Name.to_string(), Value };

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

		Ok(Commit {
			Changed,

			Bytes:self.Output.clone().into_bytes(),

			Write,
		})
	}

	/// Round-trip every rendered patch back to its `Model::Value`.
	///
	/// # Errors
	///
	/// Returns a parse diagnostic or a value mismatch.
	fn Round_Trip(&self) -> Result<(), String> {
		let Allocator = Allocator::default();

		let Parsed = Parser::new(&Allocator, &self.Output, SourceType::ts()).parse();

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

			match From_Expression(Init) {
				Some(Read) => {
					if Read != Each.Value {
						return Err(format!(
							"TypeScript machine: `{}` did not round-trip its \
							 generated value",
							Each.Name
						));
					}
				},

				None => {
					return Err(format!(
						"TypeScript machine: `{}` rendered an unsupported value",
						Each.Name
					));
				},
			}
		}

		Ok(())
	}
}

/// Read, compose, validate, render and diff one module in one call.
///
/// # Errors
///
/// Returns the first read, collision, render or round-trip refusal.
pub fn Run(
	Source:&str,

	Patches:&[(String, Model::Value)],
) -> Result<String, String> {
	let mut Machine = Machine::Read(Source)?;

	for (Name, Value) in Patches {
		Machine.Compose(Name, Value.clone())?;
	}

	Machine.Validate()?;

	Machine.Render()?;

	Machine.Diff()?;

	Ok(Machine.Output)
}

/// Replace one declaration's initialiser at its parsed span.
fn Replace(
	Source:&str,

	Name:&str,

	Value:&Model::Value,
) -> Result<String, String> {
	let Allocator = Allocator::default();

	let Parsed = Parser::new(&Allocator, Source, SourceType::ts()).parse();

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

	let Parsed = Parser::new(&Allocator, Stub, SourceType::ts()).parse();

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

	let mut Program = Parsed.program;

	let mut Replaced = false;

	for Each in &mut Program.body {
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

		First.init = Some(Expression(Value, &Allocator));

		Replaced = true;

		break;
	}

	if !Replaced {
		return Err(String::from(
			"TypeScript machine: stub has no declarator to replace",
		));
	}

	Ok(Codegen::new().build(&Program).code)
}

/// Build the OXC expression for one model value.
fn Expression<'a>(Value:&Model::Value, Allocator:&'a Allocator) -> Expression<'a> {
	let Builder = DummyAstBuilder::new(Allocator);

	match Value {
		Model::Value::String(Text) => {
			Expression::new_string_literal(
				SPAN,
				Allocator.alloc_str(Text),
				None,
				&Builder,
			)
		},

		Model::Value::Number(Value) => {
			Expression::new_numeric_literal(SPAN, *Value, None, &Builder)
		},

		Model::Value::Bool(Value) => {
			Expression::new_boolean_literal(SPAN, *Value, &Builder)
		},

		Model::Value::Null => Expression::new_null_literal(SPAN, &Builder),

		Model::Value::Array(Items) => {
			let mut Elements:oxc_allocator::Vec<'a, ArrayExpressionElement<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

			for Each in Items {
				Elements.push(ArrayExpressionElement::from(Expression(
					Each, Allocator,
				)));
			}

			Expression::new_array_expression(SPAN, Elements, &Builder)
		},

		Model::Value::Object(Members) => {
			let mut Properties:oxc_allocator::Vec<'a, ObjectPropertyKind<'a>> =
				oxc_allocator::Vec::new_in(&Builder);

			for (Key, Item) in Members {
				let Key = PropertyKey::new_static_string_literal(
					SPAN,
					Allocator.alloc_str(Key),
					None,
					&Builder,
				);

				let Item = Expression(Item, Allocator);

				Properties.push(ObjectPropertyKind::new_object_property(
					SPAN, Key, Item, false, &Builder,
				));
			}

			Expression::new_object_expression(SPAN, Properties, &Builder)
		},
	}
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
			Some(Expression::ObjectExpression(_)) => Model::Kind::Object,

			Some(Expression::ArrayExpression(_)) => Model::Kind::Array,

			Some(Expression::TSAsExpression(Inner)) => {
				match &Inner.expression {
					Expression::ObjectExpression(_) => Model::Kind::Object,

					Expression::ArrayExpression(_) => Model::Kind::Array,

					_ => Model::Kind::Const,
				}
			},

			_ => Model::Kind::Const,
		};

		let Kind = match Name.ends_with("Diagram") {
			true => Model::Kind::Diagram,

			false => Kind,
		};

		Push(Model, &Name, Kind);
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

		Expression::NumericLiteral(One) => Some(Model::Value::Number(One.value)),

		Expression::ArrayExpression(One) => From_Array(One),

		Expression::ObjectExpression(One) => From_Object(One),

		_ => None,
	}
}

/// Read one rendered array back into a model value.
fn From_Array(One:&oxc_ast::ast::ArrayExpression<'_>) -> Option<Model::Value> {
	let mut Items:Vec<Model::Value> = Vec::new();

	for Each in &One.elements {
		let Read = match Each {
			ArrayExpressionElement::ObjectExpression(Inner) => From_Object(Inner),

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
