//! # Eliminate::Stage::TypeScript::Tests::TransitiveCallerPromoted: Promotion propagates through exported caller functions across three modules.

#[test]
fn Fn() {
	let Modules = vec![
		ModuleRow {
			Path: "/w/Origin.ts".to_string(),
			Text: "export function Load(Value: number): number {\n\treturn Value;\n}\n".to_string(),
		},
		ModuleRow {
			Path: "/w/Middle.ts".to_string(),
			Text: "import { Load } from \"./Origin.js\";\n\nexport function Relay(Value: number): number {\n\treturn Load(Value);\n}\n".to_string(),
		},
		ModuleRow {
			Path: "/w/Entry.ts".to_string(),
			Text: "import { Relay } from \"./Middle.js\";\n\nexport function Start(): number {\n\treturn Relay(1);\n}\n".to_string(),
		},
	];

	let Promotions = vec![PromotionRow {
		Module: "/w/Origin.ts".to_string(),
		Export: "Load".to_string(),
	}];

	let Outcome::Updated(Rows) = Plan::Fn::Fn(&Modules, &Promotions, &[]) else {
		panic!("expected updated modules");
	};

	let Middle = Rows.iter().find(|Each| Each.Path == "/w/Middle.ts").expect("middle");

	assert!(
		Middle.Text.contains("export async function Relay(Value: number): Promise<number>"),
		"got: {}",
		Middle.Text
	);

	assert!(Middle.Text.contains("return await Load(Value);"), "got: {}", Middle.Text);

	let Entry = Rows.iter().find(|Each| Each.Path == "/w/Entry.ts").expect("entry");

	assert!(
		Entry.Text.contains("export async function Start(): Promise<number>"),
		"got: {}",
		Entry.Text
	);

	assert!(Entry.Text.contains("return await Relay(1);"), "got: {}", Entry.Text);
}

use crate::Stage::TypeScript::Propagate::{
	Module::ModuleRow,
	Plan::{self, Outcome::Enum as Outcome, PromotionRow::Struct as PromotionRow},
};
