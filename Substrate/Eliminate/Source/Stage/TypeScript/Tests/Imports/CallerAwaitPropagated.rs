//! # Eliminate::Stage::TypeScript::Tests::CallerAwaitPropagated: A promoted function's local callers gain await and their own async Promise signature, and an export-list binding is an external boundary.

#[test]
fn Fn() {
	let Out = Run(concat!(
		"import Mod from \"./Mod.js\";\n\n",
		"export function Load(Value: number): number {\n",
		"\treturn Mod(Value);\n",
		"}\n\n",
		"export function Run(): number {\n",
		"\treturn Load(1) + 1;\n",
		"}\n",
	))
	.expect("converted");

	assert!(
		Out.contains("export async function Load(Value: number): Promise<number> {"),
		"got: {Out}"
	);

	assert!(
		Out.contains("return (await import(\"./Mod.js\")).default(Value);"),
		"got: {Out}"
	);

	assert!(
		Out.contains("export async function Run(): Promise<number> {"),
		"got: {Out}"
	);

	assert!(Out.contains("return (await Load(1)) + 1;"), "got: {Out}");

	assert!(!Out.contains("import Mod"), "got: {Out}");

	let Exported = Run(concat!(
		"import Mod from \"./Mod.js\";\n\n",
		"const Load = (Value: number): number => Mod(Value);\n\n",
		"export { Load };\n",
	))
	.expect("converted");

	assert!(
		Exported.contains("const Load = async (Value: number): Promise<number> =>"),
		"got: {Exported}"
	);

	assert!(
		Exported.contains("(await import(\"./Mod.js\")).default(Value)"),
		"got: {Exported}"
	);

	assert!(Exported.contains("export { Load };"), "got: {Exported}");
}

use crate::Stage::TypeScript::{Tests::Support::Run::Fn as Run, *};