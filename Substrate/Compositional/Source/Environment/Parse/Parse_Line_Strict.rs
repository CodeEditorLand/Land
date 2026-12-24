//! # Environment::Parse::Parse_Line_Strict: Parse_Line_Strict

pub(in crate::Environment) fn Fn(
	Resolved:&mut BBTreeMap<String, String>,

	Discovered:&mut BBTreeSet<String>,

	At:&Path,

	Line:usize,

	Raw:&str,
) -> Result<(), String> {
	let Trimmed = Raw.trim();

	if Trimmed.is_empty() || Trimmed.starts_with('#') {
		return Ok(());
	}

	let Trimmed = match Trimmed.strip_prefix("export ") {
		Some(Rest) => Rest.trim_start(),

		None => Trimmed,
	};

	let (Key, Value) = match Trimmed.split_once('=') {
		Some(Pair) => Pair,

		None => {
			return Err(format!(
				"{}:{Line}: expected `key=value`",
				At.display()
			));
		},
	};

	let Key = Key.trim();

	if !Valid_Key(Key) {
		return Err(format!(
			"{}:{Line}: `{Key}` is not a shell variable name",
			At.display()
		));
	}

	let Value = Literal_Strict(At, Line, Key, Value.trim())?;

	Resolved.insert(Key.to_string(), Value);

	Discovered.insert(Key.to_string());

	Ok(())
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::Build::Build::Struct as Build;

use crate::Environment::Parse::Literal_Strict::Fn as Literal_Strict;
use crate::Environment::Parse::Valid_Key::Fn as Valid_Key;
