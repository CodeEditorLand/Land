//! # Syntactic::Rust::Flatten: Flatten

/// Flatten a `use` tree into the paths it names.
pub(in crate::Rust) fn Fn(
	Tree: &UseTree,

	Prefix: &mut Vec<String>,

	Into: &mut Vec<String>,
) {
	match Tree {
		UseTree::Path(One) => {
			Prefix.push(One.ident.to_string());

			Fn(&One.tree, Prefix, Into);

			Prefix.pop();
		},

		UseTree::Name(One) => {
			Into.push(Join(Prefix, &One.ident.to_string()));
		},

		UseTree::Rename(One) => {
			Into.push(Join(Prefix, &One.ident.to_string()));
		},

		UseTree::Glob(_) => {
			Into.push(Join(Prefix, &String::from("*")));
		},

		UseTree::Group(One) => {
			for Each in &One.items {
				Fn(Each, Prefix, Into);
			}
		},
	}
}

use syn::{Item, UseTree};

use crate::Rust::Join::Fn as Join;
