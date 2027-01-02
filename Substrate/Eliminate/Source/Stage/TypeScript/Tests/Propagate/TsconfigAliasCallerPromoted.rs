//! # Eliminate::Stage::TypeScript::Tests::TsconfigAliasCallerPromoted: A tsconfig path alias resolves an importer and promotes its caller.

#[test]
fn Fn() {
	let Modules = vec![
		ModuleRow {
			Path: "/w/app/Source/Origin.ts".to_string(),
			Text: "export function Load(Value: number): number {\n\treturn Value;\n}\n".to_string(),
		},
		ModuleRow {
			Path: "/w/app/Main.ts".to_string(),
			Text: "import { Load } from \"@alias/Origin.js\";\n\nexport function Run(): number {\n\treturn Load(1);\n}\n".to_string(),
		},
	];

	let Aliases = Alias::Tsconfig(
		r#"{"compilerOptions":{"paths":{"@alias/*":["./Source/*"]}}}"#,
		"/w/app",
	);

	let Promotions = vec![PromotionRow {
		Module: "/w/app/Source/Origin.ts".to_string(),
		Export: "Load".to_string(),
	}];

	let Outcome::Updated(Rows) = Plan::Fn::Fn(&Modules, &Promotions, &Aliases) else {
		panic!("expected updated modules");
	};

	let Caller = Rows.iter().find(|Each| Each.Path == "/w/app/Main.ts").expect("caller");

	assert!(Caller.Text.contains("return await Load(1);"), "got: {}", Caller.Text);
}

use crate::Stage::TypeScript::Propagate::{
	Alias,
	Module::ModuleRow,
	Plan::{self, Outcome::Enum as Outcome, PromotionRow::Struct as PromotionRow},
};
