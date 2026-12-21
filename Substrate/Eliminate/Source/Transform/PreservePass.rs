//! # Eliminate::Transform::PreservePass: one binding, one byte edit
//!
//! ## Contract
//!
//! - `Fn(Working:&str, Options:&Options::Struct) ->
//!   Result::Type<Option<String>>`: parse the working text, walk every block
//!   innermost first, inline the first eligible binding whose read and
//!   declaration can be located by span, and return the text after the two
//!   edits; when no block yields a binding, inline a private top-level `const`
//!   whose name occurs once in the file; `Ok(None)` when nothing was eligible.
//! - `MUST` edit only the read (replaced by the initialiser's source text,
//!   wrapped or prefixed as `Find` requires) and the declaration (removed)
//!   (mechanism: two `Edit::Struct` values applied by `Edit::Fn`).
//! - `MUST` carry a type annotation into the replacement as a typed block `{
//!   let Eliminated: <Type> = <Init>; Eliminated }`, so generic inference at
//!   the use site still resolves (mechanism: `Candidate::Struct::Type` match).
//! - `MUST` refuse an impure initialiser in a borrowing position (mechanism:
//!   `match` on `Found.Borrow && !Safe::Pure`).
//! - Refuses a parse failure as `Error::Enum::Parse` with an empty `Path`, and
//!   a drifted range through `Edit::Fn`'s `None` (mechanism: `Result`,
//!   `Option`).
//!
//! ## Limits
//!
//! - Applies one binding per call; offsets are recomputed by the caller's
//!   re-parse before the next binding.
//! - Does not stamp the file path into a parse error; the caller does.
//! - Does not batch edits, so a second binding in the same block waits for the
//!   next pass.

use syn::visit::{self, Visit};

use crate::{Error, Options, Result};
use super::{Edit, Eligible, Find, Span};

/// Inline the first eligible binding in the source, or report none.
///
/// # Errors
///
/// Returns `Error::Enum::Parse` with an empty `Path` when `Working` does not
/// parse.
pub fn Fn(
	Working:&str,

	Options:&Options::Struct,
) -> Result::Type<Option<String>> {
	let AST:syn::File = syn::parse_str(Working).map_err(|Cause| {
		Error::Enum::Parse { Path:String::new(), Source:Cause }
	})?;

	let mut Search = Struct { Found:None, Options, Working };

	Search.visit_file(&AST);

	match Search.Found {
		Some(Next) => return Ok(Some(Next)),

		None => {},
	}

	Ok(Top(Working, Options, &AST))
}

/// Inline a private top-level `const` used once in the file, or report none.
///
/// The count is over identifier tokens in the whole source: a macro token
/// stream, a type position or a pattern mention counts too, so a const used
/// anywhere but a single expression path is refused.
fn Top(
	Working:&str,

	Options:&Options::Struct,

	AST:&syn::File,
) -> Option<String> {
	for Item in &AST.items {
		let syn::Item::Const(Const) = Item else {
			continue;
		};

		match &Const.vis {
			syn::Visibility::Inherited => {},

			_ => continue,
		}

		match !Options.InlineComments && !Const.attrs.is_empty() {
			true => continue,

			false => {},
		}

		match !Const.generics.params.is_empty() {
			true => continue,

			false => {},
		}

		let Name = Const.ident.to_string();

		match Name == "Eliminated" {
			true => continue,

			false => {},
		}

		match Occurrences(Working, &Name) {
			1 => {},

			_ => continue,
		}

		match super::Safe::Fn(&Const.expr, Options.MaxSize) {
			true => {},

			false => continue,
		}

		let Some((ItemStart, _)) = Span::Tokens(Const, Working) else {
			continue;
		};

		let Leading = Leading(Working, ItemStart);

		match Leading {
			Some(_) => {
				match Options.InlineComments {
					true => {},

					false => continue,
				}
			},

			None => {},
		}

		let mut Locator = Locator { Name:&Name, Init:&Const.expr, Found:None };

		Locator.visit_file(AST);

		let Some(Found) = Locator.Found else { continue };

		match Splice(
			Working,
			Const,
			&Name,
			&Found,
			Leading,
			Options.InlineComments,
		) {
			Some(Next) => return Some(Next),

			None => continue,
		}
	}

	None
}

