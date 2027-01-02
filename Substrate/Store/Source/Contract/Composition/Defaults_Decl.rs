//! # LibraryStore::Contract::Composition::Defaults_Decl: the authored compositions

/// The authored compositions.
pub(super) fn Fn() -> Vec<Type> {
	vec![
		Type {
			ID: String::from("Desktop+Sky"),

			Capabilities: vec![
				String::from("CommandRelay"),
				String::from("Window"),
				String::from("DocumentService"),
			],

			Roots: Vec::new(),
		},
		Type {
			ID: String::from("Headless"),

			Capabilities: Vec::new(),

			// Provided by closure: the `files` tree owns DocumentService.
			Roots: vec![String::from("files")],
		},
	]
}

use super::*;
