//! # Hosted::Execution::Recovery::OperationClass: named recovery operation families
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

/// A named operation family with one recovery policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OperationClass {

	/// A request/response relay to a sidecar.
	IPC_Request,

	/// A fire-and-forget notification to a sidecar.
	IPC_Notification,

	/// A file read.
	File_Read,

	/// A file write or replace.
	File_Write,

	/// A configuration update.
	Configuration_Update,

	/// A storage update or replace.
	Storage_Update,

	/// A process spawn.
	Process_Spawn,

	/// A search run.
	Search_Run,

	/// A terminal input or output write.
	Terminal_Write,

	/// A provider request.
	Provider_Request,

	/// An extension activation.
	Extension_Activate,

	/// A telemetry span or event capture.
	Telemetry_Capture,

	/// A persisted state recovery operation.
	State_Recovery,

	/// A stream establishment.
	Stream_Open,

	/// A build or generation operation.
	Build_Operation,

	/// A service readiness probe.
	Readiness_Probe,
}

impl OperationClass {

	/// Every class in declaration order.
	pub const ALL:[Self; 16] = [
		Self::IPC_Request,

		Self::IPC_Notification,

		Self::File_Read,

		Self::File_Write,

		Self::Configuration_Update,

		Self::Storage_Update,

		Self::Process_Spawn,

		Self::Search_Run,

		Self::Terminal_Write,

		Self::Provider_Request,

		Self::Extension_Activate,

		Self::Telemetry_Capture,

		Self::State_Recovery,

		Self::Stream_Open,

		Self::Build_Operation,

		Self::Readiness_Probe,
	];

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
