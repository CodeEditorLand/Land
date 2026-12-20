//! # Connective::Test::Match_Arms: hand-written arms must not duplicate table
//! rows
//!
//! ## Contract
//!
//! - `Check_Source(<Source>) -> Vec<Duplicate>` MUST tokenise Rust source,
//!   collect string literals from `Lookup!`/`Trigger!`/`Routes!`/`Keyed!`
//!   `Rows: { ... }` blocks, and report every hand-written match arm literal
//!   that repeats a declared row, with its line and the row's line.
//! - A hand-written arm MUST NOT restate a literal declared in a table; the
//!   duplicate is refused by `Match_Arms_Are_Derived` (mechanism: `panic!` with
//!   file, literal and line).
//! - `Hand_Written_Arm_Duplicating_A_Row_Is_Refused` MUST find both `"x"` and
//!   `"y"`; `Declared_Rows_Without_Hand_Written_Arms_Pass` MUST find none.
//! - The walker MUST skip `Target`, `Dependency`, `node_modules`,
//!   `Documentation`, `dist` and `build`, and MUST scan only `Shared/` and
//!   `Element/` under the Land root.
//! - Explicit allowlisted duplicates MUST be reported to stdout and MUST NOT
//!   fail the test.
//!
//! ## Limits
//!
//! - The tokenizer is approximate: it handles line/block comments, raw and byte
//!   strings, chars, identifiers, numbers and punctuation, not full Rust
//!   grammar.
//! - It checks only string-literal match patterns at arm start; guards and
//!   complex patterns are recognised only as far as `At_Arrow` allows.
//! - Files that cannot be read are skipped silently.
//! - The test scans the workspace `Shared/` and `Element/` trees, so its result
//!   depends on sibling sources being present.
//!
//! Because: a key literal belongs in one place per file, so a hand-written arm
//! beside a declared row is drift.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
	Ident,
	Str,
	Punct,
	Other,
}

#[derive(Clone, Debug)]
struct Token {
	Kind:Kind,
	Text:String,
	Line:usize,
}

#[derive(Clone, Debug)]
struct Duplicate {
	File:String,
	Literal:String,
	Line:usize,
	Row_Line:usize,
}

/// One file's checker: rows declared in tables versus hand-written arms.
fn Check_Source(Source:&str) -> Vec<Duplicate> {
	let Tokens = Tokenize(Source);
	let (Rows, Marked) = Collect_Tables(&Tokens);

	let mut Declared:BBTreeMap<String, usize> = BBTreeMap::new();
	for (Literal, Line) in Rows {
		Declared.entry(Literal).or_insert(Line);
	}

	let mut Duplicates = Vec::new();
	for (Literal, Line) in Collect_Hand_Written_Arms(&Tokens, &Marked) {
		if let Some(Row_Line) = Declared.get(&Literal) {
			Duplicates.push(Duplicate {
				File:String::new(),
				Line,
				Literal,
				Row_Line:*Row_Line,
			});
		}
	}

	Duplicates
}

/// Collect row key literals from `Lookup!`/`Trigger!`/`Routes!`/`Keyed!`
/// `Rows: { ... }` blocks and mark their pattern tokens as table-owned.
fn Collect_Tables(Tokens:&[Token]) -> (Vec<(String, usize)>, Vec<bool>) {
	let mut Rows = Vec::new();
	let mut Marked = vec![false; Tokens.len()];

	let mut i = 0usize;
	while i < Tokens.len() {
		let Is_Table = Tokens[i].Kind == Kind::Ident
			&& matches!(
				Tokens[i].Text.as_str(),
				"Lookup" | "Trigger" | "Routes" | "Keyed"
			)
			&& i + 2 < Tokens.len()
			&& Tokens[i + 1].Kind == Kind::Punct
			&& Tokens[i + 1].Text == "!"
			&& Tokens[i + 2].Kind == Kind::Punct
			&& matches!(Tokens[i + 2].Text.as_str(), "{" | "(" | "[");

		if !Is_Table {
			i += 1;
			continue;
		}

		let Macro_Name = Tokens[i].Text.clone();
		let Open = i + 2;
		let Some(Close) = Matching_Close(Tokens, Open) else {
			i += 1;
			continue;
		};

		let mut k = Open + 1;
		while k + 2 < Close {
			if Tokens[k].Kind == Kind::Ident
				&& Tokens[k].Text == "Rows"
				&& Tokens[k + 1].Kind == Kind::Punct
				&& Tokens[k + 1].Text == ":"
				&& Tokens[k + 2].Kind == Kind::Punct
				&& Tokens[k + 2].Text == "{"
			{
				let Rows_Open = k + 2;
				if let Some(Rows_Close) = Matching_Close(Tokens, Rows_Open) {
					Collect_Rows(
						Tokens,
						&Macro_Name,
						Rows_Open + 1,
						Rows_Close,
						&mut Rows,
						&mut Marked,
					);
				}
				break;
			}
			k += 1;
		}

		i += 1;
	}

	(Rows, Marked)
}

