//! # Eliminate::Stage::Emit::Form::Transform: transform by extension, then stamp

/// Transform by extension, then stamp provenance.
pub(super) fn Fn(
	At:&Path,

	Text:&str,

	Validate:Option<TypeScript::Validator::Type>,

	Producer:&str,
) -> Result::Type<String> {
	let Options = Options::Struct::Default();

	let FilePath = At.to_string_lossy();

	let Language = crate::Contract::Language::Of::Fn(At);

	let Done = match Language {
		Some(_) => {
			match Validate {
				Some(Check) => {
					crate::Stage::Source::Checked::Fn(
						Text,
						&FilePath,
						&Options,
						Check,
					)?
				},

				None => {
					crate::Stage::Source::Fn(Text, &FilePath, &Options)?
				},
			}
		},

		None => {
			match At.extension().and_then(|Each| Each.to_str()) {
				Some("md") => {
					Some(Hosted::Markdown::Table::Format::Fn(Text))
				},

				_ => None,
			}
		},
	};

	let Formed = Done.unwrap_or_else(|| Text.to_string());

	if At.extension().and_then(|Each| Each.to_str()) == Some("ts") {
		Syntactic::TypeScript::Validate::Gate::Fn(
			"Eliminate::Stage::Emit",
			&Formed,
			At,
		)
			.map_err(|Why| {
			crate::Contract::Error::Enum::Script {
				Path:At.display().to_string(),

				Source:Why,
			}
		})?;
	}

	Ok(super::Stamp::Fn(At, Formed, Producer, Language.is_some()))
}

use std::path::Path;

use crate::Contract::{Options, Result};
use crate::Stage::TypeScript;
