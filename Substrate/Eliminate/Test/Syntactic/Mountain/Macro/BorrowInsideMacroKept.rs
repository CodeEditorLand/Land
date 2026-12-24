//! # Eliminate::Test::Syntactic::BorrowInsideMacroKept: Assert an impure binding borrowed inside a macro call is unchanged: the
//!
//! macro's tokens are flat, so the borrow is recognised by `&` next to the
//! read and the temporary is never spliced into the borrow.

#[test]
fn Fn() {
	assert_unchanged(
		r#"fn Fn(Root: &Path) -> Result<(), String> {
            let Parsed = Read(&Root.join(SOURCE))?;
            let Function = M!(Take_Some_Or(Function::Fn(&Parsed, "Fn"), Each, {
                return Err("no Fn".into());
            }));
            let _ = Function;
            Ok(())
        }"#,
	);
}

use Eliminate::Contract::Options;
use Eliminate::Transform;

use crate::Support::Transform::Fn as transform;
use crate::Support::TransformWith::Fn as transform_with;
use crate::Support::Norm::Fn as norm;
use crate::Support::AssertEliminates::Fn as assert_eliminates;
use crate::Support::AssertUnchanged::Fn as assert_unchanged;
