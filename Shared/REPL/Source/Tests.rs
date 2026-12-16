//! Tests for the shared REPL telemetry pipe.
//!
//! The pipe's switches are process-global, so the tests take one lock and run
//! one at a time; each restores the switch it changed.

use std::{
	sync::Mutex,
	time::Duration,
};

use crate::Telemetry;

/// One lock for every test that reads or writes the process-global switches.
static Lock:Mutex<()> = Mutex::new(());

#[test]
fn set_controls_enabled() {
	let _Guard = Lock.lock().unwrap_or_else(|Each| Each.into_inner());

	Telemetry::Set(true);

	assert!(Telemetry::Enabled());

	Telemetry::Set(false);

	assert!(!Telemetry::Enabled());
}

#[test]
fn endpoint_trims_and_refuses_empty() {
	let _Guard = Lock.lock().unwrap_or_else(|Each| Each.into_inner());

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
	let _Guard = Lock.lock().unwrap_or_else(|Each| Each.into_inner());

	Telemetry::Set(false);

	let Before = Telemetry::Stats();

	Telemetry::Record("state", &[], Duration::from_millis(1), None);

	assert_eq!(
		Telemetry::Stats(),
		Before,
		"a disabled pipe records nothing and spawns nothing"
	);
}
