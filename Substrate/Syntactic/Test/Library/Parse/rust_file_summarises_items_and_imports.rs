//! # Syntactic::Test::Library::rust_file_summarises_items_and_imports: rust file summarises items and imports

#[test]
fn Fn() {
	let Summary = Syntactic::Rust::Fn::Fn(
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

	assert_eq!(Summary.Body.Language, "Rust");

	assert_eq!(Syntactic::Summary::Type::Count::Fn(&Summary, "mod"), 1);

	assert_eq!(Syntactic::Summary::Type::Count::Fn(&Summary, "struct"), 1);

	assert_eq!(Syntactic::Summary::Type::Count::Fn(&Summary, "enum"), 1);

	assert_eq!(Syntactic::Summary::Type::Count::Fn(&Summary, "trait"), 1);

	// Only top-level functions: a method inside `impl` is not a file-level
	// item.
	assert_eq!(Syntactic::Summary::Type::Count::Fn(&Summary, "fn"), 1);

	assert_eq!(Syntactic::Summary::Type::Count::Fn(&Summary, "impl"), 1);

	assert!(Summary.Body.Imports.contains(&String::from("std::fmt")));

	assert!(Summary.Body.Imports.contains(&String::from("crate::a")));

	assert!(Summary.Body.Imports.contains(&String::from("crate::b::c")));
}

use std::path::Path;

use crate::Support::Walk::Fn as Walk;
