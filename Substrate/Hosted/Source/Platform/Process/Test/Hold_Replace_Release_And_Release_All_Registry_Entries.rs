//! # Hosted::Platform::Process::Test::Hold_Replace_Release_And_Release_All_Registry_Entries: hold, replace, release and release-all registry entries

#[test]
fn Fn() {
	// Names are unique to this test process.
	let Detached_One = Lease::Attach(
		std::process::id(),
		Policy::Detached,
		Duration::from_millis(10),
	)
	.expect("detached lease");

	assert!(Registry::Hold::Fn("hosted-test-one", Detached_One).is_none());

	assert!(Registry::Has::Fn("hosted-test-one"));

	assert_eq!(Registry::PID::Fn("hosted-test-one"), Some(std::process::id()));

	let Detached_Two = Lease::Attach(
		std::process::id(),
		Policy::Detached,
		Duration::from_millis(10),
	)
	.expect("replacement detached lease");

	let Previous = Registry::Hold::Fn("hosted-test-one", Detached_Two);

	assert!(Previous.is_some());

	drop(Previous);

	assert!(Registry::Release::Fn("hosted-test-one"));

	assert!(!Registry::Release::Fn("hosted-test-one"));

	assert!(!Registry::Has::Fn("hosted-test-one"));

	let Another = Lease::Attach(
		std::process::id(),
		Policy::Detached,
		Duration::from_millis(10),
	)
	.expect("detached lease");

	Registry::Hold::Fn("hosted-test-two", Another);

	let Guarded = Lease::Attach(
		std::process::id(),
		Policy::Detached,
		Duration::from_millis(10),
	)
	.expect("detached lease");

	Registry::Hold::Fn("hosted-test-pid", Guarded);

	assert!(!Registry::Release_PID::Fn(
		"hosted-test-pid",
		std::process::id() + 1
	));

	assert!(Registry::Has::Fn("hosted-test-pid"));

	assert!(Registry::Release_PID::Fn("hosted-test-pid", std::process::id()));

	assert!(!Registry::Has::Fn("hosted-test-pid"));

	assert_eq!(Registry::Release_All::Fn(), 1);

	assert_eq!(Registry::Release_All::Fn(), 0);
}

use std::time::Duration;

use crate::Platform::Process::Ownership::Lease::Struct as Lease;
use crate::Platform::Process::Ownership::Policy::Enum as Policy;
use crate::Platform::Process::Ownership::Registry;
