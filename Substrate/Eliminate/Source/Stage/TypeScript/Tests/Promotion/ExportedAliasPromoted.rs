//! # Eliminate::Stage::TypeScript::Tests::ExportedAliasPromoted: An exported local arrow alias that became async is reported by its exported name.

#[test]
fn Fn() {
	let Promoted = crate::Stage::TypeScript::Promotion::Fn(
		"const Load = (Value: number): number => Value;\nexport { Load };\n",
		"const Load = async (Value: number): Promise<number> => Value;\nexport { Load };\n",
		"Test.ts",
	)
	.expect("promoted");

	assert_eq!(Promoted, vec!["Load".to_string()]);
}