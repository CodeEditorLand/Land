//! # Eliminate::Stage::TypeScript::Support::Promote: promote functions to async and await their callers
//!
//! ## Contract
//!
//! - `Fn(Source:&str, Program:&Program, Nodes:&AstNodes, Semantic:&Semantic, Entries:&[Entry]) -> PromotionResult`:
//!   process promoted `Entry::Binding` import bindings (every local reference
//!   must be a direct call; each call gains `await` with precedence
//!   parentheses and its enclosing function is promoted) and `Entry::Function`
//!   seeds (an already `async` seed needs no edit); every promoted function
//!   gains `async`, a synchronous return annotation is wrapped
//!   `Promise<...>`, its local callers gain `await` and are promoted
//!   recursively, and each promoted function's exported names are reported in
//!   `Exports`.
//! - `MUST` return the first concrete `Blocker` instead of edits when a
//!   binding/function is written, used as a type, used as a non-call value,
//!   called at top level or in a method/accessor/constructor/class field, is
//!   overloaded, has an explicit variable type annotation, or cannot be named
//!   for its callers (mechanism: `Identity::Fn`, `Enclosing::Fn`).
//!
//! ## Limits
//!
//! - Does not touch import/export declarations; cross-file propagation turns
//!   `Exports` into workspace `Promote::Entry::Binding` work in importing
//!   modules.
//! - Does not re-emit code; edits are byte splices at the existing spans.

/// The edits and promoted export names of one module promotion, or a blocker.
pub(in crate::Stage::TypeScript) struct PromotionResult {
	/// The byte edits to apply.
	pub Edits: Vec<(usize, usize, String)>,

	/// Exported names of the functions promoted in this module.
	pub Exports: Vec<String>,

	/// The first concrete blocker, when the promotion cannot soundly apply.
	pub Blocker: Option<String>,
}

/// One promotion seed in the current module.
pub(in crate::Stage::TypeScript) enum Entry {
	/// A binding whose value is known to be async now (a promoted import).
	Binding(SymbolId),

	/// A function node that must become async (the enclosing function of a
	/// promoted import read, or a promoted local function).
	Function(NodeId),
}

/// One function to promote to async.
struct PendingFunction {
	NodeID: NodeId,

	Span: Span,

	ReturnWrap: Option<(usize, usize, String)>,
}

