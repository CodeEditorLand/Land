//! # Lexical::Pipeline::Table::Check_Declaration: Check_Declaration

/// Refuse panic-prone tokens inside a lexeme body.
///
/// A lexicon is the one place that may not reintroduce `.expect(`,
/// `.unwrap(`, `panic!`, `todo!`, `unimplemented!` or `unreachable!`: a
/// refusal is returned by the expander instead. The explicit `Fatal` and
/// `Invariant` declarations are the only allowlisted names.
pub(in crate::Pipeline::Table) fn Fn(Each: &Declaration) -> Result<(), String> {
	if matches!(Each.Body.Name.as_str(), "Fatal" | "Invariant") {
		return Ok(());
	}

	match &Each.Body.Body {
		Body::Template(Pieces) => Check_Panic(&Each.Body.Name, Pieces),

		Body::Pipe(Steps) => {
			for Step in Steps {
				for Argument in &Step.Argument {
					Check_Panic(&Each.Body.Name, Argument)?;
				}
			}

			Ok(())
		},
	}
}

use crate::{
	Declare::Block::{
		Body::BlockBodyEnumType as Body,
		Declaration::BlockDeclaration as Declaration,
	},
	Pipeline::Table::Check_Panic::Fn as Check_Panic,
};
