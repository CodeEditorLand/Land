//! # Test: the shared Console telemetry pipe
//!
//! ## Contract
//!
//! - Each test MUST toggle a process-global switch and restore it under one
//!   shared lock.
//! - Concurrent mutation of the switches MUST be refused; tests leave defaults
//!   as found.
//!
//! ## Limits
//!
//! - Serialised through the test lock.
//! - Telemetry tests only; no production code.

use std::{sync::Mutex, time::Duration};

use crate::Telemetry;

/// One lock for every test that reads or writes the process-global switches.
static Lock:Mutex<()> = Mutex::new(());

#[test]
fn set_controls_enabled() {
	let _Guard = R!(Locked(Lock));

	Telemetry::Set(true);

	assert!(Telemetry::Enabled());

	Telemetry::Set(false);

	assert!(!Telemetry::Enabled());
}

#[test]
fn endpoint_trims_and_refuses_empty() {
	let _Guard = R!(Locked(Lock));

	assert!(
		Telemetry::Set_Endpoint("  http://127.0.0.1:4318/  ").is_ok(),
		"a URL with padding and a trailing slash is accepted"
	);

	assert_eq!(Telemetry::Endpoint(), "http://127.0.0.1:4318");

	assert!(Telemetry::Set_Endpoint("   ").is_err());

	assert!(Telemetry::Set_Endpoint("").is_err());

	let _ = Telemetry::Set_Endpoint("http://127.0.0.1:4318");
}

#[test]
fn record_is_ignored_when_disabled() {
	let _Guard = R!(Locked(Lock));

	Telemetry::Set(false);

	let Before = Telemetry::Stats();

	Telemetry::Record("state", &[], Duration::from_millis(1), None);

	assert_eq!(
		Telemetry::Stats(),
		Before,
		"a disabled pipe records nothing and spawns nothing"
	);
}
