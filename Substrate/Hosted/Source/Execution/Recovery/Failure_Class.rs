//! # Hosted::Execution::Recovery::Failure_Class: how a failure may be recovered
//!
//! ## Contract
//!
//! - `Failure_Class` MUST name the recovery-relevant failure categories:
//!   `Not_Committed`, `Transient`, `Timeout`, `Overloaded`, `Cancelled`,
//!   `Permanent` and `Internal`.
//! - `is_retryable` MUST be true for `Not_Committed`, `Transient`, `Timeout`
//!   and `Overloaded`; `requires_idempotent_replay` MUST be true for
//!   `Transient`, `Timeout` and `Overloaded` (the request may have landed).
//! - `Of_IO` MUST classify the shared retryable I/O kinds as `Timeout` or
//!   `Transient` and every other kind as `Permanent`.
//! - `Of_Code` MUST classify every `Hosted::ErrorTaxonomy::ENTRIES` code
//!   without panicking, resolving unknown codes to `Internal`.
//! - `Diagnostic_Code` MUST return the canonical taxonomy code for
//!   cancellation, timeout and overload, and `None` for classes that report the
//!   policy's own diagnostic code.
//!
//! ## Limits
//!
//! - A classification only; budgets, idempotency and the chosen action belong
//!   to `Policy` and `Decide`.

/// How a failed operation may be recovered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Failure_Class {

	/// The request provably never reached its effect; replay cannot duplicate.
	Not_Committed,

	/// A transient failure whose effect may or may not have landed.
	Transient,

	/// The attempt timed out; whether the effect landed is unknown.
	Timeout,

	/// The operation was refused by bounded capacity or backpressure.
	Overloaded,

	/// The caller cancelled or disposed the operation.
	Cancelled,

	/// A permanent error that another attempt cannot fix.
	Permanent,

	/// An internal or unknown error with no safe automatic recovery.
	Internal,
}

impl Failure_Class {

	/// Every class in declaration order.
	pub const ALL:[Self; 7] = [
		Self::Not_Committed,

		Self::Transient,

		Self::Timeout,

		Self::Overloaded,

		Self::Cancelled,

		Self::Permanent,

		Self::Internal,
	];

	/// The lowercase label of this class.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Not_Committed => "not-committed",

			Self::Transient => "transient",

			Self::Timeout => "timeout",

			Self::Overloaded => "overloaded",

			Self::Cancelled => "cancelled",

			Self::Permanent => "permanent",

			Self::Internal => "internal",
		}
	}

	/// Whether another attempt could succeed at all.
	pub const fn is_retryable(self) -> bool {
		matches!(
			self,

			Self::Not_Committed
				| Self::Transient
				| Self::Timeout
				| Self::Overloaded
		)
	}

	/// Whether another attempt is only safe when the operation is idempotent.
	pub const fn requires_idempotent_replay(self) -> bool {
		matches!(self, Self::Transient | Self::Timeout | Self::Overloaded)
	}

	/// The canonical taxonomy code for this class, when the class has one.
	pub const fn Diagnostic_Code(self) -> Option<&'static str> {
		match self {
			Self::Cancelled => Some("common.transport.cancelled"),

			Self::Timeout => Some("common.transport.timeout"),

			Self::Overloaded => Some("common.transport.unavailable"),

			Self::Not_Committed
			| Self::Transient
			| Self::Permanent
			| Self::Internal => None,
		}
	}

	/// Classify a standard I/O error using the shared retryable kinds.
	pub fn Of_IO(Error:&std::io::Error) -> Self {
		match Error.kind() {
			std::io::ErrorKind::TimedOut => Self::Timeout,

			std::io::ErrorKind::Interrupted
			| std::io::ErrorKind::WouldBlock
			| std::io::ErrorKind::ConnectionReset
			| std::io::ErrorKind::ConnectionAborted
			| std::io::ErrorKind::BrokenPipe
			| std::io::ErrorKind::UnexpectedEof => Self::Transient,

			_ => Self::Permanent,
		}
	}

	/// Classify one stable `Hosted::ErrorTaxonomy` code; unknown codes resolve
	/// to `Internal` rather than failing.
	pub fn Of_Code(Code:&str) -> Self {
		match Code {
			"common.transport.timeout" => Self::Timeout,

			"common.transport.cancelled" => Self::Cancelled,

			"common.transport.unavailable"
			| "common.filesystem.io"
			| "common.external-service.failed"
			| "common.provider.invocation" => Self::Transient,

			"common.filesystem.not-found"
			| "common.filesystem.permission-denied"
			| "common.filesystem.already-exists"
			| "common.filesystem.not-directory"
			| "common.filesystem.is-directory"
			| "common.configuration.update"
			| "common.configuration.load"
			| "common.argument.invalid"
			| "common.feature.not-implemented"
			| "common.access.denied"
			| "common.command.not-found"
			| "common.feature.unavailable"
			| "common.test.run-not-found"
			| "common.test.controller-not-found"
			| "common.view.provider-not-found"
			| "common.webview.not-found"
			| "common.secret.access"
			| "common.serialization.failed"
			| "common.transport.invalid-frame"
			| "common.rpc.method-not-found" => Self::Permanent,

			_ => Self::Internal,
		}
	}
}
