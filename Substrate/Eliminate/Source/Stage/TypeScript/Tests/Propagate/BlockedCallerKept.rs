//! # Eliminate::Stage::TypeScript::Tests::BlockedCallerKept: Non-call, top-level, method, type, annotated-variable, namespace and export-star-as caller shapes block the promotion with its origin named.

#[test]
fn Fn() {
	let Origin = "/w/Origin.ts";

	let OriginText = "export function Load(Value: number): number {\n\treturn Value;\n}\n";

	let Promotions = vec![PromotionRow {
		Module: Origin.to_string(),
		Export: "Load".to_string(),
	}];

	let Cases: Vec<(&str, &str, &str)> = vec![
		(
			"/w/Value.ts",
			"import { Load } from \"./Origin.js\";\n\nexport const Handler = Load;\n",
			"value, not a direct call",
		),
		(
			"/w/Top.ts",
			"import { Load } from \"./Origin.js\";\n\nexport const Result = Load(1);\n",
			"outside a promotable function body",
		),
		(
			"/w/Method.ts",
			"import { Load } from \"./Origin.js\";\n\nexport class C {\n\tRun(): number {\n\t\treturn Load(1);\n\t}\n}\n",
			"outside a promotable function body",
		),
		(
			"/w/Type.ts",
			"import { Load } from \"./Origin.js\";\n\nexport type Handler = typeof Load;\n",
			"type position",
		),
		(
			"/w/Annotated.ts",
			"import { Load } from \"./Origin.js\";\n\nexport const Run: () => number = () => Load(1);\n",
			"explicit variable type annotation",
		),
		(
			"/w/Namespace.ts",
			"import * as O from \"./Origin.js\";\n\nexport function Run(): number {\n\treturn O.Load(1);\n}\n",
			"namespace import",
		),
	];

	for (Path, Text, Reason) in Cases {
		let Modules = vec![
			ModuleRow { Path: Origin.to_string(), Text: OriginText.to_string() },
			ModuleRow { Path: Path.to_string(), Text: Text.to_string() },
		];

		match Plan::Fn::Fn(&Modules, &Promotions, &[]) {
			Outcome::Blocked(Blockers) => {
				assert!(!Blockers.is_empty(), "{Path} must report a blocker");

				assert!(
					Blockers.iter().any(|Each| {
						Each.Origin.Module == Origin
							&& Each.Origin.Export == "Load"
							&& Each.Module == Path
					}),
					"{Path} must name its origin: {:?}",
					Blockers
				);

				assert!(
					Blockers.iter().any(|Each| Each.Reason.contains(Reason)),
					"{Path} reason must mention {Reason}: {:?}",
					Blockers
				);
			},

			Outcome::Updated(_) => panic!("{Path} must be blocked"),
		}
	}

	let StarModules = vec![
		ModuleRow { Path: Origin.to_string(), Text: OriginText.to_string() },
		ModuleRow {
			Path: "/w/Star.ts".to_string(),
			Text: "export * as O from \"./Origin.js\";\n".to_string(),
		},
	];

	match Plan::Fn::Fn(&StarModules, &Promotions, &[]) {
		Outcome::Blocked(Blockers) => {
			assert!(Blockers.iter().any(|Each| Each.Reason.contains("namespace re-export")));
		},

		Outcome::Updated(_) => panic!("export * as must be blocked"),
	}
}

use crate::Stage::TypeScript::Propagate::{
	Module::ModuleRow,
	Plan::{self, Outcome::Enum as Outcome, PromotionRow::Struct as PromotionRow},
};
