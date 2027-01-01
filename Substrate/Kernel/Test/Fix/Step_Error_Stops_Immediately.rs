//! # Kernel::Test::Fix::Step_Error_Stops_Immediately: step error
//!
//! ## Contract
//!
//! - A step error stops immediately and returns `Step(<Text>)`.

#[test]
fn Fn() {

	assert_eq!(
		Fix(0u32, 5, |Current, Pass| -> Result<u32, String> {
			if Pass == 2 {
				return Err(String::from("boom"));
			}

			Ok(*Current + 1)
		}),

		Err(Fix_Error::Step(String::from("boom")))
	);
}

use Kernel::Fix::{Error::FixErrorEnum as Fix_Error, Run::Fn as Fix};
