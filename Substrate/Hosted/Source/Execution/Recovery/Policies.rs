//! # Hosted::Execution::Recovery::Policies::Policies: the single authored recovery-policy table
//!
//! ## Contract
//!
//! - `Policies` MUST contain exactly one row per `OperationClass::ALL` entry.
//! - Every diagnostic code MUST resolve in
//!   `Hosted::ErrorTaxonomy::Entry::Table::Const`.
//! - Every `Backoff_Class` MUST resolve through
//!   `Hosted::Backoff::Policy::Policy::Resolve` so attempts, budgets and
//!   backoff bounds stay owned by the shared backoff table.
//!
//! ## Limits
//!
//! - Rows carry no numeric timeout, attempt or backoff literal; those live in
//!   `Hosted::Backoff::Policy::Operation_Classes`/`Class_Ceilings`.

use super::{
	Action::Action,
	Idempotency::Idempotency,
	Jitter::Jitter,
	OperationClass::OperationClass,
	Policy_Row::Policy_Row,
	Retryability::Retryability,
};
use crate::Backoff::Policy::OperationClass as Backoff_Class;

/// The one authored recovery policy per operation class.
pub const Policies: &[Policy_Row] = &[
	Policy_Row {
		Class: OperationClass::IPC_Request,

		Action: Action::Retry,

		Exhausted: Action::Report,

		Retryability: Retryability::Retryable,

		Idempotency: Idempotency::Not_Idempotent,

		Backoff_Class: Backoff_Class::Interactive,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.transport.unavailable",

		Fallback_Route: "",
	},
	Policy_Row {
		Class: OperationClass::IPC_Notification,

		Action: Action::Retry,

		Exhausted: Action::Degrade,

		Retryability: Retryability::Retryable,

		Idempotency: Idempotency::Idempotent,

		Backoff_Class: Backoff_Class::Interactive,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.transport.unavailable",

		Fallback_Route: "",
	},
	Policy_Row {
		Class: OperationClass::File_Read,

		Action: Action::Retry,

		Exhausted: Action::Report,

		Retryability: Retryability::Retryable,

		Idempotency: Idempotency::Idempotent,

		Backoff_Class: Backoff_Class::Background,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.filesystem.io",

		Fallback_Route: "",
	},
	Policy_Row {
		Class: OperationClass::File_Write,

		Action: Action::Report,

		Exhausted: Action::Report,

		Retryability: Retryability::Retryable,

		Idempotency: Idempotency::Not_Idempotent,

		Backoff_Class: Backoff_Class::Background,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.filesystem.io",

		Fallback_Route: "",
	},
	Policy_Row {
		Class: OperationClass::Configuration_Update,

		Action: Action::Refuse,

		Exhausted: Action::Refuse,

		Retryability: Retryability::Permanent,

		Idempotency: Idempotency::Not_Idempotent,

		Backoff_Class: Backoff_Class::Interactive,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.configuration.update",

		Fallback_Route: "",
	},
	Policy_Row {
		Class: OperationClass::Storage_Update,

		Action: Action::Retry,

		Exhausted: Action::Report,

		Retryability: Retryability::Retryable,

		Idempotency: Idempotency::Idempotent,

		Backoff_Class: Backoff_Class::Background,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.internal.unknown",

		Fallback_Route: "",
	},
	Policy_Row {
		Class: OperationClass::Process_Spawn,

		Action: Action::Report,

		Exhausted: Action::Report,

		Retryability: Retryability::Permanent,

		Idempotency: Idempotency::Not_Idempotent,

		Backoff_Class: Backoff_Class::Interactive,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.external-service.failed",

		Fallback_Route: "",
	},
	Policy_Row {
		Class: OperationClass::Search_Run,

		Action: Action::Degrade,

		Exhausted: Action::Degrade,

		Retryability: Retryability::Permanent,

		Idempotency: Idempotency::Idempotent,

		Backoff_Class: Backoff_Class::Background,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.transport.timeout",

		Fallback_Route: "",
	},
	Policy_Row {
		Class: OperationClass::Terminal_Write,

		Action: Action::Degrade,

		Exhausted: Action::Degrade,

		Retryability: Retryability::Permanent,

		Idempotency: Idempotency::Idempotent,

		Backoff_Class: Backoff_Class::Interactive,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.transport.unavailable",

		Fallback_Route: "",
	},
	Policy_Row {
		Class: OperationClass::Provider_Request,

		Action: Action::Fallback,

		Exhausted: Action::Fallback,

		Retryability: Retryability::Retryable,

		Idempotency: Idempotency::Idempotent,

		Backoff_Class: Backoff_Class::Activation,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.provider.invocation",

		Fallback_Route: "builtin",
	},
	Policy_Row {
		Class: OperationClass::Extension_Activate,

		Action: Action::Report,

		Exhausted: Action::Report,

		Retryability: Retryability::Permanent,

		Idempotency: Idempotency::Not_Idempotent,

		Backoff_Class: Backoff_Class::Activation,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.provider.registration",

		Fallback_Route: "",
	},
	Policy_Row {
		Class: OperationClass::Telemetry_Capture,

		Action: Action::Retry,

		Exhausted: Action::Degrade,

		Retryability: Retryability::Retryable,

		Idempotency: Idempotency::Idempotent,

		Backoff_Class: Backoff_Class::Background,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.transport.unavailable",

		Fallback_Route: "",
	},
	Policy_Row {
		Class: OperationClass::State_Recovery,

		Action: Action::Retry,

		Exhausted: Action::Report,

		Retryability: Retryability::Retryable,

		Idempotency: Idempotency::Idempotent,

		Backoff_Class: Backoff_Class::Background,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.state.lock-poisoned",

		Fallback_Route: "",
	},
	Policy_Row {
		Class: OperationClass::Stream_Open,

		Action: Action::Refuse,

		Exhausted: Action::Refuse,

		Retryability: Retryability::Retryable,

		Idempotency: Idempotency::Not_Idempotent,

		Backoff_Class: Backoff_Class::Stream,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.transport.unavailable",

		Fallback_Route: "",
	},
	Policy_Row {
		Class: OperationClass::Build_Operation,

		Action: Action::Fatal,

		Exhausted: Action::Fatal,

		Retryability: Retryability::Permanent,

		Idempotency: Idempotency::Not_Idempotent,

		Backoff_Class: Backoff_Class::Background,

		Jitter: Jitter::None,

		Diagnostic_Code: "common.internal.unknown",

		Fallback_Route: "",
	},
	Policy_Row {
		Class: OperationClass::Readiness_Probe,

		Action: Action::Retry,

		Exhausted: Action::Report,

		Retryability: Retryability::Retryable,

		Idempotency: Idempotency::Idempotent,

		Backoff_Class: Backoff_Class::Activation,

		Jitter: Jitter::Equal,

		Diagnostic_Code: "common.transport.unavailable",

		Fallback_Route: "",
	},
];
