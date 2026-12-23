//! # Syntactic::Test::Library: what the Rust and TypeScript parsers answer and refuse
//!
//! ## Contract
//!
//! - `Syntactic::Rust::Fn(<Text>)` MUST report language `Rust`, count top-level
//!   `mod`/`struct`/`enum`/`trait`/`fn`/`impl` items (not methods inside
//!   `impl`) and collect import paths.
//! - `Syntactic::TypeScript::Fn(<Text>)` MUST report language `TypeScript`,
//!   count `function`/`class`/`variable` declarations and collect import
//!   specifiers.
//! - `Syntactic::Fn(<Path>)` MUST parse a real Element source tree (every `.rs`
//!   file under `Element/Rest/Source`).
//! - Refuses malformed source as `Fault::Parse`, an unknown extension as
//!   `Fault::Unknown(<Extension>)`, and an absent file as `Fault::Missing`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The real-Element check depends on `Element/Rest/Source` existing beside
//!   the crate; it does not pin exact file counts.
//! - Item counting is top-level only and covers the syntax shapes present in
//!   the fixtures and Rest.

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

use std::path::Path;

#[test]
fn rust_file_summarises_items_and_imports() {
	let Summary = Syntactic::Rust::Fn(
		r#"
use std::fmt;

use crate::{a, b::c};

pub mod Alpha;

pub struct Beta { pub x:u8 }

pub enum Gamma { A }

pub trait Delta {}

pub fn Epsilon() {}

impl Beta { fn Zeta(&self) {} }

"#,
	)
	.expect("parses");

	assert_eq!(Summary.Language, "Rust");

	assert_eq!(Summary.Count("mod"), 1);

	assert_eq!(Summary.Count("struct"), 1);

	assert_eq!(Summary.Count("enum"), 1);

	assert_eq!(Summary.Count("trait"), 1);

	// Only top-level functions: a method inside `impl` is not a file-level
	// item.
	assert_eq!(Summary.Count("fn"), 1);

	assert_eq!(Summary.Count("impl"), 1);

	assert!(Summary.Imports.contains(&String::from("std::fmt")));

	assert!(Summary.Imports.contains(&String::from("crate::a")));

	assert!(Summary.Imports.contains(&String::from("crate::b::c")));
}

#[test]
fn typescript_file_summarises_declarations() {
	let Summary = Syntactic::TypeScript::Fn(
		r#"
import { a } from "./a";

import * as b from "./b";

export function Alpha(): void {}

export class Beta {}

const Gamma = 1;

"#,
	)
	.expect("parses");

	assert_eq!(Summary.Language, "TypeScript");

	assert_eq!(Summary.Count("function"), 1);

	assert_eq!(Summary.Count("class"), 1);

	assert_eq!(Summary.Count("variable"), 1);

	assert_eq!(Summary.Imports, vec![String::from("./a"), String::from("./b")]);
}

#[test]
fn a_file_that_does_not_parse_is_refused() {
	let Fault = Syntactic::Rust::Fn("fn broken( {").unwrap_err();

	assert!(matches!(Fault, Syntactic::Fault::Parse(_)), "got {Fault:?}");
}

#[test]
fn an_unknown_extension_is_refused_by_name() {
	let At =
		std::env::temp_dir().join(format!("syntax-{}.zzz", std::process::id()));

	std::fs::write(&At, "whatever").expect("write");

	let Fault = Syntactic::Fn(Path::new(&At)).unwrap_err();

	let _ = std::fs::remove_file(&At);

	assert_eq!(Fault, Syntactic::Fault::Unknown(String::from("zzz")));
}

#[test]
fn an_absent_file_is_refused_before_the_parser() {
	let Fault =
		Syntactic::Fn(Path::new("/definitely/not/here.rs")).unwrap_err();

	assert!(matches!(Fault, Syntactic::Fault::Missing(_)), "got {Fault:?}");
}

#[test]
fn the_source_type_mapper_covers_every_script_extension() {
	use Syntactic::TypeScript::SourceType;

	assert!(
		SourceType::Fn(Path::new("A.ts"))
			.is_some_and(|Each| Each.is_typescript())
	);

	assert!(
		SourceType::Fn(Path::new("A.tsx")).is_some_and(|Each| Each.is_jsx())
	);

	assert!(
		SourceType::Fn(Path::new("A.jsx")).is_some_and(|Each| Each.is_jsx())
	);

	assert!(
		SourceType::Fn(Path::new("A.mjs"))
			.is_some_and(|Each| Each.is_javascript())
	);

	assert!(
		SourceType::Fn(Path::new("A.cjs"))
			.is_some_and(|Each| Each.is_javascript())
	);

	assert!(
		SourceType::Fn(Path::new("A.js"))
			.is_some_and(|Each| Each.is_javascript())
	);

	assert!(
		SourceType::Fn(Path::new("A.mts"))
			.is_some_and(|Each| Each.is_typescript() && Each.is_module())
	);

	assert!(
		SourceType::Fn(Path::new("A.cts"))
			.is_some_and(|Each| Each.is_typescript() && Each.is_commonjs())
	);

	assert!(SourceType::Fn(Path::new("A.zzz")).is_none());
}

#[test]
fn the_parse_entry_returns_program_and_diagnostics() {
	use oxc_allocator::Allocator;
	use Syntactic::TypeScript::Parse;

	let Allocator = Allocator::default();

	let Good =
		Parse::Fn(&Allocator, "const A = 1;\n", oxc_span::SourceType::ts());

	assert!(Parse::Diagnostics(&Good).is_empty());

	assert_eq!(Good.program.body.len(), 1);

	let Allocator = Allocator::default();

	let Bad = Parse::Fn(&Allocator, "const = ;\n", oxc_span::SourceType::ts());

	assert!(!Parse::Diagnostics(&Bad).is_empty());
}

#[test]
fn one_real_element_parses() {
	// Point the parsers at a real Element's own source: Rest is a Rust
	// Element, and its `Source/` is the tree every consumer reads.
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("..")
		.join("..")
		.join("Element")
		.join("Rest")
		.join("Source");

	let mut Files = Vec::new();

	Walk(&Root, &mut Files);

	Files.sort();

	assert!(!Files.is_empty(), "no Rust files under {}", Root.display());

	let mut Item = 0usize;

	let mut Imports = 0usize;

	for Each in &Files {
		let Summary = Syntactic::Fn(Each)
			.unwrap_or_else(|Why| panic!("{}: {Why:?}", Each.display()));

		assert_eq!(Summary.Language, "Rust");

		Item += Summary.Items.len();

		Imports += Summary.Imports.len();
	}

	assert!(Item > 0, "a real Element declares items");

	assert!(Imports > 0, "a real Element imports modules");
}

/// Every `.rs` file under one directory.
fn Walk(One:&Path, Into:&mut Vec<std::path::PathBuf>) {
	for Each in std::fs::read_dir(One).expect("reads") {
		let Path = Each.expect("entry").path();

		if Path.is_dir() {
			Walk(&Path, Into);
		} else if Path.extension().is_some_and(|Each| Each == "rs") {
			Into.push(Path);
		}
	}
}