/// Promote the functions and await the callers named by `Entries`.
pub(in crate::Stage::TypeScript) fn Fn(
	Source: &str,

	Program: &Program<'_>,

	Nodes: &AstNodes<'_>,

	Semantic: &Semantic<'_>,

	Entries: &[Entry],
) -> PromotionResult {
	let Scoping = Semantic.scoping();

	let Exported = ExportedNames(Program, Scoping);

	let mut Edits: Vec<(usize, usize, String)> = Vec::new();

	let mut Pending: Vec<PendingFunction> = Vec::new();

	let mut Exports: Vec<String> = Vec::new();

	let mut Blocker: Option<String> = None;

	for Each in Entries {
		if Blocker.is_some() {
			break;
		}

		match Each {
			Entry::Function(NodeID) => {
				match EnsurePending(&mut Pending, Nodes, Source, *NodeID) {
					Ok(_) => {},

					Err(Why) => Blocker = Some(Why),
				}
			},

			Entry::Binding(Symbol) => {
				for ReferenceID in Scoping.get_resolved_reference_ids(*Symbol) {
					if Blocker.is_some() {
						break;
					}

					let Reference = Scoping.get_reference(*ReferenceID);

					let RefSpan = Semantic.reference_span(Reference);

					match CheckRead(
						Source,
						Nodes,
						Reference.is_type() || Reference.flags().is_value_as_type(),
						Reference.is_write(),
						Reference.is_read(),
						Reference.node_id(),
						RefSpan,
					) {
						Ok(ExportBoundary) => {
							match ExportBoundary {
								true => continue,

								false => {},
							}
						},

						Err(Why) => {
							Blocker = Some(Why);

							break;
						},
					}

					let Some((CallID, CallSpan)) =
						crate::Stage::TypeScript::Support::Import::Await::Caller(
							Nodes,
							Reference.node_id(),
							RefSpan,
						)
					else {
						Blocker = Some(format!(
							"promoted import is used as a value, not a direct call, at {}",
							crate::Stage::TypeScript::Support::Import::Identity::At(
								Source,
								RefSpan.start as usize,
							)
						));

						break;
					};

					match AwaitEdit(Source, Nodes, CallID, CallSpan) {
						Some(Edit) => Edits.push(Edit),

						None => {
							Blocker = Some(format!(
								"promoted import call at {} cannot be read for rewriting",
								crate::Stage::TypeScript::Support::Import::Identity::At(
									Source,
									CallSpan.start as usize,
								)
							));

							break;
						},
					}

					let Some(Target) = crate::Stage::TypeScript::Support::Import::Enclosing::Fn(
						Nodes,
						Reference.node_id(),
						RefSpan,
					) else {
						Blocker = Some(format!(
							"promoted call at {} is outside a promotable function body (top level, method, accessor, constructor or class field)",
							crate::Stage::TypeScript::Support::Import::Identity::At(
								Source,
								RefSpan.start as usize,
							)
						));

						break;
					};

					if let Err(Why) =
						EnsurePending(&mut Pending, Nodes, Source, Target.NodeID)
					{
						Blocker = Some(Why);

						break;
					}
				}
			},
		}
	}

	let mut Index = 0usize;

	while Blocker.is_none() && Index < Pending.len() {
		let Each = Pending[Index].NodeID;

		let EachSpan = Pending[Index].Span;

		let EachWrap = Pending[Index].ReturnWrap.clone();

		Index += 1;

		let SymbolOption = match crate::Stage::TypeScript::Support::Import::Identity::Fn(
			Source, Nodes, Semantic, Each,
		) {
			Ok(Value) => Value,

			Err(Why) => {
				Blocker = Some(Why);

				break;
			},
		};

		Edits.push((
			EachSpan.start as usize,
			EachSpan.start as usize,
			"async ".to_string(),
		));

		if let Some((Start, End, Text)) = EachWrap {
			Edits.push((Start, End, Text));
		}

		match SymbolOption {
			None => {
				match matches!(
					Nodes.parent_kind(Each),
					AstKind::ExportDefaultDeclaration(_)
				) {
					true => PushExport(&mut Exports, "default"),

					false => {},
				}
			},

			Some(Symbol) => {
				for (SymbolID, Name) in &Exported {
					match *SymbolID == Symbol {
						true => PushExport(&mut Exports, Name),

						false => {},
					}
				}

				for ReferenceID in Scoping.get_resolved_reference_ids(Symbol) {
					if Blocker.is_some() {
						break;
					}

					let Reference = Scoping.get_reference(*ReferenceID);

					let RefSpan = Semantic.reference_span(Reference);

					match CheckRead(
						Source,
						Nodes,
						Reference.is_type() || Reference.flags().is_value_as_type(),
						Reference.is_write(),
						Reference.is_read(),
						Reference.node_id(),
						RefSpan,
					) {
						Ok(ExportBoundary) => {
							match ExportBoundary {
								true => continue,

								false => {},
							}
						},

						Err(Why) => {
							Blocker = Some(Why);

							break;
						},
					}

					let Some((CallID, CallSpan)) =
						crate::Stage::TypeScript::Support::Import::Await::Caller(
							Nodes,
							Reference.node_id(),
							RefSpan,
						)
					else {
						Blocker = Some(format!(
							"promoted function has a non-call reference at {}",
							crate::Stage::TypeScript::Support::Import::Identity::At(
								Source,
								RefSpan.start as usize,
							)
						));

						break;
					};

					match AwaitEdit(Source, Nodes, CallID, CallSpan) {
						Some(Edit) => Edits.push(Edit),

						None => {
							Blocker = Some(format!(
								"promoted call at {} cannot be read for rewriting",
								crate::Stage::TypeScript::Support::Import::Identity::At(
									Source,
									CallSpan.start as usize,
								)
							));

							break;
						},
					}

					let Some(Caller) = crate::Stage::TypeScript::Support::Import::Enclosing::Fn(
						Nodes,
						Reference.node_id(),
						RefSpan,
					) else {
						Blocker = Some(format!(
							"promoted function call at {} is outside a promotable function body (top level, method, accessor, constructor or class field)",
							crate::Stage::TypeScript::Support::Import::Identity::At(
								Source,
								RefSpan.start as usize,
							)
						));

						break;
					};

					if let Err(Why) =
						EnsurePending(&mut Pending, Nodes, Source, Caller.NodeID)
					{
						Blocker = Some(Why);

						break;
					}
				}
			},
		}
	}

	PromotionResult { Edits, Exports, Blocker }
}

