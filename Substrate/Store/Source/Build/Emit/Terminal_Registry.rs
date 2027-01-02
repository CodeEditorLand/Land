//! # LibraryStore::Build::Emit::Terminal_Registry: render the terminal-state registry from `LibraryStore::Lifecycle::Terminal` rows
//!
//! ## Contract
//!
//! - `Fn(Rows) -> Result<String, String>`: renders the terminal-state registry
//!   from `LibraryStore::Lifecycle::Terminal` rows through `quote!` tokens and
//!   `Render_Header::Fn` (strict `Hosted::Code::Try_Pretty`): `TERMINALS`,
//!   `Terminal`, the shared `STRINGS` pool, packed columns and the `const fn
//!   Build_All` builder emitted by the canonical `Hosted::Code::Table`.
//! - `TERMINALS` is `&[(&str, &str, &str, &str, &str, &[&str], &str)]`;
//!   `Terminal(<ID>)` returns the first row whose first field equals `<ID>`.
//! - `MUST` keep row order and every field value; no generated source is
//!   assembled by string concatenation.
//!
//! ## Limits
//!
//! - Renders and compares only; the caller writes the file.

/// Render the terminal-state registry from `LibraryStore::Lifecycle::Terminal`
/// rows.
pub fn Fn(Rows: &[crate::Lifecycle::Terminal::Type]) -> Result<String, String> {
	let mut Table = Hosted::Code::Table::Table::New();

	Table.Add_Column("TERMINAL_ID", Hosted::Code::Table::Column_Kind::Text);

	Table.Add_Column("TERMINAL_OWNER", Hosted::Code::Table::Column_Kind::Text);

	Table.Add_Column("TERMINAL_KIND", Hosted::Code::Table::Column_Kind::Text);

	Table
		.Add_Column("TERMINAL_TRIGGER", Hosted::Code::Table::Column_Kind::Text);

	Table.Add_Column("TERMINAL_CODE", Hosted::Code::Table::Column_Kind::Text);

	Table.Add_Column(
		"TERMINAL_CLEANUP",
		Hosted::Code::Table::Column_Kind::Text_List,
	);

	Table.Add_Column("TERMINAL_GATE", Hosted::Code::Table::Column_Kind::Text);

	for Each in Rows {
		Table.Add_Row(vec![
			Hosted::Code::Table::Cell::Text(Each.ID.clone()),
			Hosted::Code::Table::Cell::Text(Each.Owner.clone()),
			Hosted::Code::Table::Cell::Text(Each.Kind.clone()),
			Hosted::Code::Table::Cell::Text(Each.Trigger.clone()),
			Hosted::Code::Table::Cell::Text(Each.Code.clone()),
			Hosted::Code::Table::Cell::Text_List(Each.Cleanup.clone()),
			Hosted::Code::Table::Cell::Text(Each.Gate.clone()),
		])?;
	}

	let Build_Tokens = Table.Render(
		"Build_All",

		"(&'static str, &'static str, &'static str, &'static str, &'static str, &'static [&'static str], &'static str)",
	)?;

	let Tokens = quote! {
		pub const TERMINALS:&[(&str, &str, &str, &str, &str, &[&str], &str)] = &Build_All();

		pub fn Terminal(ID:&str) -> Option<&'static (&'static str, &'static str, &'static str, &'static str, &'static str, &'static [&'static str], &'static str)> {
			TERMINALS.iter().find(|Each| Each.0 == ID)
		}

		#Build_Tokens
	};

	Render_Header::Fn(Tokens, &Header_Asset::Fn(Terminal_Header_Text::Const))
}

use super::*;