fn Collect_Rows(
	Tokens:&[Token],
	Macro_Name:&str,
	Start:usize,
	End:usize,
	Rows:&mut Vec<(String, usize)>,
	Marked:&mut [bool],
) {
	let Segments = Split_Top_Level(Tokens, Start, End, ",");

	for (Seg_Start, Seg_End) in Segments {
		if Seg_Start >= Seg_End {
			continue;
		}

		if Macro_Name == "Keyed" {
			for Token in &Tokens[Seg_Start..Seg_End] {
				if Token.Kind == Kind::Str {
					Rows.push((Token.Text.clone(), Token.Line));
				}
			}
			continue;
		}

		let Some(Arrow) = Find_Top_Level(Tokens, Seg_Start, Seg_End, |t| {
			t.Kind == Kind::Punct && t.Text == "="
		}) else {
			continue;
		};

		// The arrow is two tokens `=` `>`.
		if Arrow + 1 >= Seg_End
			|| Tokens[Arrow + 1].Kind != Kind::Punct
			|| Tokens[Arrow + 1].Text != ">"
		{
			continue;
		}

		let Pattern_End = Find_Top_Level(Tokens, Seg_Start, Arrow, |t| {
			t.Kind == Kind::Ident && t.Text == "if"
		})
		.unwrap_or(Arrow);

		for idx in Seg_Start..Pattern_End {
			if Tokens[idx].Kind == Kind::Str {
				Rows.push((Tokens[idx].Text.clone(), Tokens[idx].Line));
			}
		}

		for Slot in Marked.iter_mut().take((Arrow + 2).min(End)).skip(Seg_Start)
		{
			*Slot = true;
		}
	}
}

/// Hand-written string-literal patterns: `"lit" =>` or `"a" | "b" =>`, not
/// inside a row table's pattern.
fn Collect_Hand_Written_Arms(
	Tokens:&[Token],
	Marked:&[bool],
) -> Vec<(String, usize)> {
	let mut Arms = Vec::new();

	for i in 0..Tokens.len() {
		if Tokens[i].Kind != Kind::Str || Marked[i] {
			continue;
		}

		let At_Arm_Start = if i == 0 {
			false
		} else {
			let Prev = &Tokens[i - 1];
			Prev.Kind == Kind::Punct
				&& matches!(Prev.Text.as_str(), "{" | "," | "}")
		};

		if !At_Arm_Start {
			continue;
		}

		let mut Lits = vec![i];
		let mut j = i + 1;
		while j + 1 < Tokens.len()
			&& Tokens[j].Kind == Kind::Punct
			&& Tokens[j].Text == "|"
			&& Tokens[j + 1].Kind == Kind::Str
		{
			Lits.push(j + 1);
			j += 2;
		}

		if !At_Arrow(Tokens, j) {
			continue;
		}

		for Lit in Lits {
			Arms.push((Tokens[Lit].Text.clone(), Tokens[Lit].Line));
		}
	}

	Arms
}

fn At_Arrow(Tokens:&[Token], From:usize) -> bool {
	if From + 1 < Tokens.len()
		&& Tokens[From].Kind == Kind::Punct
		&& Tokens[From].Text == "="
		&& Tokens[From + 1].Kind == Kind::Punct
		&& Tokens[From + 1].Text == ">"
	{
		return true;
	}

	if From < Tokens.len()
		&& Tokens[From].Kind == Kind::Ident
		&& Tokens[From].Text == "if"
	{
		let mut Depth = 0usize;
		let mut k = From + 1;
		while k + 1 < Tokens.len() {
			if Tokens[k].Kind == Kind::Punct {
				match Tokens[k].Text.as_str() {
					"(" | "[" | "{" => Depth += 1,
					")" | "]" | "}" => {
						if Depth == 0 {
							return false;
						}
						Depth -= 1;
					},
					"," if Depth == 0 => return false,
					"=" if Depth == 0
						&& Tokens[k + 1].Kind == Kind::Punct
						&& Tokens[k + 1].Text == ">" =>
					{
						return true;
					},
					_ => {},
				}
			}
			k += 1;
		}
	}

	false
}

