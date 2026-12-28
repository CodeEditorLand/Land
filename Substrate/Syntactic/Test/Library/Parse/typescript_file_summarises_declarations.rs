//! # Syntactic::Test::Library::typescript_file_summarises_declarations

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

	assert_eq!(Summary.Language, "TypeScript");

	assert_eq!(Summary.Count("function"), 1);

	assert_eq!(Summary.Count("class"), 1);

	assert_eq!(Summary.Count("variable"), 1);

	assert_eq!(Summary.Imports, vec![String::from("./a"), String::from("./b")]);
}

use std::path::Path;

use crate::Support::Walk::Fn as Walk;
