//! # Lexical::Pipeline::Compile::Fn: Fn

use proc_macro2::{Group as Pm_Group, TokenStream as Stream, TokenTree};

use crate::Pipeline::Compile::All::Fn as All;
use crate::Pipeline::Table::Struct as Table;

/// The first `L!` block in one source file.
pub fn Fn(Source:&str) -> Result<Table, String> {
	let mut All = All(Source)?;

	match All.is_empty() {
		true => Err(String::from("no `L! { ... }` block found")),

		false => Ok(All.remove(0)),
	}
}
