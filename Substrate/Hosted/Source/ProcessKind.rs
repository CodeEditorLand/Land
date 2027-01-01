//! # Hosted::ProcessKind: event row process-kind classification
//!
//! ## Contract
//!
//! - `Fn(<Port>, <Flow>) -> &'static str`: classifies one event row by its
//!   `Port` and `Flow`: `RPC` (`ExtHostRPC/*`), `Child` (`Node/child_process/*`
//!   or child flow ids), `Worker` (`Node/worker_threads/*`), `MessagePort`
//!   (`MessagePort` / `MessageChannel`), `CDP` (`CDP/*` / `Shock/*` / cdp
//!   flow), `Renderer` (`ui/*`, `VSCodeAPI/window/*`, `webview` surfaces) and
//!   `InProcess` otherwise.
//! - `MUST` return the same kind for the same inputs on every call.
//!
//! ## Limits
//!
//! - Prefix/substring classification only; it does not parse event arguments or
//!   validate identifiers beyond the documented prefixes.
//! - `Child` is checked before `Worker`, `CDP` before `Renderer`, and
//!   `MessagePort` before both.

/// Classifies one event row into its process kind.
pub fn Fn(Port: &str, Flow: &str) -> &'static str {

	if Port.starts_with("ExtHostRPC/") {
		return "RPC";
	}

	if Port.starts_with("Node/child_process/")

		|| Flow.contains("child_process")

		|| Flow.contains("child/")

	{
		return "Child";
	}

	if Port.starts_with("Node/worker_threads/") {
		return "Worker";
	}

	if Port.contains("MessagePort") || Port.contains("MessageChannel") {
		return "MessagePort";
	}

	if Port.starts_with("CDP/")

		|| Port.starts_with("Shock/")

		|| Flow.contains("cdp/")

	{
		return "CDP";
	}

	if Flow.starts_with("ui/")

		|| Port.starts_with("VSCodeAPI/window/")

		|| Port.contains("webview")

	{
		return "Renderer";
	}

	"InProcess"
}
