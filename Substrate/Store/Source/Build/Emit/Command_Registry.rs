//! # LibraryStore::Build::Emit::Command_Registry: render the expanded command registry as generated Rust from `Command` rows
//!
//! ## Contract
//!
//! - `Fn(Rows) -> Result<String, String>`: renders the expanded command
//!   registry from `LibraryStore::Contract::Command` rows through `quote!`
//!   tokens and `Render_Header::Fn` (strict `Hosted::Code::Try_Pretty`):
//!   `DIGEST`, `COUNT`, `ALL`, `Known` and the `ID::*` constants; `ALL` and the
//!   pool are emitted by the canonical `Hosted::Code::Table` over the sorted,
//!   deduplicated `(ID, Side)` rows.
//! - `MUST` keep constant names unique case-insensitively: a later colliding id
//!   receives a numeric suffix; each constant holds its quoted id value.
//! - `MUST` sort and deduplicate by `(ID, Side)` before rendering and compute
//!   `DIGEST` over the sorted `ID|Side` lines, so output is independent of
//!   input order.
//! - No generated source is assembled by string concatenation.
//!
//! ## Limits
//!
//! - Rows with an empty id are skipped; the owning `Command` contract refuses
//!   them at the store boundary.
//! - Renders and compares only; the caller writes the file.

/// The command registry as generated Rust.
pub fn Fn(Rows: &[crate::Contract::Command::Type]) -> Result<String, String> {
	let mut IDs: Vec<(String, String)> = Rows
		.iter()
		.filter(|Each| !Each.ID.is_empty())
		.map(|Each| (Each.ID.clone(), Each.Side.clone()))
		.collect();

	IDs.sort();

	IDs.dedup();

	let List = IDs
		.iter()
		.map(|(ID, Side)| format!("{ID}|{Side}"))
		.collect::<Vec<_>>()
		.join("\n");

	let Digest = Projective::File::Digest_Of::Fn(&List);

	let Count = IDs.len();

	let mut Table = Hosted::Code::Table::Table::New();

	Table.Add_Column("ID_INDEX", Hosted::Code::Table::Column_Kind::Text);

	Table.Add_Column("SIDE_INDEX", Hosted::Code::Table::Column_Kind::Text);

	for (ID, Side) in &IDs {
		Table.Add_Row(vec![
			Hosted::Code::Table::Cell::Text(ID.clone()),
			Hosted::Code::Table::Cell::Text(Side.clone()),
		])?;
	}

	let Build_Tokens =
		Table.Render("Build_All", "(&'static str, &'static str)")?;

	let mut Seen = bbtree::unsync::BBTreeSet::new();

	let mut Emitted = bbtree::unsync::BBTreeSet::new();

	let mut Consts: Vec<TokenStream> = Vec::new();

	for (ID, _) in &IDs {
		let Name: String = ID
			.chars()
			.map(|Each| if Each.is_alphanumeric() { Each } else { '_' })
			.collect();

		let Name = if Name
			.chars()
			.next()
			.map(|Each| Each.is_ascii_digit())
			.unwrap_or(true)
		{
			format!("_{Name}")
		} else {
			Name
		};

		let Name = Acronym::Fn(&Name);

		if !Emitted.insert(ID.clone()) {
			continue;
		}

		let mut Unique = Name.clone();

		let mut Suffix = 2usize;

		while !Seen.insert(Unique.to_lowercase()) {
			Unique = format!("{Name}_{Suffix}");

			Suffix += 1;
		}

		let Ident = Hosted::Code::Ident::Fn(&Unique);

		let Value = Hosted::Code::Literal::Fn(ID);

		Consts.push(quote! { pub const #Ident:&str = #Value; });
	}

	let Header = Header_Asset::Fn(Command_Header_Text::Const);

	let Tokens = quote! {
		pub const DIGEST:&str = #Digest;

		pub const COUNT:usize = #Count;

		#Build_Tokens

		pub const ALL:&[(&'static str, &'static str)] = &Build_All();

		/// Returns `true` when any row's first field equals `ID`.
		pub fn Known(ID:&str) -> bool {
			ALL.iter().any(|(Each, _)| *Each == ID)
		}

		/// Command ids as constants, named from the id with non-alphanumeric
		/// characters replaced by `_`; colliding names receive a numeric suffix
		/// so identifiers stay unique on case-insensitive filesystems.
		#[allow(non_upper_case_globals)]
		pub mod ID {
			#(#Consts)*
		}
	};

	Render_Header::Fn(Tokens, &Header)
}

/// The canonical acronym casing owner: mapping tables, boundary rule and
/// normalization shared by the command registry generator and Maintain's
/// naming validator.
pub mod Acronym;

use super::*;
