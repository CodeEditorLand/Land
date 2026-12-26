//! # Syntactic::Test::Library::rust_file_summarises_items_and_imports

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

use std::path::Path;

use crate::Support::Walk::Fn as Walk;
