//! # LibraryStore::Knowledge::Tree::Of: the tree one source module belongs to: `(ID, Prefix, Element)`

/// The tree one source module belongs to: `(ID, Prefix, Element)`.
///
/// The convention is VSCode's own layout: `vs/workbench/contrib/<x>`,
/// `vs/workbench/services/<x>`, `vs/platform/<x>`, `vs/workbench/api`,
/// `vs/base/<x>`, `vs/editor/<x>`, `vs/code`, `vs/sessions`. A `<x>Contrib`
/// segment folds into `<x>` so one feature's contributions share a tree.
pub fn Fn(Module: &str) -> Option<(String, String, String)> {
	let Parts: Vec<&str> = Module.split('/').collect();

	if Parts.len() < 3 || Parts[0] != "vs" {
		return None;
	}

	(match Parts[1] {
		"workbench" => {
			if Parts.len() >= 4 && Parts[2] == "contrib" {
				let Raw = Parts[3];

				Some((
					Raw.trim_end_matches("Contrib").to_string(),
					format!("vs/workbench/contrib/{Raw}"),
					String::from("Sky"),
				))
			} else if Parts.len() >= 4 && Parts[2] == "services" {
				Some((
					Parts[3].to_string(),
					format!("vs/workbench/services/{}", Parts[3]),
					String::from("Sky"),
				))
			} else if Parts[2] == "api" {
				Some((
					String::from("api"),
					String::from("vs/workbench/api"),
					String::from("Rest"),
				))
			} else {
				None
			}
		},

		"platform" => {
			if Parts.len() >= 3 {
				Some((
					Parts[2].to_string(),
					format!("vs/platform/{}", Parts[2]),
					String::from("Wind"),
				))
			} else {
				None
			}
		},

		"base" => {
			if Parts.len() >= 3 {
				Some((
					format!("base-{}", Parts[2]),
					format!("vs/base/{}", Parts[2]),
					String::from("Unknown"),
				))
			} else {
				None
			}
		},

		"editor" => {
			if Parts.len() >= 3 {
				Some((
					format!("editor-{}", Parts[2]),
					format!("vs/editor/{}", Parts[2]),
					String::from("Unknown"),
				))
			} else {
				None
			}
		},

		"code" => {
			Some((
				String::from("code"),
				String::from("vs/code"),
				String::from("Mountain"),
			))
		},

		"sessions" => {
			Some((
				String::from("sessions"),
				String::from("vs/sessions"),
				String::from("Sky"),
			))
		},

		_ => None,
	})
	.filter(|(ID, Prefix, _)| !ID.is_empty() && !Prefix.ends_with('/'))
}

use super::*;
