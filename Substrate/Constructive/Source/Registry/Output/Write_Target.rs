//! # Constructive::Registry::Output::Write_Target: write one expanded registry file

/// Write the expanded form into `Target` (`OUT_DIR/Expanded/<File>`): the
/// final expansion the compiler builds from the template in `Generated/`.
pub(in crate::Registry) fn Fn(File:&str, Text:&str) -> Result<(), String> {

	Eliminate::Stage::Emit::Write(
		&Path::new(
			&Hosted::Environment::Typed::ReadOutDirectory()
				.ok_or_else(|| "OUT_DIR is not set".to_string())?,
		)
		.join("Expanded")
		.join(File),

		Text,

		Producer,
	)
	.map(|_| ())
	.map_err(|Each| Each.to_string())
}

use std::path::Path;

use super::super::Contract::Producer::Const as Producer;
