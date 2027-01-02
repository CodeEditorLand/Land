//! # Eliminate::Stage::TypeScript::Tests::ArrowReturnReduced: An arrow block body holding one return becomes a concise body.

#[test]
fn Fn() {
	let Out = Run(
		"export default (Bytes: Uint8Array): {\n\tbuffer: Uint8Array;\n\n\tbyteLength: number;\n} => {\n\treturn { buffer: Bytes, byteLength: Bytes.byteLength };\n};\n",
	)
	.expect("reduced");

	assert!(
		Out.contains("} => ({ buffer: Bytes, byteLength: Bytes.byteLength });"),
		"got: {Out}"
	);

	assert!(!Out.contains("return"), "got: {Out}");
}

use crate::Stage::TypeScript::{Tests::Support::Run::Fn as Run, *};
