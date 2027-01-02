//! # Eliminate::Stage::TypeScript::Tests::DefaultInitializerShapes: Call, object, array, template, arrow, function, class, typed, sequence and multi-declarator initializers inline soundly.

#[test]
fn Fn() {
	let Call = Run("const X = Make();\n\nexport default X;\n").expect("call");

	assert!(Call.contains("export default Make();"), "got: {Call}");

	assert!(!Call.contains("const X"), "got: {Call}");

	let Object = Run("const X = {\n\tA: 1,\n};\n\nexport default X;\n").expect("object");

	assert!(Object.contains("export default {\n\tA: 1,\n};"), "got: {Object}");

	let Array = Run("const X = [1, 2];\n\nexport default X;\n").expect("array");

	assert!(Array.contains("export default [1, 2];"), "got: {Array}");

	let Template = Run("const X = `value`;\n\nexport default X;\n").expect("template");

	assert!(Template.contains("export default `value`;"), "got: {Template}");

	let Arrow = Run(concat!(
		"const X = (A: number): number => {\n\treturn A + 1;\n};\n\n",
		"export default X;\n",
	))
	.expect("arrow");

	assert!(
		Arrow.contains("export default (A: number): number => A + 1;"),
		"got: {Arrow}"
	);

	let Function = Run(concat!(
		"const X = function (): number {\n\tconst Y = 1;\n\treturn Y;\n};\n\n",
		"export default X;\n",
	))
	.expect("function");

	assert!(
		Function.contains("export default (function (): number {\n\tconst Y = 1;\n\treturn Y;\n});"),
		"got: {Function}"
	);

	let Class = Run(concat!(
		"const X = class {\n\tRead(): number {\n\t\treturn 1;\n\t}\n};\n\n",
		"export default X;\n",
	))
	.expect("class");

	assert!(
		Class.contains("export default (class {\n\tRead(): number {\n\t\treturn 1;\n\t}\n});"),
		"got: {Class}"
	);

	let Typed = Run("const X: number = 1;\n\nexport default X;\n").expect("typed");

	assert!(Typed.contains("export default (1 satisfies number);"), "got: {Typed}");

	let Sequence = Run("const X = (First(), Second());\n\nexport default X;\n").expect("sequence");

	assert!(
		Sequence.contains("export default (First(), Second());"),
		"got: {Sequence}"
	);

	let Multi = Run("const A = 1, B = Make();\n\nexport default B;\n").expect("multi");

	assert!(Multi.contains("const A = 1;"), "got: {Multi}");

	assert!(Multi.contains("export default Make();"), "got: {Multi}");

	assert!(!Multi.contains("const A = 1, B"), "got: {Multi}");
}

use crate::Stage::TypeScript::{Tests::Support::Run::Fn as Run, *};