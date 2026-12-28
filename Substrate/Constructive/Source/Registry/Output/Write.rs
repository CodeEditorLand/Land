//! # Constructive::Registry::Output::Write: write one generated registry file

/// Write a generated file to `Dir` when given (a source-tree `Generated`
/// directory), else to `OUT_DIR`.
pub fn Fn(File:&str, Text:&str, Dir:Option<&Path>) -> Result<(), String> {

	Eliminate::Stage::Emit::Write(
		&(match Dir {
			Some(Dir) => Dir.join(File),

			None => {
				Path::new(
					&Hosted::Environment::Typed::ReadOutDirectory()
						.ok_or_else(|| "OUT_DIR is not set".to_string())?,
				)
				.join(File)
			},
		}),

		Text,

		Producer,
	)
	.map(|_| ())
	.map_err(|Each| Each.to_string())
}

use std::path::Path;

use super::super::Contract::Producer::Const as Producer;
