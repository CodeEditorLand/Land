//! # Kernel::Test::Fix::Zero_Max_Passes_Returns_Unsettled_With_The_Initial_State: zero limit
//!
//! ## Contract
//!
//! - A max of 0 returns `Unsettled` with pass count 0 and the initial state.

#[test]
fn Fn() {
	assert_eq!(
		Fix(7u32, 0, |Current, _Pass| Ok::<u32, String>(*Current + 1)),
		Err(Fix_Error::Unsettled { Passes: 0, State: 7 })
	);
}

use Kernel::Fix::{Error::FixErrorEnum as Fix_Error, Run::Fn as Fix};
