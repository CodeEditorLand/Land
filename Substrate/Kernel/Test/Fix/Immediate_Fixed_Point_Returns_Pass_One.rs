//! # Kernel::Test::Fix::Immediate_Fixed_Point_Returns_Pass_One: immediate fixed point
//!
//! ## Contract
//!
//! - An immediate fixed point returns pass count 1.

#[test]
fn Fn() {

	assert_eq!(
		Fix(0u32, 5, |Current, _Pass| Ok::<u32, String>(*Current)),

		Ok((0, 1))
	);
}

use Kernel::Fix::Run::Fn as Fix;
