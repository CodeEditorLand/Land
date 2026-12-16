//! # Factory::Expand: authored source to ordinary Rust
//!
//! ## What this is
//!
//! Parses one authored Rust file with the rowan-based `syntax` crate, replaces
//! every lexeme macro call (`T!`, `V!`, `M!`, ...) with the ordinary Rust
//! expression its lexicon expands to - including calls nested inside another
//! macro's token tree - removes the now-unused lexeme imports and `L!`
//! declaration blocks, and splices the edits back into the original text byte
//! for byte.
//!
//! ## Why it exists
//!
//! A proc macro is opaque to `syn`, `Eliminate`, and rust-analyzer's semantic
//! analysis. Emitting ordinary `.rs` ahead of Cargo gives the generated file
//! full type hints, hover, go-to-definition and diagnostics, while the
//! authored file keeps the compact lexeme form.
//!
//! ## What it refuses
//!
//! - A syntax error in the authored file: returned with the path.
//! - An unknown shape or atom, wrong arity, or malformed pipe: returned with
//!   the path and the lexicon's message.
//! - A lexeme call left after the pass: named with the path.

use std::collections::{BTreeMap, BTreeSet};

use rowan::TextRange;
use syntax::{
	Edition,
	NodeOrToken,
	SourceFile,
	SyntaxKind,
	SyntaxNode,
	SyntaxToken,
	ast::{AstNode, MacroCall, Use},
};
use Lexicon::Piece::Piece;
use Lexicon::Table::Table;

use crate::Global;

use crate::Provider::{Empty, Provider};

/// Expand one authored file into ordinary Rust source.
pub fn Fn(Source:&str, Local:&[Table], Path:&str) -> Result<String, String> {
	With(Source, Local, Path, &Empty)
}

