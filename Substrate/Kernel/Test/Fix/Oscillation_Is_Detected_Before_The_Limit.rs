//! # Kernel::Test::Fix::Oscillation_Is_Detected_Before_The_Limit: oscillation
//!
//! ## Contract
//!
//! - A step cycle returns `Oscillates { Passes, State }` before the limit.

use Kernel::Fix::{
	Error::Enum as Fix_Error,
	Run::Fn as Fix,
};

#[test]
fn Fn() {
	assert_eq!(
		Fix(0u32, 5, |Current, _Pass| {
			Ok::<u32, String>(match Current {
				0 => 1,

				_ => 0,
			})
		}),
		Err(Fix_Error::Oscillates { Passes:2, State:0 })
	);
}
