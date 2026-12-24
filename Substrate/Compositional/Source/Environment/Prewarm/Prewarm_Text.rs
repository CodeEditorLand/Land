//! # Environment::Prewarm::Prewarm_Text: Prewarm_Text

/// Render the generated `Environment.rs` module text for the resolved rows:
/// `ALL`, `Get`, `Resolve` (recursive over `${Key}` / `$Key` references, env
/// first then the table at each level, depth-guarded at 16) and `Tiers`. The
/// body is tokens rendered through `Compositional::Build::Render::Fn` (`quote!` +
/// `prettyplease`), never string concatenation.
pub fn Fn(
	Environment:&BBTreeMap<String, String>,

	Discovered:&BBTreeSet<String>,
) -> String {
	let Rows = Prewarm_Rows(Environment, Discovered);

	let Pairs = Rows.iter().map(|(Key, Value)| quote! { (#Key, #Value) });

	let Tokens = quote! {
		pub const ALL:&[(&str, &str)] = &[ #(#Pairs),* ];

		pub fn Get(Key:&str) -> Option<&'static str> {
			ALL.iter().find(|(Each, _)| *Each == Key).map(|(_, Value)| *Value)
		}

		/// Resolve a key: the process environment first, then the generated
		/// table, then every `${Key}` / `$Key` reference in the value
		/// recursively (multi-pass, env first at each level, depth-guarded at
		/// 16 so a cycle yields the reference unexpanded instead of looping).
		pub fn Resolve(Key:&str) -> Option<String> {
			Resolve_Depth(Key, 0)
		}

		fn Resolve_Depth(Key:&str, Depth:u8) -> Option<String> {
			if Depth > 16 {
				return None;
			}

			let Value = std::env::var(Key)
				.ok()
				.or_else(|| Get(Key).map(|Each| Each.to_string()))?;

			Some(Expand(&Value, Depth))
		}

		fn Expand(Value:&str, Depth:u8) -> String {
			let mut Out = Hosted::Text::Builder::Struct::New();

			let mut Rest = Value;

			while let Some(At) = Rest.find('$') {
				Out.Text(&Rest[..At]);

				let After = &Rest[At + 1..];

				let (Name, Next) = match After.strip_prefix('{') {
					Some(Body) => match Body.find('}') {
						Some(End) => (Body[..End].to_string(), &Body[End + 1..]),

						None => (String::new(), After),
					},

					None => {
						let Len = After
							.bytes()
							.take_while(|Each| {
								Each.is_ascii_alphanumeric() || *Each == b'_'
							})
							.count();

						(After[..Len].to_string(), &After[Len..])
					},
				};

				if Name.is_empty() {
					Out.Char('$');

					Rest = After;

					continue;
				}

				match Resolve_Depth(&Name, Depth + 1) {
					Some(Resolved) => {
						Out.Text(&Resolved);
					}

					None => {
						Out.Char('$');

						Out.Text(&Name);
					},
				}

				Rest = Next;
			}

			Out.Text(Rest);

			Out.Finish()
		}

		pub fn Tiers() -> impl Iterator<Item = (&'static str, &'static str)> {
			ALL.iter().copied().filter(|(Key, _)| Key.starts_with("Tier"))
		}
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

use crate::Build::Build::Struct as Build;

use crate::Environment::Root::Environment_Header_Text::Const as Environment_Header_Text;
use crate::Environment::Resolve::Resolve::Fn as Resolve;
use crate::Environment::Prewarm::Prewarm_Rows::Fn as Prewarm_Rows;