/// Expand one authored file with a build-time provider for `Bind` values.
pub fn With(
	Source:&str,
	Local:&[Table],
	Path:&str,
	Provider:&dyn Provider,
) -> Result<String, String> {
	let Global_Table = Global::Fn();

	let mut Local_Map:BTreeMap<String, &Table> = BTreeMap::new();

	for Each in Local {
		let Name = match &Each.Name {
			Some(Each) => Each.clone(),

			None => String::from("T"),
		};

		Local_Map.insert(Name, Each);
	}

	let mut Names:BTreeSet<String> = Local_Map.keys().cloned().collect();

	Names.insert(String::from("T"));

	let mut Working = Source.to_string();

	let mut Local_File = false;

	for _ in 0..16 {
		let Parsed = SourceFile::parse(&Working, Edition::Edition2024);

		if let Some(First) = Parsed.errors().first() {
			return Err(format!("{Path}: syntax error: {First:?}"));
		}

		let Tree = Parsed.tree();

		let mut Edits:Vec<(usize, usize, String)> = Vec::new();

		for Node in Tree.syntax().descendants() {
			if Node.kind() != SyntaxKind::MACRO_CALL {
				continue;
			}

			let Some(Call) = MacroCall::cast(Node.clone()) else {
				continue;
			};

			let Path_Text = match Call.path() {
				Some(Each) => Each.syntax().text().to_string(),

				None => continue,
			};

			let Last = Path_Text.rsplit("::").next().unwrap_or("");

			if Last == "L" {
				Local_File = true;

				let (Start, End) = Line_Range(&Node, &Working);

				Edits.push((Start, End, String::new()));

				continue;
			}

			let Table = if Last == "T"
				&& (Path_Text == "T" || Path_Text.ends_with("Factory::T"))
			{
				Some(&Global_Table)
			} else {
				Local_Map.get(Last).copied()
			};

			let Some(Table) = Table else {
				continue;
			};

			let Some(Token_Tree) = Call.token_tree() else {
				return Err(format!(
					"{Path}: lexeme `{Last}!` has no token tree"
				));
			};

			let Some(Group) = Lexicon::Piece::From_Node(Token_Tree.syntax())
			else {
				return Err(format!(
					"{Path}: lexeme `{Last}!` token tree is unreadable"
				));
			};

			let Pieces = Expand_Pieces(Table, &Group.Pieces, Provider).map_err(|Why| {
				format!("{Path}: {Last}! at {:?}: {Why}", Node.text_range())
			})?;

			let Replacement = Lexicon::Render::Text(&Pieces);

			let Range = Node.text_range();

			Edits.push((
				usize::from(Range.start()),
				usize::from(Range.end()),
				Replacement,
			));
		}

		// Lexeme calls nested inside another macro's token tree are tokens,
		// not AST nodes; scan token trees whose enclosing macro is not one we
		// already replaced as a whole.
		for Node in Tree.syntax().descendants() {
			if Node.kind() != SyntaxKind::TOKEN_TREE {
				continue;
			}

			// One top token tree per macro call: the recursive scan below
			// covers nested groups, so a nested TOKEN_TREE is not scanned
			// twice.
			if matches!(
				Node.parent().map(|Each| Each.kind()),
				Some(SyntaxKind::TOKEN_TREE)
			) {
				continue;
			}

			let Ancestor_Lexeme = Node.ancestors().any(|Each| {
				match Each.kind() == SyntaxKind::MACRO_CALL {
					true => {
						match MacroCall::cast(Each) {
							Some(Call) => {
								match Call.path() {
									Some(Path) => {
										let Text =
											Path.syntax().text().to_string();

										let Last = Text
											.rsplit("::")
											.next()
											.unwrap_or("");

										Last == "L"
											|| (Last == "T"
												&& (Text == "T"
													|| Text.ends_with(
														"Factory::T",
													)))
											|| Local_Map.contains_key(Last)
									},

									None => false,
								}
							},

							None => false,
						}
					},

					false => false,
				}
			});

			if Ancestor_Lexeme {
				continue;
			}

			Token_Edits(&Node, &Local_Map, &Global_Table, Path, Provider, &mut Edits)?;
		}

		match Edits.is_empty() {
			true => break,

			false => {
				Working = Apply(&Working, Edits)?;
			},
		}
	}

	let Check = SourceFile::parse(&Working, Edition::Edition2024);

	if let Some(First) = Check.errors().first() {
		return Err(format!(
			"{Path}: expanded source has a syntax error: {First:?}"
		));
	}

	let Tree = Check.tree();

	let Local_Set:BTreeSet<String> = Local_Map.keys().cloned().collect();

	let mut Prune:Vec<(usize, usize, String)> = Vec::new();

	for Node in Tree.syntax().descendants() {
		if Node.kind() != SyntaxKind::USE {
			continue;
		}

		let Some(Item) = Use::cast(Node.clone()) else {
			continue;
		};

		Prune_Use(&Item, &Node, &Working, &Local_Set, Local_File, &mut Prune);
	}

	let Output = match Prune.is_empty() {
		true => Working,

		false => Apply(&Working, Prune)?,
	};

	let Final = SourceFile::parse(&Output, Edition::Edition2024);

	if let Some(First) = Final.errors().first() {
		return Err(format!(
			"{Path}: expanded source has a syntax error: {First:?}"
		));
	}

	if Has_Remaining(Final.tree().syntax(), &Names, &Local_Map) {
		return Err(format!("{Path}: a lexeme call remains after expansion"));
	}

	Ok(Output)
}

/// Expand one lexeme call, resolving a whole-call `Bind("key")` through the
/// provider first.
fn Expand_Pieces(
	Table:&Table,
	Pieces:&[Piece],
	Provider:&dyn Provider,
) -> Result<Vec<Piece>, String> {
	if let Some(Key) = Bind_Key(Pieces)? {
		return match Provider.Resolve(&Key)? {
			Some(Value) => Ok(Value),

			None => Err(format!(
				"no provider value for `Bind(\"{Key}\")`"
			)),
		};
	}

	Table.Expand(Pieces)
}

