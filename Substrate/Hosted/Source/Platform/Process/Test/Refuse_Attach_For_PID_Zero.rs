//! # Hosted::Platform::Process::Test::Refuse_Attach_For_PID_Zero: refuse attach for PID zero

#[test]
fn Fn() {
	assert!(
		Lease::Attach(0, Policy::Owned, Duration::from_millis(10)).is_err()
	);

	assert!(
		Lease::Attach(0, Policy::Detached, Duration::from_millis(10))
			.is_err()
	);
}

use std::time::Duration;

use crate::Platform::Process::Ownership::Lease::Struct as Lease;
use crate::Platform::Process::Ownership::Policy::Enum as Policy;
