//! # Syntactic::Test::Library::ast_rewrite_import_and_call_helpers: ast rewrite import and call helpers

#[test]
fn Fn() {
	let Source = "const result = await import(workbenchURL);\n\
		const Other = import( workbenchURL );\n\
		const Local = workbenchURL;\n";

	let Next = Rewrite::Import_Call::Fn(
		Source,
		"entry.js",
		"workbenchURL",
		"../main.js",
	)
	.expect("rewritten");

	assert_eq!(
		Next,
		"const result = await import(\"../main.js\");\n\
		 const Other = import( \"../main.js\" );\n\
		 const Local = workbenchURL;\n"
	);

	assert!(
		Rewrite::Import_Call::Fn(
			"const result = await import(otherURL);",
			"entry.js",
			"workbenchURL",
			"../main.js",
		)
		.is_err()
	);

	let Module = "import { A } from './a.js';\n\
		export * from './a.js';\n\
		const Local = './a.js';\n";

	let Next =
		Rewrite::Module::Source::Fn(Module, "entry.js", "./a.js", "./b.js")
			.expect("rewritten");

	assert_eq!(
		Next,
		"import { A } from './b.js';\n\
		 export * from './b.js';\n\
		 const Local = './a.js';\n"
	);

	let Calls = "const x = require('./old');\nconst y = other('./old');\n";

	let Next = Rewrite::Call::String_Argument::Fn(
		Calls, "entry.js", "require", 0, "./new",
	)
	.expect("rewritten");

	assert_eq!(
		Next,
		"const x = require(\"./new\");\nconst y = other('./old');\n"
	);

	let Arguments = "const x = register('a', 1);\nconst y = other(1);\n";

	let Next =
		Rewrite::Call::Argument::Fn(Arguments, "entry.js", "register", 1, "2")
			.expect("rewritten");

	assert_eq!(Next, "const x = register('a', 2);\nconst y = other(1);\n");
}

use Syntactic::TypeScript::Rewrite;
