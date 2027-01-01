//! # Lexeme::Local::Local_Table: load and cache one local lexicon table
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> Result<Rc<Table>, String>` returns the cached table for
//!   `<Name>`, or finds the local `L!` block, merges it with the shared global
//!   table, neutralises spans and caches it.

/// Load and cache the local table for one macro name.
pub(super) fn Fn(Name:&str) -> Result<Rc<Table>, String> {

	LOCAL.with(|Cell| {
		if let Some(Table) = Cell.borrow().get(Name) {
			return Ok(Rc::clone(Table));
		}

		let Root = std::env::var("CARGO_MANIFEST_DIR").map_err(|Why| {
			format!("Lexeme::Local! needs CARGO_MANIFEST_DIR: {Why}")
		})?;

		let Local = Factory::Local::Find::Fn(Path::new(&Root), Name)?;

		let Global = crate::Compile::Fn::Fn()?;

		let Table = Rc::new(Neutral_Table(&Merge_Table(&Global, &Local)));

		Cell.borrow_mut().insert(Name.to_string(), Rc::clone(&Table));

		Ok(Table)
	})
}

use std::{path::Path, rc::Rc};

use Lexical::Pipeline::Table::{
	Merge::Fn as Merge_Table,
	Neutral::Fn as Neutral_Table,
	PipelineTable as Table,
};

use super::Cache::LOCAL;