/// How many identifier tokens named `Name` the source holds besides the
/// declaration's own identifier.
pub(super) fn Occurrences(Source:&str, Name:&str) -> usize {
	let Ok(Tokens) = Source.parse::<proc_macro2::TokenStream>() else {
		return usize::MAX;
	};

	fn Walk(Stream:proc_macro2::TokenStream, Name:&str, Count:&mut usize) {
		for Tree in Stream {
			match Tree {
				proc_macro2::TokenTree::Ident(Id) => {
					match Id.to_string() == Name {
						true => *Count += 1,

						false => {},
					}
				},

				proc_macro2::TokenTree::Group(Group) => {
					Walk(Group.stream(), Name, Count)
				},

				_ => {},
			}
		}
	}

	let mut Count = 0usize;

	Walk(Tokens, Name, &mut Count);

	Count.saturating_sub(1)
}

/// The visitor that finds the one statement read of the const.
struct Locator<'a> {
	/// The const's name.
	Name:&'a str,

	/// The const's expression.
	Init:&'a syn::Expr,

	/// The located read, once found.
	Found:Option<Find::Struct>,
}

impl<'a, 'ast> Visit<'ast> for Locator<'a> {
	fn visit_block(&mut self, Block:&'ast syn::Block) {
		for Stmt in &Block.stmts {
			match self.Found {
				Some(_) => return,

				None => {},
			}

			if let Some(Found) = Find::Fn(Stmt, self.Name, self.Init) {
				self.Found = Some(Found);
			}
		}

		visit::visit_block(self, Block);
	}
}

/// Build and apply the two edits for the located read and the const item.
fn Splice(
	Working:&str,

	Const:&syn::ItemConst,

	Name:&str,

	Found:&Find::Struct,

	Leading:Option<(usize, usize)>,

	InlineComments:bool,
) -> Option<String> {
	let (UseStart, UseEnd) = Span::Fn(Found.Span, Working)?;

	let (InitStart, InitEnd) = Span::Tokens(&Const.expr, Working)?;

	let InitText = Working.get(InitStart..InitEnd)?;

	let (TypeStart, TypeEnd) = Span::Tokens(&Const.ty, Working)?;

	let TypeText = Working.get(TypeStart..TypeEnd)?;

	let Core =
		format!("{{ let Eliminated: {TypeText} = {InitText}; Eliminated }}");

	let Replacement = match Found.Literal {
		true => {
			let Literal = Working.get(UseStart..UseEnd)?.to_string();

			Literal
				.replace(&format!("{{{Name}}}"), &format!("{{{InitText}}}"))
				.replace(&format!("{{{Name}:"), &format!("{{{InitText}:"))
		},

		false => {
			match Found.Shorthand {
				true => format!("{Name}: {Core}"),

				false => Core,
			}
		},
	};

	let UseEdit = Edit::Struct {
		End:UseEnd,

		Expected:Working.get(UseStart..UseEnd)?.to_string(),

		Replacement,

		Start:UseStart,
	};

	let (ItemStart, ItemEnd) = Span::Tokens(Const, Working)?;

	let (DeleteStart, DeleteEnd) = Span::Delete(ItemStart, ItemEnd, Working);

	// A comment inside the declaration outside the carried expression would
	// be deleted with the item.
	let Head = Working.get(ItemStart..InitStart).unwrap_or("");

	let Tail = Working.get(InitEnd..ItemEnd).unwrap_or("");

	match !InlineComments
		&& (Head.contains("//")
			|| Head.contains("/*")
			|| Tail.contains("//")
			|| Tail.contains("/*"))
	{
		true => return None,

		false => {},
	}

	let LetEdit = Edit::Struct {
		End:DeleteEnd,

		Expected:Working.get(DeleteStart..DeleteEnd)?.to_string(),

		Replacement:String::new(),

		Start:DeleteStart,
	};

	let mut Edits = vec![UseEdit, LetEdit];

	if let Some((BlockStart, BlockEnd)) = Leading {
		match InlineComments {
			true => {
				let CommentText =
					Working.get(BlockStart..BlockEnd)?.to_string();

				let UseLine = Working
					.get(..UseStart)?
					.rfind('\n')
					.map(|Index| Index + 1)
					.unwrap_or(0);

				Edits.push(Edit::Struct {
					Start:BlockStart,

					End:BlockEnd,

					Expected:CommentText.clone(),

					Replacement:String::new(),
				});

				Edits.push(Edit::Struct {
					Start:UseLine,

					End:UseLine,

					Expected:String::new(),

					Replacement:CommentText,
				});
			},

			false => {},
		}
	}

	Edit::Fn(Working, &Edits)
}

