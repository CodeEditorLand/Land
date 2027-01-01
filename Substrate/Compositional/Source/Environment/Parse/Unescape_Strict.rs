//! # Environment::Parse::Unescape_Strict: Unescape_Strict

pub(in crate::Environment) fn Fn(
	Where: &str,

	Key: &str,

	Body: &str,
) -> Result<String, String> {
	let mut Out = String::new();

	let mut Chars = Body.chars();

	while let Some(Ch) = Chars.next() {
		match Ch {
			'\\' => {
				match Chars.next() {
					Some('n') => Out.push('\n'),

					Some('t') => Out.push('\t'),

					Some('r') => Out.push('\r'),

					Some('"') => Out.push('"'),

					Some('\\') => Out.push('\\'),

					Some('$') => Out.push('$'),

					Some('`') => Out.push('`'),

					Some(Other) => {
						Out.push('\\');

						Out.push(Other);
					},

					None => {
						return Err(format!(
							"{Where}: trailing backslash in `{Key}`"
						));
					},
				}
			},

			'$' | '`' => {
				return Err(format!(
					"{Where}: `{Key}` needs shell expansion; escape it or use \
					 single quotes"
				));
			},

			Other => Out.push(Other),
		}
	}

	Ok(Out)
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::Build::Build::BuildBuild as Build;
