//! # Kernel::Test::Fix::Settles_When_The_Step_Returns_The_Same_State: settling
//!
//! ## Contract
//!
//! - `Fix` stops when the step returns the same state and reports `Ok((<State>,
//!   <Passes>))`.

#[test]
fn Fn() {

	assert_eq!(
		Fix(0u32, 5, |Current, _Pass| Ok::<u32, String>((*Current + 1).min(3))),

		Ok((3, 4))
	);
}

use Kernel::Fix::Run::Fn as Fix;