/// The visitor that stops at the first block with a usable binding.
struct Struct<'a> {
	/// The options the eligibility decision reads.
	Options:&'a Options::Struct,

	/// The source text the byte spans are resolved against.
	Working:&'a str,

	/// The text after the first usable binding, once one is found.
	Found:Option<String>,
}

impl<'a, 'ast> Visit<'ast> for Struct<'a> {
	fn visit_block(&mut self, Block:&'ast syn::Block) {
		match self.Found {
			Some(_) => return,

			None => {},
		}

		// Bottom-up: an inner binding is inlined before the outer binding
		// whose initialiser contains it, so a read inside the inner block
		// is rewritten while the block is still parsed as Rust.
		visit::visit_block(self, Block);

		match self.Found {
			Some(_) => return,

			None => {},
		}

		let Candidates = Eligible::Fn(Block, self.Options);

		for Each in &Candidates {
			match self.Try(Block, Each) {
				Some(Next) => {
					self.Found = Some(Next);

					return;
				},

				None => {},
			}
		}
	}
}

impl<'a> Struct<'a> {
	/// Build and apply the two edits for one eligible binding, or refuse it.
	fn Try(&self, Block:&syn::Block, Each:&Eligible::Struct) -> Option<String> {
		let UseStmt =
			Block.stmts.get(Each.Candidate.StmtIndex + 1 + Each.Site)?;

		let Found = Find::Fn(
			UseStmt,
			&Each.Candidate.Identifier,
			&Each.Candidate.Initializer,
		)?;

		let LetStmt = Block.stmts.get(Each.Candidate.StmtIndex)?;

		let (LetStart, LetEnd) = Span::Tokens(LetStmt, self.Working)?;

		// A comment block on the lines directly above the binding belongs to
		// it: without `InlineComments` the binding is kept, with it the block
		// is carried to the use site below.
		let Leading = Leading(self.Working, LetStart);

		match Leading {
			Some(_) => {
				match self.Options.InlineComments {
					true => {},

					false => return None,
				}
			},

			None => {},
		}

		let (UseStart, UseEnd) = Span::Fn(Found.Span, self.Working)?;

		let (InitStart, InitEnd) =
			Span::Tokens(&Each.Candidate.Initializer, self.Working)?;

		// A comment inside the declaration outside the carried initialiser
		// would be deleted with the line: keep the binding unless the caller
		// opted into dropping comments.
		let Head = self.Working.get(LetStart..InitStart).unwrap_or("");

		let Tail = self.Working.get(InitEnd..LetEnd).unwrap_or("");

		match !self.Options.InlineComments
			&& (Head.contains("//")
				|| Head.contains("/*")
				|| Tail.contains("//")
				|| Tail.contains("/*"))
		{
			true => return None,

			false => {},
		}

		let InitText = self.Working.get(InitStart..InitEnd)?;

		let Replacement = match Found.Literal {
			true => {
				let Literal = self.Working.get(UseStart..UseEnd)?.to_string();

				Literal
					.replace(
						&format!("{{{}}}", Each.Candidate.Identifier),
						&format!("{{{InitText}}}"),
					)
					.replace(
						&format!("{{{}:", Each.Candidate.Identifier),
						&format!("{{{InitText}:"),
					)
			},

			false => {
				// A typed binding keeps its annotation in a typed block so
				// inference at the use site resolves the same way.
				let Core = match &Each.Candidate.Type {
					Some(Type) => {
						let (TypeStart, TypeEnd) =
							Span::Tokens(Type, self.Working)?;

						let TypeText = self.Working.get(TypeStart..TypeEnd)?;

						format!(
							"{{ let Eliminated: {TypeText} = {InitText}; \
							 Eliminated }}"
						)
					},

					None => {
						match Found.Wrap {
							true => format!("({InitText})"),

							false => InitText.to_string(),
						}
					},
				};

				match Found.Shorthand {
					true => {
						format!("{}: {}", Each.Candidate.Identifier, Core)
					},

					false => Core,
				}
			},
		};

		let UseEdit = Edit::Struct {
			End:UseEnd,

			Expected:self.Working.get(UseStart..UseEnd)?.to_string(),

			Replacement,

			Start:UseStart,
		};

		let (DeleteStart, DeleteEnd) =
			Span::Delete(LetStart, LetEnd, self.Working);

		let LetEdit = Edit::Struct {
			End:DeleteEnd,

			Expected:self.Working.get(DeleteStart..DeleteEnd)?.to_string(),

			Replacement:String::new(),

			Start:DeleteStart,
		};

		let mut Edits = vec![UseEdit, LetEdit];

		if let Some((BlockStart, BlockEnd)) = Leading {
			match self.Options.InlineComments {
				true => {
					let CommentText =
						self.Working.get(BlockStart..BlockEnd)?.to_string();

					let UseLine = self
						.Working
						.get(..UseStart)?
						.rfind('\n')
						.map(|Index| Index + 1)
						.unwrap_or(0);

					Edits.push(Edit::Struct {
						Start:BlockStart,

						End:BlockEnd,

						Expected:CommentText.clone(),

						Replacement:String::new(),
					});

					Edits.push(Edit::Struct {
						Start:UseLine,

						End:UseLine,

						Expected:String::new(),

						Replacement:CommentText,
					});
				},

				false => {},
			}
		}

		Edit::Fn(self.Working, &Edits)
	}
}

/// The byte range of the contiguous comment lines directly above `Start`,
/// when the line directly above is a comment; `None` otherwise.
fn Leading(Source:&str, Start:usize) -> Option<(usize, usize)> {
	let Head = Source.get(..Start)?;

	let LineStart = Head.rfind('\n').map(|Index| Index + 1).unwrap_or(0);

	let mut BlockStart = LineStart;

	let mut Cursor = LineStart;

	let mut Found = false;

	while Cursor > 0 {
		let PrevEnd = Cursor - 1;

		let PrevStart = Head
			.get(..PrevEnd)?
			.rfind('\n')
			.map(|Index| Index + 1)
			.unwrap_or(0);

		let Line = Source.get(PrevStart..PrevEnd)?;

		let Trimmed = Line.trim();

		match Trimmed.is_empty() {
			true => break,

			false => {},
		}

		match Trimmed.starts_with("//")
			|| Trimmed.starts_with("/*")
			|| Trimmed.starts_with('*')
			|| Trimmed.ends_with("*/")
		{
			true => {
				Found = true;

				BlockStart = PrevStart;

				Cursor = PrevStart;
			},

			false => break,
		}
	}

	match Found {
		true => Some((BlockStart, LineStart)),

		false => None,
	}
}