fn Find_Top_Level<F:Fn(&Token) -> bool>(
	Tokens:&[Token],
	Start:usize,
	End:usize,
	Predicate:F,
) -> Option<usize> {
	let mut Depth = 0usize;
	let mut i = Start;
	while i < End {
		if Tokens[i].Kind == Kind::Punct {
			match Tokens[i].Text.as_str() {
				"(" | "[" | "{" => Depth += 1,
				")" | "]" | "}" => Depth = Depth.saturating_sub(1),
				_ => {},
			}
		}
		if Depth == 0 && Predicate(&Tokens[i]) {
			return Some(i);
		}
		i += 1;
	}
	None
}

fn Split_Top_Level(
	Tokens:&[Token],
	Start:usize,
	End:usize,
	Sep:&str,
) -> Vec<(usize, usize)> {
	let mut Parts = Vec::new();
	let mut Depth = 0usize;
	let mut Part_Start = Start;

	for i in Start..End {
		if Tokens[i].Kind == Kind::Punct {
			match Tokens[i].Text.as_str() {
				"(" | "[" | "{" => Depth += 1,
				")" | "]" | "}" => Depth = Depth.saturating_sub(1),
				_ if Tokens[i].Text == Sep && Depth == 0 => {
					Parts.push((Part_Start, i));
					Part_Start = i + 1;
				},
				_ => {},
			}
		}
	}

	Parts.push((Part_Start, End));
	Parts
}

fn Matching_Close(Tokens:&[Token], Open:usize) -> Option<usize> {
	let mut Stack:Vec<char> = Vec::new();
	let mut i = Open;
	while i < Tokens.len() {
		if Tokens[i].Kind == Kind::Punct {
			match Tokens[i].Text.as_str() {
				"{" => Stack.push('}'),
				"(" => Stack.push(')'),
				"[" => Stack.push(']'),
				"}" | ")" | "]" => {
					let Expected = Stack.pop()?;
					if Tokens[i].Text.chars().next() == Some(Expected) {
						if Stack.is_empty() {
							return Some(i);
						}
					} else {
						return None;
					}
				},
				_ => {},
			}
		}
		i += 1;
	}
	None
}