/// Extract the key from a whole-call `Bind("key")`, if that is the call.
fn Bind_Key(Pieces:&[Piece]) -> Result<Option<String>, String> {
	let Significant:Vec<&Piece> = Pieces
		.iter()
		.filter(|Each| {
			match Each {
				Piece::Leaf(Leaf) => !Leaf.Trivia(),

				Piece::Group(_) => true,
			}
		})
		.collect();

	let Name = match Significant.first() {
		Some(Piece::Leaf(Leaf)) if Leaf.Is_Ident() => Leaf.Text.as_str(),

		_ => return Ok(None),
	};

	if Name != "Bind" {
		return Ok(None);
	}

	let Group = match Significant.get(1) {
		Some(Piece::Group(Group))
			if matches!(Group.Delimiter, Lexicon::Piece::Delimiter::Parenthesis) =>
		{
			Group
		},

		_ => {
			return Err(String::from(
				"`Bind` expects one parenthesised string key",
			));
		},
	};

	let Inner:Vec<&Piece> = Group
		.Pieces
		.iter()
		.filter(|Each| {
			match Each {
				Piece::Leaf(Leaf) => !Leaf.Trivia(),

				Piece::Group(_) => true,
			}
		})
		.collect();

	let Text = match Inner.as_slice() {
		[Piece::Leaf(Leaf)] if Leaf.Is_Literal() => Leaf.Text.as_str(),

		_ => {
			return Err(String::from(
				"`Bind` expects one string literal key",
			));
		},
	};

	let Key = Text
		.strip_prefix('"')
		.and_then(|Each| Each.strip_suffix('"'))
		.ok_or_else(|| String::from("`Bind` expects a string literal key"))?;

	Ok(Some(Key.to_string()))
}

/// Expand lexeme calls found as `Name ! ( ... )` tokens inside one token tree.
fn Token_Edits(
	Node:&SyntaxNode,

	Local:&BTreeMap<String, &Table>,

	Global:&Table,

	Path:&str,

	Provider:&dyn Provider,

	Edits:&mut Vec<(usize, usize, String)>,
) -> Result<(), String> {
	let Children:Vec<_> = Node.children_with_tokens().collect();

	let mut Index = 0usize;

	while Index < Children.len() {
		match &Children[Index] {
			NodeOrToken::Node(Inner)
				if Inner.kind() == SyntaxKind::TOKEN_TREE =>
			{
				Token_Edits(Inner, Local, Global, Path, Provider, Edits)?;

				Index += 1;
			},

			NodeOrToken::Token(Token) if Token.kind() == SyntaxKind::IDENT => {
				let Name = Token.text().to_string();

				let Is_Lexeme = Name == "T" || Local.contains_key(&Name);

				if Is_Lexeme {
					let Bang = Next_Non_Trivia(&Children, Index + 1);

					let Bang_Ok = match Bang {
						Some(Found) => {
							match &Children[Found] {
								NodeOrToken::Token(Each) => {
									Each.kind() == SyntaxKind::BANG
								},

								_ => false,
							}
						},

						None => false,
					};

					if Bang_Ok {
						let Group_Index =
							Next_Non_Trivia(&Children, Bang.unwrap() + 1);

						if let Some(Found) = Group_Index {
							if let NodeOrToken::Node(Tree) = &Children[Found] {
								if Tree.kind() == SyntaxKind::TOKEN_TREE {
									let Table = match Name.as_str() {
										"T" => Global,

										_ => Local.get(&Name).copied().unwrap(),
									};

									let Some(Group) =
										Lexicon::Piece::From_Node(Tree)
									else {
										return Err(format!(
											"{Path}: lexeme `{Name}!` token \
											 tree is unreadable"
										));
									};

									let Pieces = Expand_Pieces(
										Table,
										&Group.Pieces,
										Provider,
									)
									.map_err(|Why| {
										format!(
											"{Path}: {Name}! at {:?}: \
											 {Why}",
											Token.text_range()
										)
									})?;

									let Replacement =
										Lexicon::Render::Text(&Pieces);

									let Start =
										usize::from(Token.text_range().start());

									let End =
										usize::from(Tree.text_range().end());

									Edits.push((Start, End, Replacement));

									Index = Found + 1;

									continue;
								}
							}
						}
					}
				}

				Index += 1;
			},

			_ => Index += 1,
		}
	}

	Ok(())
}

