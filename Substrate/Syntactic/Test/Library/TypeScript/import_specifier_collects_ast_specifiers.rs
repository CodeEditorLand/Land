//! # Syntactic::Test::Library::TypeScript::import_specifier_collects_ast_specifiers: `Rewrite::Import_Specifier::Fn` MUST collect static, side-effect, re-export, dynamic-import, `require()` and `importAMDNodeModule()` specifiers in source order
//!
//! ## Contract
//!
//! - `Rewrite::Import_Specifier::Fn` MUST collect static imports, side-effect
//!   imports, re-exports, literal dynamic imports, literal `require()` and
//!   literal `importAMDNodeModule()` specifiers in source order.
//! - It MUST ignore specifier-shaped text in comments, string literals and
//!   computed specifiers.

#[test]
fn Fn() {
	let Source = "import { A } from './a.js';\n\
		import './side-effect.css';\n\
		export * from './star.js';\n\
		export { B } from './b.js';\n\
		const Dynamic = await import(\"./dynamic.js\");\n\
		const Required = require('./required.cjs');\n\
		const AMD = importAMDNodeModule('@scope/amd', 'x');\n\
		const Decoy = \"import x from './decoy.js'; require('./decoy2.js')\";\n\
		// import x from './comment.js';\n\
		const Computed = import(name);\n";

	let Specifiers = Rewrite::Import_Specifier::Fn(
		Source,
		std::path::Path::new("Fixture.mjs"),
	);

	assert_eq!(
		Specifiers,
		vec![
			"./a.js",
			"./side-effect.css",
			"./star.js",
			"./b.js",
			"./dynamic.js",
			"./required.cjs",
			"@scope/amd",
		],
		"only AST-located literal specifiers are collected"
	);
}

use Syntactic::TypeScript::Rewrite;