fn Tokenize(Source:&str) -> Vec<Token> {
	let Chars:Vec<char> = Source.chars().collect();
	let mut Tokens = Vec::new();
	let mut i = 0usize;
	let mut Line = 1usize;

	while i < Chars.len() {
		let c = Chars[i];

		if c == '\n' {
			Line += 1;
			i += 1;
			continue;
		}
		if c.is_whitespace() {
			i += 1;
			continue;
		}

		if c == '/' && i + 1 < Chars.len() && Chars[i + 1] == '/' {
			i += 2;
			while i < Chars.len() && Chars[i] != '\n' {
				i += 1;
			}
			continue;
		}

		if c == '/' && i + 1 < Chars.len() && Chars[i + 1] == '*' {
			i += 2;
			let mut Depth = 1usize;
			while i < Chars.len() && Depth > 0 {
				if Chars[i] == '\n' {
					Line += 1;
				}
				if Chars[i] == '/' && i + 1 < Chars.len() && Chars[i + 1] == '*'
				{
					Depth += 1;
					i += 2;
					continue;
				}
				if Chars[i] == '*' && i + 1 < Chars.len() && Chars[i + 1] == '/'
				{
					Depth -= 1;
					i += 2;
					continue;
				}
				i += 1;
			}
			continue;
		}

		// Raw string: r"..." / r#"..."#.
		if c == 'r'
			&& i + 1 < Chars.len()
			&& (Chars[i + 1] == '"' || Chars[i + 1] == '#')
		{
			let mut j = i + 1;
			let mut Hashes = 0usize;
			while j < Chars.len() && Chars[j] == '#' {
				Hashes += 1;
				j += 1;
			}
			if j < Chars.len() && Chars[j] == '"' {
				j += 1;
				let Start_Line = Line;
				let mut Text = String::new();
				while j < Chars.len() {
					if Chars[j] == '"' {
						let mut k = j + 1;
						let mut Count = 0usize;
						while k < Chars.len()
							&& Chars[k] == '#'
							&& Count < Hashes
						{
							Count += 1;
							k += 1;
						}
						if Count == Hashes {
							j = k;
							break;
						}
					}
					if Chars[j] == '\n' {
						Line += 1;
					}
					Text.push(Chars[j]);
					j += 1;
				}
				Tokens.push(Token { Kind:Kind::Str, Line:Start_Line, Text });
				i = j;
				continue;
			}
		}

		// Byte string: b"...".
		if c == 'b' && i + 1 < Chars.len() && Chars[i + 1] == '"' {
			i += 1;
			continue;
		}

		if c == '"' {
			let Start_Line = Line;
			let mut Text = String::new();
			i += 1;
			while i < Chars.len() {
				let d = Chars[i];
				if d == '\\' && i + 1 < Chars.len() {
					if Chars[i + 1] == '\n' {
						Line += 1;
					}
					Text.push(d);
					Text.push(Chars[i + 1]);
					i += 2;
					continue;
				}
				if d == '"' {
					i += 1;
					break;
				}
				if d == '\n' {
					Line += 1;
				}
				Text.push(d);
				i += 1;
			}
			Tokens.push(Token { Kind:Kind::Str, Line:Start_Line, Text });
			continue;
		}

		if c == '\'' {
			let mut Is_Char = false;
			if i + 2 < Chars.len()
				&& Chars[i + 1] != '\\'
				&& Chars[i + 2] == '\''
			{
				Is_Char = true;
			} else if i + 1 < Chars.len() && Chars[i + 1] == '\\' {
				let mut j = i + 2;
				while j < Chars.len() && j < i + 10 {
					if Chars[j] == '\'' {
						Is_Char = true;
						break;
					}
					j += 1;
				}
			}
			if Is_Char {
				i += 1;
				while i < Chars.len() {
					if Chars[i] == '\\' && i + 1 < Chars.len() {
						i += 2;
						continue;
					}
					if Chars[i] == '\'' {
						i += 1;
						break;
					}
					if Chars[i] == '\n' {
						Line += 1;
					}
					i += 1;
				}
				Tokens.push(Token {
					Kind:Kind::Other,
					Line,
					Text:"'".to_string(),
				});
				continue;
			}
			Tokens.push(Token { Kind:Kind::Punct, Line, Text:"'".to_string() });
			i += 1;
			continue;
		}

		if c.is_alphabetic() || c == '_' {
			let mut Text = String::new();
			while i < Chars.len()
				&& (Chars[i].is_alphanumeric() || Chars[i] == '_')
			{
				Text.push(Chars[i]);
				i += 1;
			}
			Tokens.push(Token { Kind:Kind::Ident, Line, Text });
			continue;
		}

		if c.is_ascii_digit() {
			let mut Text = String::new();
			while i < Chars.len()
				&& (Chars[i].is_alphanumeric()
					|| Chars[i] == '_'
					|| Chars[i] == '.')
			{
				Text.push(Chars[i]);
				i += 1;
			}
			Tokens.push(Token { Kind:Kind::Other, Line, Text });
			continue;
		}

		Tokens.push(Token { Kind:Kind::Punct, Line, Text:c.to_string() });
		i += 1;
	}

	Tokens
}

fn Walk_Rust_Files(Dir:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};
	for Entry in Entries.flatten() {
		let Path = Entry.path();
		let Name = Entry.file_name().to_string_lossy().to_string();
		if Path.is_dir() {
			let Skipped = matches!(
				Name.as_str(),
				"Target"
					| "Dependency"
					| "node_modules"
					| "Documentation"
					| "dist"
					| "build"
			);
			if Skipped {
				continue;
			}
			Walk_Rust_Files(&Path, Out);
		} else if Path.extension().and_then(|e| e.to_str()) == Some("rs") {
			Out.push(Path);
		}
	}
}

