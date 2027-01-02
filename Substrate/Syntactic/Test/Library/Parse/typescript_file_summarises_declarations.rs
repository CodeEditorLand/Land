//! # Syntactic::Test::Library::typescript_file_summarises_declarations: typescript file summarises declarations

#[test]
fn Fn() {
	let Summary = Syntactic::TypeScript::Read::Fn::Fn(
		r#"
import { a } from "./a";

import * as b from "./b";

export function Alpha(): void {}

export class Beta {}

const Gamma = 1;

"#,
	)
	.expect("parses");

	assert_eq!(Summary.Body.Language, "TypeScript");

	assert_eq!(Syntactic::Summary::Type::Count::Fn(&Summary, "function"), 1);

	assert_eq!(Syntactic::Summary::Type::Count::Fn(&Summary, "class"), 1);

	assert_eq!(Syntactic::Summary::Type::Count::Fn(&Summary, "variable"), 1);

	assert_eq!(
		Summary.Body.Imports,
		vec![String::from("./a"), String::from("./b")]
	);
}

use std::path::Path;

use crate::Support::Walk::Fn as Walk;