/// Whether a reference is a readable value reference, `Ok(true)` when it is an
/// export name boundary and `Err(reason)` when it cannot be awaited.
fn CheckRead(
	Source: &str,

	Nodes: &AstNodes<'_>,

	IsType: bool,

	IsWrite: bool,

	IsRead: bool,

	RefNodeID: NodeId,

	RefSpan: Span,
) -> Result<bool, String> {
	if IsType {
		return Err(format!(
			"promoted function is referenced in a type position at {}",
			crate::Stage::TypeScript::Support::Import::Identity::At(
				Source,
				RefSpan.start as usize,
			)
		));
	}

	if IsWrite || !IsRead {
		return Err(format!(
			"promoted function is written at {}",
			crate::Stage::TypeScript::Support::Import::Identity::At(
				Source,
				RefSpan.start as usize,
			)
		));
	}

	match crate::Stage::TypeScript::Support::Binding::Exported::Fn(
		Nodes, RefNodeID,
	) {
		true => Ok(true),

		false => Ok(false),
	}
}

/// The `await` edit replacing one call expression.
fn AwaitEdit(
	Source: &str,

	Nodes: &AstNodes<'_>,

	CallID: NodeId,

	CallSpan: Span,
) -> Option<(usize, usize, String)> {
	let Start = CallSpan.start as usize;

	let End = CallSpan.end as usize;

	let Text = Source.get(Start..End)?;

	let Replacement = match crate::Stage::TypeScript::Support::Import::Await::NeedsParens(
		Nodes, CallID, CallSpan,
	) {
		true => format!("(await {Text})"),

		false => format!("await {Text}"),
	};

	Some((Start, End, Replacement))
}

