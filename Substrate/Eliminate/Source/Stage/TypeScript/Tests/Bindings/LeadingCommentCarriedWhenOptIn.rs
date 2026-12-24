//! # Eliminate::Stage::TypeScript::Tests::LeadingCommentCarriedWhenOptIn: A leading comment block is carried to the read's line when
//!
//! `InlineComments` is set.

#[test]
fn Fn() {
	assert_eq!(
		crate::Stage::TypeScript::Fn::Fn(
			"// why\nconst X = 5;\nexport const Y = X;\n",
			"Test.ts",
			&crate::Contract::Options::Struct {
				InlineComments:true,

				..crate::Contract::Options::Struct::Default()
			}
		)
		.expect("transform")
		.0
		.expect("inlined"),
		"// why\nexport const Y = 5;\n"
	);
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
