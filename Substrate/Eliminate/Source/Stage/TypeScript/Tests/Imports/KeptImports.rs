//! # Eliminate::Stage::TypeScript::Tests::KeptImports: Top-level, shorthand, constructor, named, method and declared-type uses keep the static import.

#[test]
fn Fn() {
	assert!(
		Run("import Mod from \"./Mod.js\";\n\nexport const Out = Mod();\n")
			.is_none(),

		"top-level use must keep the import"
	);

	assert!(
		Run("import Mod from \"./Mod.js\";\n\nexport const Out = { Mod };\n")
			.is_none(),

		"shorthand property use must keep the import"
	);

	assert!(
		Run(concat!(
			"import Mod from \"./Mod.js\";\n\n",
			"export function Use(): number {\n\treturn Mod();\n}\n\n",
			"export const X = new Use();\n",
		))
		.is_none(),

		"constructed caller must keep the import"
	);

	assert!(
		Run(concat!(
			"import { Mod } from \"./Mod.js\";\n\n",
			"export function Use(): number {\n\treturn Mod();\n}\n",
		))
		.is_none(),

		"named import must be kept"
	);

	assert!(
		Run(concat!(
			"import Mod from \"./Mod.js\";\n\n",
			"export class C {\n\tGet(): number {\n\t\treturn Mod();\n\t}\n}\n",
		))
		.is_none(),

		"method use must keep the import"
	);

	assert!(
		Run(concat!(
			"import Mod from \"./Mod.js\";\n\n",
			"const Load: (Value: number) => number = (Value: number): number => {\n",
			"\tif (Value) return Mod(Value);\n\treturn Mod(0);\n};\n",
			"const First = Load(1);\nconst Second = Load(2);\n",
		))
		.is_none(),

		"declared variable function type must keep the import"
	);
}

use crate::Stage::TypeScript::{Tests::Support::Run::Fn as Run, *};