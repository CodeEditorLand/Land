//! # Environment::Parse::Valid_Key: Valid_Key

pub(in crate::Environment) fn Fn(Key:&str) -> bool {

	let mut Chars = Key.chars();

	match Chars.next() {
		Some(First) if First.is_ascii_alphabetic() || First == '_' => {},

		_ => return false,
	}

	Chars.all(|Ch| Ch.is_ascii_alphanumeric() || Ch == '_')
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use quote::quote;

use crate::Build::Build::BuildBuild as Build;