/// Record one function to promote unless it is already `async`.
fn EnsurePending(
	Pending: &mut Vec<PendingFunction>,

	Nodes: &AstNodes<'_>,

	Source: &str,

	NodeID: NodeId,
) -> Result<(), String> {
	match Pending.iter().any(|Item| Item.NodeID == NodeID) {
		true => return Ok(()),

		false => {},
	}

	let (AlreadyAsync, Span, ReturnType) = match Nodes.kind(NodeID) {
		AstKind::ArrowFunctionExpression(Arrow) => {
			(Arrow.r#async, Arrow.span, Arrow.return_type.as_deref())
		},

		AstKind::Function(Func) => {
			(Func.r#async, Func.span, Func.return_type.as_deref())
		},

		_ => {
			return Err(format!(
				"promotion target at {} is not a function",
				crate::Stage::TypeScript::Support::Import::Identity::At(
					Source,
					Nodes.kind(NodeID).span().start as usize,
				)
			));
		},
	};

	match AlreadyAsync {
		true => return Ok(()),

		false => {},
	}

	let ReturnWrap =
		crate::Stage::TypeScript::Support::Import::Async::ReturnWrap(
			Source, ReturnType,
		);

	Pending.push(PendingFunction { NodeID, Span, ReturnWrap });

	Ok(())
}

/// Add one exported name once.
fn PushExport(Exports: &mut Vec<String>, Name: &str) {
	match Exports.iter().any(|Each| Each.as_str() == Name) {
		true => {},

		false => Exports.push(Name.to_string()),
	}
}

/// Local symbol to exported name pairs for one module.
fn ExportedNames(
	Program: &Program<'_>,

	Scoping: &Syntactic::TypeScript::Oxc::Semantic::Scoping,
) -> Vec<(SymbolId, String)> {
	let mut Names: Vec<(SymbolId, String)> = Vec::new();

	for Each in &Program.body {
		match Each {
			Statement::ExportDeclaration(Decl) => {
				match &Decl.declaration {
					Declaration::FunctionDeclaration(Func) => {
						if let Some(Id) = &Func.id {
							if let Some(Symbol) = Id.symbol_id.get() {
								PushSymbol(&mut Names, Symbol, Id.name.as_str());
							}
						}
					},

					Declaration::VariableDeclaration(Var) => {
						for Declarator in &Var.declarations {
							if let BindingPattern::BindingIdentifier(Id) =
								&Declarator.id
							{
								if let Some(Symbol) = Id.symbol_id.get() {
									PushSymbol(&mut Names, Symbol, Id.name.as_str());
								}
							}
						}
					},

					_ => {},
				}
			},

			Statement::ExportDefaultDeclaration(Export) => {
				match &Export.declaration {
					ExportDefaultDeclarationKind::FunctionDeclaration(Func) => {
						if let Some(Id) = &Func.id {
							if let Some(Symbol) = Id.symbol_id.get() {
								PushSymbol(&mut Names, Symbol, "default");
							}
						}
					},

					_ => {
						if let Some(Expression::Identifier(Id)) =
							Export.declaration.as_expression()
						{
							if let Some(ReferenceID) = Id.reference_id.get()
							{
								if let Some(Symbol) = Scoping
									.get_reference(ReferenceID)
									.symbol_id()
								{
									PushSymbol(&mut Names, Symbol, "default");
								}
							}
						}
					},
				}
			},

			Statement::ExportNamedDeclaration(Named) => {
				if Named.export_kind.is_type() {
					continue;
				}

				for Specifier in &Named.specifiers {
					if Specifier.export_kind.is_type() {
						continue;
					}

					let Some(Exported) = ModuleName(&Specifier.exported)
					else {
						continue;
					};

					let Symbol = match &Specifier.local {
						ModuleExportName::IdentifierReference(Id) => {
							Id.reference_id.get().and_then(|ReferenceID| {
								Scoping
									.get_reference(ReferenceID)
									.symbol_id()
							})
						},

						_ => None,
					};

					if let Some(Symbol) = Symbol {
						PushSymbol(&mut Names, Symbol, &Exported);
					}
				}
			},

			_ => {},
		}
	}

	Names
}

/// Add one local symbol export name once.
fn PushSymbol(
	Names: &mut Vec<(SymbolId, String)>,

	Symbol: SymbolId,

	Name: &str,
) {
	match Names.iter().any(|(SymbolID, Each)| {
		*SymbolID == Symbol && Each == Name
	}) {
		true => {},

		false => Names.push((Symbol, Name.to_string())),
	}
}

/// The text name of one module export name.
fn ModuleName(Name: &ModuleExportName<'_>) -> Option<String> {
	match Name {
		ModuleExportName::IdentifierName(Id) => {
			Some(Id.name.as_str().to_string())
		},

		ModuleExportName::IdentifierReference(Id) => {
			Some(Id.name.as_str().to_string())
		},

		ModuleExportName::StringLiteral(Text) => {
			Some(Text.value.as_str().unwrap_or("").to_string())
		},
	}
}

use Syntactic::TypeScript::Oxc::{
	Ast::{
		AstKind,
		ast::{
			BindingPattern, Declaration, ExportDefaultDeclarationKind,
			Expression, ModuleExportName, Program, Statement,
		},
	},
	GetSpan,
	Semantic::{AstNodes, NodeId, Semantic, SymbolId},
	Span,
};