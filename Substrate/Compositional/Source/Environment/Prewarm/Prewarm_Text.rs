//! # Environment::Prewarm::Prewarm_Text: Prewarm_Text

/// Render the generated environment snapshot data module for the resolved
/// `Scope::Baked` build-only rows: only `pub const ALL: &[(&str, &str)] =
/// &[...]`. The resolver (`Get`, `Resolve`, `Expand`, `Tiers`) is owned by
/// `Hosted::Environment::Baked::Snapshot`, which the consuming crate binds to
/// `ALL`. The body is tokens rendered through
/// `Compositional::Build::Render::Fn` (`quote!` + `prettyplease`), never string
/// concatenation.
pub fn Fn(
	Environment: &BBTreeMap<String, String>,

	Discovered: &BBTreeSet<String>,
) -> String {
	let Rows = Prewarm_Rows(Environment, Discovered);

	let Pairs = Rows.iter().map(|(Key, Value)| quote! { (#Key, #Value) });

	let Tokens = quote! {
		pub const ALL:&[(&str, &str)] = &[ #(#Pairs),* ];
	};

	let Body = match crate::Build::Render::Fn(Tokens) {
		Ok(Body) => Body,

		Err(Cause) => format!("compile_error!({Cause:?});\n"),
	};

	let Header =
		Hosted::Markdown::Block::FenceBody::Fn(Environment_Header_Text);

	format!("{Header}{Body}")
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use quote::quote;

use crate::{
	Build::Build::BuildBuild as Build,
	Environment::{
		Prewarm::Prewarm_Rows::Fn as Prewarm_Rows,
		Root::Environment_Header_Text::Const as Environment_Header_Text,
	},
};
