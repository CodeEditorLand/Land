//! # Constructive::Emit::Verify::Verify_Protocol_Authority: compare a protocol copy with its owner

/// Compare a shipped protocol copy against its owner checkout when present.
pub fn Fn(
	Directives: &mut Build,

	Local: &Path,

	Owner: &Path,
) -> Result<(), String> {
	if !Owner.exists() {
		Directives.Warn(
			"Vine is not checked out beside Mountain; `Proto/Vine.proto` was \
			 not verified against its owner",
		);

		return Ok(());
	}

	match std::fs::read(Local).map_err(|Why| Why.to_string())?
		== std::fs::read(Owner).map_err(|Why| Why.to_string())?
	{
		true => {
			Directives.Watch_Existing(&Owner.display().to_string());

			Ok(())
		},

		false => {
			Err("`Proto/Vine.proto` differs from `../Vine/Proto/Vine.proto`: \
			     Vine owns the schema and Mountain ships a copy. Copy the \
			     owner's bytes instead of editing the copy here."
				.into())
		},
	}
}

use std::path::Path;

use Compositional::Build::Build::BuildBuild as Build;
