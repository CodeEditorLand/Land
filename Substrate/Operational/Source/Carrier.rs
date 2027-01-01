//! # Operational::Carrier: canonical Container rows for the invocation context and activation vocabulary
//!
//! ## Contract
//!
//! - `ContextKind` is owned by `Context::Type` (`ContextRow` aliases its row);
//!   `ActivationKind`, `InvocationKind`, `ReceiptKind`, `CueKind` and
//!   `GuardKind` alias the canonical Container subjects owned by their
//!   `Activation` modules; each `*Row` alias is the row alias those modules
//!   own.
//! - `Invocation_Link` and `Receipt_Link` are canonical `Link<R>` relations; a
//!   row is countable as 1 C.
//!
//! ## Limits
//!
//! - Alias routing and relation projection only; bodies, validation and
//!   operations live in the `Activation` modules.

/// Canonical context Kind alias.
pub type ContextKind = crate::Context::Type::ContextKind;

/// Canonical context Container row alias.
pub type ContextRow = crate::Context::Type::OperationalContextRow;

/// Canonical activation Kind alias.
pub type ActivationKind = crate::Activation::Lifecycle::Activation::ActivationKind;

/// Canonical activation Container row alias.
pub type ActivationRow = crate::Activation::Lifecycle::Activation::Struct;

/// Canonical invocation Kind alias.
pub type InvocationKind = crate::Activation::Receipts::Invocation::InvocationKind;

/// Canonical invocation Container row alias.
pub type InvocationRow = crate::Activation::Receipts::Invocation::Struct;

/// Canonical receipt Kind alias.
pub type ReceiptKind = crate::Activation::Receipts::Receipt::ReceiptKind;

/// Canonical receipt Container row alias.
pub type ReceiptRow = crate::Activation::Receipts::Receipt::Struct;

/// Canonical cue Kind alias.
pub type CueKind = crate::Activation::Lifecycle::Cue::CueKind;

/// Canonical cue Container row alias.
pub type CueRow = crate::Activation::Lifecycle::Cue::Struct;

/// Canonical guard Kind alias.
pub type GuardKind = crate::Activation::Lifecycle::Guard::GuardKind;

/// Canonical guard Container row alias.
pub type GuardRow = crate::Activation::Lifecycle::Guard::Struct;

/// Canonical Hosts link from an activation row to one invocation row.
pub fn Invocation_Link(
	Activation: &ActivationRow,

	Invocation: &InvocationRow,
) -> ::Carrier::Link<::Carrier::Hosts> {

	::Carrier::Link::New(
		Activation.NoticeID.clone(),

		Invocation.NoticeID.clone(),

		String::from("invocation"),
	)
}

/// Canonical DerivedFrom link from a receipt row to its invocation identity.
pub fn Receipt_Link(
	Receipt: &ReceiptRow,
) -> ::Carrier::Link<::Carrier::DerivedFrom> {

	::Carrier::Link::New(
		Receipt.NoticeID.clone(),

		Receipt.Body.Invocation.NoticeID.clone(),

		String::from("receipt"),
	)
}
