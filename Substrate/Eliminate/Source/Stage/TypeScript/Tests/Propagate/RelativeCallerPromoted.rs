//! # Eliminate::Stage::TypeScript::Tests::RelativeCallerPromoted: A promoted export's relative importer call is awaited and its exported caller becomes async Promise.

#[test]
fn Fn() {
	let Modules = vec![
		ModuleRow {
			Path: "/w/Origin.ts".to_string(),
			Text: "export function Load(Value: number): number {\n\treturn Value;\n}\n".to_string(),
		},
		ModuleRow {
			Path: "/w/Caller.ts".to_string(),
			Text: "import { Load } from \"./Origin.js\";\n\nexport function Run(): number {\n\treturn Load(1) + 1;\n}\n".to_string(),
		},
	];

	let Promotions = vec![PromotionRow {
		Module: "/w/Origin.ts".to_string(),
		Export: "Load".to_string(),
	}];

	let Outcome::Updated(Rows) = Plan::Fn::Fn(&Modules, &Promotions, &[]) else {
		panic!("expected updated modules");
	};

	let Caller = Rows.iter().find(|Each| Each.Path == "/w/Caller.ts").expect("caller");

	assert!(
		Caller.Text.contains("export async function Run(): Promise<number>"),
		"got: {}",
		Caller.Text
	);

	assert!(
		Caller.Text.contains("return (await Load(1)) + 1;"),
		"got: {}",
		Caller.Text
	);
}

use crate::Stage::TypeScript::Propagate::{
	Module::ModuleRow,
	Plan::{self, Outcome::Enum as Outcome, PromotionRow::Struct as PromotionRow},
};
