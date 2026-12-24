//! # Style::Blank::TypeScript::Tests::Fences_Import_Block: import fence
//!
//! ## Contract
//!
//! - A multiline `import { ... }` block is one statement: only the closing line
//!   earns a blank line.
//!
//! ## Limits
//!
//! - One import block only.

#[test]
fn Fn() {
	let Source = "import {\n\tA,\n\tB\n} from \"./x\";\nconst C = 1;\n";

	assert_eq!(
		Transform(Source),
		"import {\n\tA,\n\tB\n} from \"./x\";\n\nconst C = 1;\n"
	);
}

use crate::Blank::TypeScript::Transform::Fn as Transform;
