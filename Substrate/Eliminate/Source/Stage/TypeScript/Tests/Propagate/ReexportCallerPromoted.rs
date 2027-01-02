//! # Eliminate::Stage::TypeScript::Tests::ReexportCallerPromoted: A re-export barrel exposes the promoted export and its importer is awaited.

#[test]
fn Fn() {
	let Modules = vec![
		ModuleRow {
			Path: "/w/Origin.ts".to_string(),
			Text: "export function Load(Value: number): number {\n\treturn Value;\n}\n".to_string(),
		},
		ModuleRow {
			Path: "/w/Barrel.ts".to_string(),
			Text: "export { Load } from \"./Origin.js\";\n".to_string(),
		},
		ModuleRow {
			Path: "/w/Caller.ts".to_string(),
			Text: "import { Load } from \"./Barrel.js\";\n\nexport function Run(): number {\n\treturn Load(1);\n}\n".to_string(),
		},
	];

	let Promotions = vec![PromotionRow {
		Module: "/w/Origin.ts".to_string(),
		Export: "Load".to_string(),
	}];

	let Outcome::Updated(Rows) = Plan::Fn::Fn(&Modules, &Promotions, &[]) else {
		panic!("expected updated modules");
	};

	let Barrel = Rows.iter().find(|Each| Each.Path == "/w/Barrel.ts").expect("barrel");

	assert_eq!(Barrel.Text, "export { Load } from \"./Origin.js\";\n");

	let Caller = Rows.iter().find(|Each| Each.Path == "/w/Caller.ts").expect("caller");

	assert!(Caller.Text.contains("return await Load(1);"), "got: {}", Caller.Text);
}

use crate::Stage::TypeScript::Propagate::{
	Module::ModuleRow,
	Plan::{self, Outcome::Enum as Outcome, PromotionRow::Struct as PromotionRow},
};