/// The index of the next non-trivia child after `Start`.
fn Next_Non_Trivia(
	Children:&[NodeOrToken<SyntaxNode, SyntaxToken>],

	Start:usize,
) -> Option<usize> {
	let mut Index = Start;

	while Index < Children.len() {
		match &Children[Index] {
			NodeOrToken::Token(Token) if Token.kind().is_trivia() => {
				Index += 1;
			},

			_ => return Some(Index),
		}
	}

	None
}

/// Whether a lexeme macro call remains anywhere in the tree, including
/// inside another macro's token tree.
fn Has_Remaining(
	Node:&SyntaxNode,

	Names:&BTreeSet<String>,

	Local:&BTreeMap<String, &Table>,
) -> bool {
	let _ = Local;

	if Node.kind() == SyntaxKind::MACRO_CALL {
		if let Some(Call) = MacroCall::cast(Node.clone()) {
			if let Some(Path) = Call.path() {
				let Text = Path.syntax().text().to_string();

				let Last = Text.rsplit("::").next().unwrap_or("");

				if Last == "L"
					|| (Last == "T"
						&& (Text == "T" || Text.ends_with("Factory::T")))
					|| Names.contains(Last)
				{
					return true;
				}
			}
		}
	}

	if Node.kind() == SyntaxKind::TOKEN_TREE {
		let Children:Vec<_> = Node.children_with_tokens().collect();

		for Index in 0..Children.len() {
			if let NodeOrToken::Token(Token) = &Children[Index] {
				if Token.kind() == SyntaxKind::IDENT {
					let Name = Token.text().to_string();

					let Is_Lexeme = Name == "T" || Names.contains(&Name);

					if Is_Lexeme {
						if let Some(Bang) =
							Next_Non_Trivia(&Children, Index + 1)
						{
							let Bang_Ok = match &Children[Bang] {
								NodeOrToken::Token(Each) => {
									Each.kind() == SyntaxKind::BANG
								},

								_ => false,
							};

							if Bang_Ok {
								if let Some(Found) =
									Next_Non_Trivia(&Children, Bang + 1)
								{
									if let NodeOrToken::Node(Tree) =
										&Children[Found]
									{
										if Tree.kind() == SyntaxKind::TOKEN_TREE
										{
											return true;
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}

	for Child in Node.children() {
		if Has_Remaining(&Child, Names, Local) {
			return true;
		}
	}

	false
}

/// Remove one lexeme import, whole item or one entry of a braced list.
fn Prune_Use(
	Item:&Use,

	Node:&SyntaxNode,

	Source:&str,

	Local:&BTreeSet<String>,

	Local_File:bool,

	Edits:&mut Vec<(usize, usize, String)>,
) {
	let Some(Tree) = Item.use_tree() else {
		return;
	};

	if let Some(List) = Tree.use_tree_list() {
		for Child in List.use_trees() {
			let Some(Path) = Child.path() else {
				continue;
			};

			let Text = Path.syntax().text().to_string();

			let Last = Text.rsplit("::").next().unwrap_or("");

			let Offending = Local.contains(Last)
				|| (Last == "T" && Text.starts_with("Factory"))
				|| (Last == "L" && Text.starts_with("Lexicon"));

			if !Offending {
				continue;
			}

			let Range = Child.syntax().text_range();

			let Start = usize::from(Range.start());

			let End = usize::from(Range.end());

			match Next_Comma(Child.syntax()) {
				Some((_, Comma_End)) => {
					Edits.push((Start, Comma_End, String::new()));
				},

				None => {
					match Previous_Comma(Child.syntax()) {
						Some((Comma_Start, _)) => {
							Edits.push((Comma_Start, End, String::new()));
						},

						None => {
							Edits.push((Start, End, String::new()));
						},
					}
				},
			}
		}

		return;
	}

	let Some(Path) = Tree.path() else {
		return;
	};

	let Text = Path.syntax().text().to_string();

	let Last = Text.rsplit("::").next().unwrap_or("");

	let Offending = Local.contains(Last)
		|| (Last == "T" && Text.starts_with("Factory"))
		|| (Last == "L" && Text.starts_with("Lexicon"))
		|| (Local_File && Local.contains(Last));

	if !Offending {
		return;
	}

	let (Start, End) = Line_Range(Node, Source);

	Edits.push((Start, End, String::new()));
}

/// The byte range of the comma token after a node, if one follows it.
fn Next_Comma(Node:&SyntaxNode) -> Option<(usize, usize)> {
	let mut Current = Node.next_sibling_or_token();

	while let Some(Each) = Current {
		match Each {
			NodeOrToken::Token(Token) => {
				match Token.kind() {
					SyntaxKind::COMMA => {
						let Range = Token.text_range();

						return Some((
							usize::from(Range.start()),
							usize::from(Range.end()),
						));
					},

					SyntaxKind::WHITESPACE | SyntaxKind::COMMENT => {
						Current = Token.next_sibling_or_token();
					},

					_ => return None,
				}
			},

			NodeOrToken::Node(_) => return None,
		}
	}

	None
}

/// The byte range of the comma token before a node, if one precedes it.
fn Previous_Comma(Node:&SyntaxNode) -> Option<(usize, usize)> {
	let mut Current = Node.prev_sibling_or_token();

	while let Some(Each) = Current {
		match Each {
			NodeOrToken::Token(Token) => {
				match Token.kind() {
					SyntaxKind::COMMA => {
						let Range = Token.text_range();

						return Some((
							usize::from(Range.start()),
							usize::from(Range.end()),
						));
					},

					SyntaxKind::WHITESPACE | SyntaxKind::COMMENT => {
						Current = Token.prev_sibling_or_token();
					},

					_ => return None,
				}
			},

			NodeOrToken::Node(_) => return None,
		}
	}

	None
}

/// The whole-line byte range of a node when only whitespace shares its
/// lines, otherwise the node's own range.
fn Line_Range(Node:&SyntaxNode, Source:&str) -> (usize, usize) {
	let Range:TextRange = Node.text_range();

	let Start = usize::from(Range.start());

	let End = usize::from(Range.end());

	let Bytes = Source.as_bytes();

	let mut Line_Start = Start;

	while Line_Start > 0 && Bytes[Line_Start - 1] != b'\n' {
		Line_Start -= 1;
	}

	let mut Line_End = End;

	while Line_End < Bytes.len() && Bytes[Line_End] != b'\n' {
		Line_End += 1;
	}

	let Prefix = Source.get(Line_Start..Start).unwrap_or("");

	let Suffix = Source.get(End..Line_End).unwrap_or("");

	let Alone = Prefix.trim().is_empty() && Suffix.trim().is_empty();

	match Alone {
		true => {
			let After = match Line_End < Bytes.len() && Bytes[Line_End] == b'\n'
			{
				true => Line_End + 1,

				false => Line_End,
			};

			(Line_Start, After)
		},

		false => (Start, End),
	}
}

/// Apply sorted non-overlapping edits to the source.
fn Apply(
	Source:&str,

	mut Edits:Vec<(usize, usize, String)>,
) -> Result<String, String> {
	Edits.sort_by_key(|(Start, ..)| *Start);

	let mut Output = String::with_capacity(Source.len());

	let mut Cursor = 0usize;

	for (Start, End, Replacement) in Edits {
		if Start < Cursor || End < Start || End > Source.len() {
			return Err(String::from("overlapping or out-of-range edit"));
		}

		Output.push_str(&Source[Cursor..Start]);

		Output.push_str(&Replacement);

		Cursor = End;
	}

	Output.push_str(&Source[Cursor..]);

	Ok(Output)
}
