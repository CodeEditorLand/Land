//! # Hosted::Execution::Recovery::OperationClass::OperationClass: named recovery operation families
//!
//! ## Contract
//!
//! - `OperationClass` MUST name every operation family with a recovery policy
//!   row in `Policies`; `ALL` MUST list each class exactly once.
//! - `as_str` MUST return the stable lowercase dotted label used by ledgers and
//!   tests.
//!
//! ## Limits
//!
//! - Names only; the budget, action, retryability, idempotency, jitter and
//!   diagnostic code live in `Policies` and `Policy::Resolve`.

// A named operation family with one recovery policy.
Carrier::Define_Closed_Enum!(
	OperationClass,
	Labels = [
		"ipc.request",
		"ipc.notification",
		"file.read",
		"file.write",
		"configuration.update",
		"storage.update",
		"process.spawn",
		"search.run",
		"terminal.write",
		"provider.request",
		"extension.activate",
		"telemetry.capture",
		"state.recovery",
		"stream.open",
		"build.operation",
		"readiness.probe"
	],
	IPC_Request,
	IPC_Notification,
	File_Read,
	File_Write,
	Configuration_Update,
	Storage_Update,
	Process_Spawn,
	Search_Run,
	Terminal_Write,
	Provider_Request,
	Extension_Activate,
	Telemetry_Capture,
	State_Recovery,
	Stream_Open,
	Build_Operation,
	Readiness_Probe
);

impl OperationClass {
	/// The stable lowercase dotted label of this class.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::IPC_Request => "ipc.request",

			Self::IPC_Notification => "ipc.notification",

			Self::File_Read => "file.read",

			Self::File_Write => "file.write",

			Self::Configuration_Update => "configuration.update",

			Self::Storage_Update => "storage.update",

			Self::Process_Spawn => "process.spawn",

			Self::Search_Run => "search.run",

			Self::Terminal_Write => "terminal.write",

			Self::Provider_Request => "provider.request",

			Self::Extension_Activate => "extension.activate",

			Self::Telemetry_Capture => "telemetry.capture",

			Self::State_Recovery => "state.recovery",

			Self::Stream_Open => "stream.open",

			Self::Build_Operation => "build.operation",

			Self::Readiness_Probe => "readiness.probe",
		}
	}
}
