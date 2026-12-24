//! # Syntactic::Rust::Fn: Fn

/// Parse one Rust file.
pub fn Fn(Text:&str) -> Result<Summary::Type::Struct, Fault> {
	let File = syn::parse_file(Text)
		.map_err(|Each| Fault::Parse(format!("{Each}")))?;

	let mut Items:Vec<Summary::Item::Struct> = Vec::new();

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
				Push(
					&mut Items,
					"impl",
					match &*One.self_ty {
						syn::Type::Path(Path) => {
							S!(
								Path.path.segments.last()
									|> Map(|Each| Each.ident.to_string())
									|> Default
							)
						},

						_ => String::new(),
					},
				);
			},

			Item::Macro(One) => {
				Push(
					&mut Items,
					"macro",
					S!(
						One.mac.path.segments.last()
							|> Map(|Each| Each.ident.to_string())
							|> Default
					),
				);
			},

			Item::Use(One) => Flatten(&One.tree, &mut Vec::new(), &mut Imports),

			_ => {},
		}
	}

	Ok(Summary::Type::Struct::New("Rust", Items, Imports, Text.len()))
}

use syn::{Item, UseTree};

use crate::Rust::Push::Fn as Push;
use crate::Rust::Flatten::Fn as Flatten;
use crate::Fault::Enum as Fault;
use crate::Summary as Summary;
