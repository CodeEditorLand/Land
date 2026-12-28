//! # LibraryStore::Build::Emit::Command_Registry

/// The command registry as generated Rust: `DIGEST`, `COUNT`, `ALL`, `Known`,
/// `ID::*`.
pub fn Fn(Rows:&[crate::Contract::Command::Type]) -> Result<String, String> {

	let mut IDs:Vec<(String, String)> = Rows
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

	let Pairs:Vec<TokenStream> =
		S!(Mapped(IDs, |(ID, Side)| quote! { (#ID, #Side) }));

	let mut Seen = bbtree::unsync::BBTreeSet::new();

	let mut Emitted = bbtree::unsync::BBTreeSet::new();

	let Consts:Vec<TokenStream> = IDs
		.iter()
		.filter_map(|(ID, _)| {
			let Name:String = ID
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
				return None;
			}

			let mut Unique = Name.clone();

			let mut Suffix = 2usize;

			while !Seen.insert(Unique.to_lowercase()) {
				Unique = format!("{Name}_{Suffix}");

				Suffix += 1;
			}

			let Ident = Ident::new(&Unique, Span::call_site());

			Some(quote! { pub const #Ident:&str = #ID; })
		})
		.collect();

	Render_Header::Fn(
		quote! {
			pub const DIGEST:&str = #Digest;

			pub const COUNT:usize = #Count;

			pub const ALL:&[(&str, &str)] = &[ #(#Pairs),* ];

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
		},

		&Header_Asset::Fn(Command_Header_Text::Const),
	)
}

/// The canonical acronym casing owner: mapping tables, boundary rule and
/// normalization shared by the command registry generator and Maintain's
/// naming validator.
pub mod Acronym;

use super::*;
