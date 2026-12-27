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

//! Schema index: declares the test leaves under `Test/`; each leaf owns one
//! test.

#[path = "Test/set_controls_enabled.rs"]
pub mod set_controls_enabled;

#[path = "Test/endpoint_trims_and_refuses_empty.rs"]
pub mod endpoint_trims_and_refuses_empty;

#[path = "Test/record_is_ignored_when_disabled.rs"]
pub mod record_is_ignored_when_disabled;

#[path = "Test/post_resolves_hostname_endpoint.rs"]
pub mod post_resolves_hostname_endpoint;

#[path = "Test/post_refuses_unresolvable_and_unreachable_endpoints.rs"]
pub mod post_refuses_unresolvable_and_unreachable_endpoints;

#[path = "Test/post_refuses_non_success_status.rs"]
pub mod post_refuses_non_success_status;

#[path = "Test/app_data_prefix_selects_mountain_entry.rs"]
pub mod app_data_prefix_selects_mountain_entry;

#[path = "Test/metric_emits_otlp_payload.rs"]
pub mod metric_emits_otlp_payload;

#[path = "Test/Support.rs"]
pub mod Support;
