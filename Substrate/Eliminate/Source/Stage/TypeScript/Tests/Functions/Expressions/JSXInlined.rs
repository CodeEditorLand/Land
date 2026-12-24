//! # Eliminate::Stage::TypeScript::Tests::JSXInlined: A JSX element used once is inlined in a `.tsx` file.

#[test]
fn Fn() {
	let Out = crate::Stage::TypeScript::Fn::Fn(
		"const Element = <div />;\nexport const View = Element;\n",
		"Test.tsx",
		&crate::Contract::Options::Struct::Default(),
	)
	.expect("transform")
	.0
	.expect("inlined");

	assert!(Out.contains("export const View = <div />;"), "got: {Out}");
}

use crate::Stage::TypeScript::*;

use crate::Stage::TypeScript::Tests::Support::Run::Fn as Run;
