//! # Reactor::Schema::ReturnKind: coarse classification of a return type
//!
//! ## Contract
//!
//! - `Classify` MUST inspect only the leading token of the trimmed return type:
//!   `Thenable<`/`Promise<` -> `Thenable`; `Event<` -> `Event`; `Disposable` ->
//!   `Disposable`; `void`/`undefined` -> `Void`; `AsyncIterable<`/
//!   `Iterable<`/`ReadableStream<` -> `Stream`; any other non-empty text ->
//!   `Value`; empty text -> `Unknown`.
//! - `as_str` MUST return the stable label for reports.
//!
//! ## Limits
//!
//! - Unions are classified by their first member only (`Disposable | undefined`
//!   is `Disposable`); aliases and generic arguments are not resolved.

/// Coarse observable shape of a signature's return type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReturnKind {

	/// A plain value.
	Value,

	/// A `Thenable<...>` or `Promise<...>`.
	Thenable,

	/// An `Event<...>`.
	Event,

	/// A `Disposable`.
	Disposable,

	/// `void` or `undefined`.
	Void,

	/// An `AsyncIterable<...>`, `Iterable<...>` or `ReadableStream<...>`.
	Stream,

	/// Return type absent or not classified.
	Unknown,
}

impl ReturnKind {

	/// Classify a return type text.
	pub fn Classify(Type:&str) -> Self {
		let Trimmed = Type.trim();

		if Trimmed.is_empty() {
			return Self::Unknown;
		}

		if Trimmed.starts_with("Thenable<") || Trimmed.starts_with("Promise<") {
			return Self::Thenable;
		}

		if Trimmed.starts_with("Event<") {
			return Self::Event;
		}

		if Trimmed.starts_with("Disposable") {
			return Self::Disposable;
		}

		if Trimmed == "void" || Trimmed == "undefined" {
			return Self::Void;
		}

		if Trimmed.starts_with("AsyncIterable<")

			|| Trimmed.starts_with("Iterable<")

			|| Trimmed.starts_with("ReadableStream<")

		{
			return Self::Stream;
		}

		Self::Value
	}

	/// Stable label for reports and diagnostics.
	pub const fn as_str(self) -> &'static str {
		match self {
			Self::Value => "Value",

			Self::Thenable => "Thenable",

			Self::Event => "Event",

			Self::Disposable => "Disposable",

			Self::Void => "Void",

			Self::Stream => "Stream",

			Self::Unknown => "Unknown",
		}
	}
}