fn Land_Root() -> PathBuf {
	let Manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
	Manifest
		.join("../..")
		.canonicalize()
		.unwrap_or_else(|_| Manifest.join("../.."))
}

/// Legitimate duplicates, allowed explicitly with a reason.
const Allowlisted:&[(&str, &str)] = &[
	// The inner event-name match inside this Trigger! row's RHS maps the
	// same four tree-event literals to `$treeView:*` names; the outer row
	// declares the route and the inner match is a value map, not a second
	// route declaration.
	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
		 DispatchMatch.rs",
		"tree:selectionChanged",
	),
	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
		 DispatchMatch.rs",
		"tree:collapseElement",
	),
	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
		 DispatchMatch.rs",
		"tree:expandElement",
	),
	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
		 DispatchMatch.rs",
		"tree:visibilityChanged",
	),
	// `State` declares `Failed => "failed"`; the hand-written `Outcome::Parse`
	// arm maps the same lowercase literal for a different enum.
	("Substrate/Connective/Source/Activation.rs", "failed"),
];

#[test]
fn Match_Arms_Are_Derived() {

	let Root = Land_Root();

	let mut Files = Vec::new();

	Walk_Rust_Files(&Root.join("Shared"), &mut Files);

	Walk_Rust_Files(&Root.join("Element"), &mut Files);

	Files.sort();

	let mut Failures = Vec::new();

	let mut Allowed_Hits = Vec::new();

	for Path in &Files {
		let Ok(Source) = std::fs::read_to_string(Path) else {
			continue;
		};

		let Relative = Path
			.strip_prefix(&Root)
			.unwrap_or(Path)
			.to_string_lossy()
			.to_string();

		for mut Duplicate in Check_Source(&Source) {
			Duplicate.File = Relative.clone();

			let Is_Allowed = Allowlisted.iter().any(|(File, Literal)| {
				*File == Relative && *Literal == Duplicate.Literal
			});

			if Is_Allowed {
				Allowed_Hits.push(Duplicate);
			} else {
				Failures.push(Duplicate);
			}
		}
	}

	for Duplicate in &Allowed_Hits {
		println!(
			"allowlisted duplicate: {} literal {:?} at line {} (declared row \
			 at line {})",
			Duplicate.File,

			Duplicate.Literal,

			Duplicate.Line,

			Duplicate.Row_Line
		);
	}

	if !Failures.is_empty() {
		let mut Message = String::from(
			"Match_Arms_Are_Derived: a hand-written match arm duplicates a \
			 declared row:\n",
		);

		for Duplicate in &Failures {
			Message.push_str(&format!(
				"  {}: literal {:?} at line {} duplicates declared row at \
				 line {}\n",
				Duplicate.File,

				Duplicate.Literal,

				Duplicate.Line,

				Duplicate.Row_Line
			));
		}

		panic!("{}", Message);
	}

	println!(
		"Match_Arms_Are_Derived: {} files scanned, {} duplicates, {} \
		 allowlisted",
		Files.len(),

		Failures.len(),

		Allowed_Hits.len()
	);
}

#[test]
fn Hand_Written_Arm_Duplicating_A_Row_Is_Refused() {

	let Source = r#"
fn Route(k: &str) -> i32 {
    Compositional::Lookup! {
        Match: k,
        Rows: { "x" => 1, "y" => 2 },
        Fallback: 0,
    }
}

fn Hand(k: &str) -> i32 {
    match k {
        "x" => 1,
        "z" | "y" => 3,
        _ => 0,
    }
}
"#;

	let Duplicates = Check_Source(Source);

	assert_eq!(
		Duplicates.len(),

		2,

		"expected two duplicates, got {:?}",

		Duplicates
	);

	assert!(Duplicates.iter().any(|d| d.Literal == "x"));

	assert!(Duplicates.iter().any(|d| d.Literal == "y"));
}

#[test]
fn Declared_Rows_Without_Hand_Written_Arms_Pass() {

	let Source = r#"
fn Route(k: &str) -> i32 {
    Compositional::Trigger! {
        Match: k,
        Rows: { "x" => 1, "y" if k.len() > 1 => 2 },
        Fallback: 0,
    }
}

fn Hand(k: &str) -> i32 {
    match k {
        "z" => 1,
        _ => 0,
    }
}
"#;

	assert!(Check_Source(Source).is_empty());
}
