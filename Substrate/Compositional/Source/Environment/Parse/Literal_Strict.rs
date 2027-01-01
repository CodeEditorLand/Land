//! # Environment::Parse::Literal_Strict: Literal_Strict

pub(in crate::Environment) fn Fn(
	At: &Path,

	Line: usize,

	Key: &str,

	Raw: &str,
) -> Result<String, String> {
	let Where = format!("{}:{Line}", At.display());

	let Quote = '"';

	match Raw.strip_prefix(Quote) {
		Some(Rest) => {
			let (Body, Tail) = match Rest.rsplit_once(Quote) {
				Some(Pair) => Pair,

				None => {
					return Err(format!(
						"{Where}: unterminated double quote in `{Key}`"
					));
				},
			};

			let Tail = Tail.trim();

			if !Tail.is_empty() && !Tail.starts_with('#') {
				return Err(format!("{Where}: trailing text after `{Key}`"));
			}

			return Unescape_Strict(&Where, Key, Body);
		},

		None => {},
	}

	match Raw.strip_prefix('\'') {
		Some(Rest) => {
			let (Body, Tail) = match Rest.rsplit_once('\'') {
				Some(Pair) => Pair,

				None => {
					return Err(format!(
						"{Where}: unterminated single quote in `{Key}`"
					));
				},
			};

			let Tail = Tail.trim();

			if !Tail.is_empty() && !Tail.starts_with('#') {
				return Err(format!("{Where}: trailing text after `{Key}`"));
			}

			return Ok(Body.to_string());
		},

		None => {},
	}

	let Value = match Raw.find(" #") {
		Some(Index) => &Raw[..Index],

		None => Raw,
	};

	let Value = Value.trim_end();

	if Value.contains('$') || Value.contains('`') {
		return Err(format!(
			"{Where}: `{Key}` needs shell expansion; write it literally"
		));
	}

	Ok(Value.to_string())
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::{
	Build::Build::BuildBuild as Build,
	Environment::Parse::Unescape_Strict::Fn as Unescape_Strict,
};
