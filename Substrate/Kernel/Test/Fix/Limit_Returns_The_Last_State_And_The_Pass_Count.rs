//! # Kernel::Test::Fix::Limit_Returns_The_Last_State_And_The_Pass_Count: pass limit
//!
//! ## Contract
//!
//! - Reaching the pass limit returns `Unsettled { Passes, State }` with the
//!   last state and pass count.

#[test]
fn Fn() {

	assert_eq!(
		Fix(0u32, 3, |Current, _Pass| Ok::<u32, String>(*Current + 1)),

		Err(Fix_Error::Unsettled { Passes:3, State:3 })
	);
}

use Kernel::Fix::{Error::FixErrorEnum as Fix_Error, Run::Fn as Fix};
