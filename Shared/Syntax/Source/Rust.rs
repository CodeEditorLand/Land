//! # Syntax::Rust: a Rust file, read as a tree
//!
//! ## What this is
//!
//! `syn` over one file: the items it declares and the modules it imports. Until
//! this existed, nothing in the Element set could read Rust - only rustc could,
//! and only by compiling it.
//!
//! ## Why it exists
//!
//! An Element that must know what its own source declares (for a manifest, a
//! contract, a machine declaration) cannot ask rustc without compiling. `syn`
//! reads the file as written, which is what a derivation needs.
//!
//! ## What it refuses
//!
//! - A file that does not parse: `syn` is strict, and a summary of a broken
//!   file is a summary of the error recovery, not of the source.
//! - A `use` tree flattened into one string with no structure: the specifier is
//!   kept as written (`crate::a::b`), because a consumer resolves paths, not
//!   prose.

use FactoryMacro::T;

use syn::{Item, UseTree};

use crate::{Fault, Summary};

/// Parse one Rust file.
pub fn Fn(Text:&str) -> Result<Summary::Type, Fault> {

	let File = syn::parse_file(Text)
		.map_err(|Each| Fault::Parse(format!("{Each}")))?;

	let mut Items:Vec<Summary::Item> = Vec::new();

	let mut Imports:Vec<String> = Vec::new();

	for Each in &File.items {
		match Each {
			Item::Mod(One) => Push(&mut Items, "mod", One.ident.to_string()),

			Item::Struct(One) => {
				Push(&mut Items, "struct", One.ident.to_string())
			},

			Item::Enum(One) => Push(&mut Items, "enum", One.ident.to_string()),

			Item::Trait(One) => {
				Push(&mut Items, "trait", One.ident.to_string())
			},

			Item::Fn(One) => Push(&mut Items, "fn", One.sig.ident.to_string()),

			Item::Type(One) => Push(&mut Items, "type", One.ident.to_string()),

			Item::Const(One) => {
				Push(&mut Items, "const", One.ident.to_string())
			},

			Item::Static(One) => {
				Push(&mut Items, "static", One.ident.to_string())
			},

			// An `impl` is anonymous; the name is the type it is for, which is
			// what a consumer searches by.
			Item::Impl(One) => {
				let Name = match &*One.self_ty {
					syn::Type::Path(Path) => {
						T!(
							Path.path.segments.last()
								|> Map(|Each| Each.ident.to_string())
								|> Default
						)
					},

					_ => String::new(),
				};

				Push(&mut Items, "impl", Name);
			},

			Item::Macro(One) => {
				let Name = T!(
					One.mac.path.segments.last()
						|> Map(|Each| Each.ident.to_string())
						|> Default
				);

				Push(&mut Items, "macro", Name);
			},

			Item::Use(One) => Flatten(&One.tree, &mut Vec::new(), &mut Imports),

			_ => {},
		}
	}

	Ok(Summary::Type::New("Rust", Items, Imports, Text.len()))
}

/// Record one declaration.
fn Push(Into:&mut Vec<Summary::Item>, Kind:&str, Name:String) {

	Into.push(Summary::Item { Kind:Kind.to_string(), Name });
}

/// Flatten a `use` tree into the paths it names.
fn Flatten(Tree:&UseTree, Prefix:&mut Vec<String>, Into:&mut Vec<String>) {

	match Tree {
		UseTree::Path(One) => {
			Prefix.push(One.ident.to_string());

			Flatten(&One.tree, Prefix, Into);

			Prefix.pop();
		},

		UseTree::Name(One) => {
			let Name = One.ident.to_string();

			Into.push(Join(Prefix, &Name));
		},

		UseTree::Rename(One) => {
			let Name = One.ident.to_string();

			Into.push(Join(Prefix, &Name));
		},

		UseTree::Glob(_) => {
			let Name = String::from("*");

			Into.push(Join(Prefix, &Name));
		},

		UseTree::Group(One) => {
			for Each in &One.items {
				Flatten(Each, Prefix, Into);
			}
		},
	}
}

/// One specifier from a prefix and a leaf.
fn Join(Prefix:&[String], Leaf:&str) -> String {

	if Prefix.is_empty() {
		return Leaf.to_string();
	}

	format!("{}::{}", Prefix.join("::"), Leaf)
}
