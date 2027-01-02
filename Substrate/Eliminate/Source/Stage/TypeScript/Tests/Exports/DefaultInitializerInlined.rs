//! # Eliminate::Stage::TypeScript::Tests::DefaultInitializerInlined: The TextEncoderInstance shape inlines its initializer into the default export and keeps its leading JSDoc and blank line.

#[test]
fn Fn() {
	let Out = Run(concat!(
		"/**\n",
		" * # Rest/Configuration/Source/Rewrite/Polyfill/IPCRenderer/Value/TextEncoderInstance.ts: encoder shared by `SerializeIPC`.\n",
		" *\n",
		" * @module Rewrite/Polyfill/IPCRenderer/Value/TextEncoderInstance\n",
		" */\n\n",
		"/** Encoder shared by `SerializeIPC`. */\n",
		"const TextEncoderInstance = new TextEncoder();\n\n",
		"export default TextEncoderInstance;\n",
	))
	.expect("inlined");

	assert!(
		Out.contains("/** Encoder shared by `SerializeIPC`. */\n\nexport default new TextEncoder();\n"),
		"got: {Out}"
	);

	assert!(!Out.contains("const TextEncoderInstance"), "got: {Out}");

	assert!(
		Out.contains(" * @module Rewrite/Polyfill/IPCRenderer/Value/TextEncoderInstance\n */\n\n"),
		"got: {Out}"
	);
}

use crate::Stage::TypeScript::{Tests::Support::Run::Fn as Run, *};