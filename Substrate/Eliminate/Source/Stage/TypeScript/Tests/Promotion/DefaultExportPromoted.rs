//! # Eliminate::Stage::TypeScript::Tests::DefaultExportPromoted: A default-export arrow that became async is reported as the default promotion, and an already async one is not.

#[test]
fn Fn() {
	let Promoted = crate::Stage::TypeScript::Promotion::Fn(
		"export default (Value: number): number => Value;\n",
		"export default async (Value: number): Promise<number> => Value;\n",
		"Test.ts",
	)
	.expect("promoted");

	assert_eq!(Promoted, vec!["default".to_string()]);

	let Unchanged = crate::Stage::TypeScript::Promotion::Fn(
		"export default async (Value: number): Promise<number> => Value;\n",
		"export default async (Value: number): Promise<number> => Value;\n",
		"Test.ts",
	)
	.expect("unchanged");

	assert!(Unchanged.is_empty());
}