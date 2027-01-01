//! # Factory::Expand::Rewrite: rewrite every lexeme call
//!
//! ## Contract
//!
//! - `Fn(<Stream>, <Local>, <Global>, <Path>, <Provider>) -> Result<Stream,
//!   String>`: rewrites every lexeme call in a token stream and prunes `L!`
//!   blocks and `use Lexeme::L;` imports.
//!
//! ## Limits
//!
//! - Recurses into nested groups; a local lexicon must be loaded by name.

/// Rewrite every lexeme call in a token stream.
pub(super) fn Fn(
	Stream:Stream,

	Local:&BBTreeMap<String, Table>,

	Global:&Table,

	Path:&str,

	Provider:&dyn Provider::ProviderProvider,
) -> Result<Stream, String> {

	let Tokens:Vec<Pm_Tree> = Stream.into_iter().collect();

	let mut Output = Stream::new();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		if let Some((Start, End, Name, Group)) =
			super::CallAt::Fn(&Tokens, Index, Local)

		{
			Output.extend(To_Stream(
				&super::Bind::Expand::Fn(
					match Name.as_str() {
						"T" => Global,

						_ => {
							match Local.get(&Name) {
								Some(Each) => Each,

								None => {
									return Err(format!(
										"{Path}: local lexicon `{Name}` is not loaded"
									));
								},
							}
						},
					},

					&From_Group(&Group).Pieces,

					Provider,
				)
				.map_err(|Why| {
					format!("{Path}: {Name}! at token {Start}: {Why}")
				})?,
			));

			Index = End;

			continue;
		}

		if let Some(End) = super::ImportAt::Fn(&Tokens, Index) {
			Index = End;

			continue;
		}

		if let Some((_, End)) = super::LAt::Fn(&Tokens, Index) {
			Index = End;

			continue;
		}

		match &Tokens[Index] {
			Pm_Tree::Group(Group) => {
				let Inner = super::Rewrite::Fn(
					Group.stream(),

					Local,

					Global,

					Path,

					Provider,
				)?;

				let mut New = Pm_Group::new(
					match Group.delimiter() {
						Pm_Delimiter::Parenthesis => Pm_Delimiter::Parenthesis,

						Pm_Delimiter::Brace => Pm_Delimiter::Brace,

						Pm_Delimiter::Bracket => Pm_Delimiter::Bracket,

						Pm_Delimiter::None => Pm_Delimiter::None,
					},

					Inner,
				);

				New.set_span(Group.span());

				Output.extend(Some(Pm_Tree::Group(New)));
			},

			Each => Output.extend(Some(Each.clone())),
		}

		Index += 1;
	}

	Ok(Output)
}

use bbtree::unsync::BBTreeMap;

use proc_macro2::{
	Delimiter as Pm_Delimiter,
	Group as Pm_Group,
	TokenStream as Stream,
	TokenTree as Pm_Tree,
};

use Lexical::{
	Lexeme::Piece::Convert::{
		From_Group::Fn as From_Group,
		To_Stream::Fn as To_Stream,
	},
	Pipeline::Table::PipelineTable as Table,
};

use crate::Provider::Provider;
