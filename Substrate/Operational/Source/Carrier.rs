//! # Operational::Carrier: canonical Container rows for the invocation context and activation vocabulary
//!
//! ## Contract
//!
//! - `ContextKind` is owned by `Context::Type` (`ContextRow` re-exports its
//!   row); `ActivationKind`, `InvocationKind`, `ReceiptKind`, `CueKind` and
//!   `GuardKind` are the canonical Container subjects for the activation
//!   vocabulary; each `*Row` alias is `Carrier::Container<*Kind>`.
//! - `*_From` projects the existing domain value into its canonical row;
//!   `Invocation_Link` and `Receipt_Link` are canonical `Link<R>` relations; a
//!   row is countable as 1 C.
//!
//! ## Limits
//!
//! - Row and relation projection only; the pure state machine, parsing and text
//!   rendering stay in the existing modules.

/// Canonical context Kind alias.
pub type ContextKind = crate::Context::Type::ContextKind;
/// Canonical context Container row alias.
pub type ContextRow = crate::Context::Type::OperationalContextRow;

/// Typed body of one activation row.
pub mod ActivationBody {
	/// One activation row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierActivationBody {
		/// Cue name.
		pub Cue: String,
		/// Machine label.
		pub Machine: String,
		/// Guard name.
		pub Guard: String,
		/// Whether the guard allowed activation.
		pub Allow: bool,
		/// Activation state label.
		pub State: String,
		/// Activation reason label.
		pub Reason: String,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one activation row body.
pub fn Validate_Activation(
	Body: &ActivationBody::CarrierActivationBody,
) -> Result<(), String> {
	if Body.Cue.trim().is_empty() || Body.Guard.trim().is_empty() {
		return Err(String::from(
			"activation: cue and guard must not be empty",
		));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	ActivationKind,
	"Activation",
	ActivationBody::CarrierActivationBody,
	Validate_Activation
);
/// Canonical activation Container row alias.
pub type ActivationRow = ::Carrier::Container<ActivationKind>;
/// Projects one activation into its canonical Container row.
pub fn Activation_From(
	Activation: &crate::Activation::Activation::ActivationActivation,
) -> ActivationRow {
	let ID = Activation.Text();
	ActivationKind::Row_Of(
		ID,
		ActivationBody::CarrierActivationBody {
			Cue: Activation.Cue.Name.clone(),
			Machine: Activation.Cue.Machine.Name().to_string(),
			Guard: Activation.Guard.Name.clone(),
			Allow: Activation.Guard.Allow,
			State: Activation.State.Name().to_string(),
			Reason: Activation.Reason.Name().to_string(),
			Provenance: String::from("Operational::Activation"),
		},
	)
}

/// Typed body of one invocation row.
pub mod InvocationBody {
	/// One invocation row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierInvocationBody {
		/// Activation text identity.
		pub Activation: String,
		/// Attempt number starting at one.
		pub Attempt: u32,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one invocation row body.
pub fn Validate_Invocation(
	Body: &InvocationBody::CarrierInvocationBody,
) -> Result<(), String> {
	if Body.Activation.trim().is_empty() {
		return Err(String::from("invocation: activation must not be empty"));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	InvocationKind,
	"Invocation",
	InvocationBody::CarrierInvocationBody,
	Validate_Invocation
);
/// Canonical invocation Container row alias.
pub type InvocationRow = ::Carrier::Container<InvocationKind>;
/// Projects one invocation into its canonical Container row.
pub fn Invocation_From(
	Invocation: &crate::Activation::Invocation::ActivationInvocation,
) -> InvocationRow {
	let ID = Invocation.Text();
	InvocationKind::Row_Of(
		ID,
		InvocationBody::CarrierInvocationBody {
			Activation: Invocation.Activation.Text(),
			Attempt: Invocation.Attempt,
			Provenance: String::from("Operational::Activation"),
		},
	)
}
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

/// Typed body of one receipt row.
pub mod ReceiptBody {
	/// One receipt row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierReceiptBody {
		/// Invocation text identity.
		pub Invocation: String,
		/// Outcome label.
		pub Outcome: String,
		/// Stable evidence or digest string.
		pub Evidence: String,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one receipt row body.
pub fn Validate_Receipt(
	Body: &ReceiptBody::CarrierReceiptBody,
) -> Result<(), String> {
	if Body.Invocation.trim().is_empty() || Body.Outcome.trim().is_empty() {
		return Err(String::from(
			"receipt: invocation and outcome must not be empty",
		));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	ReceiptKind,
	"Receipt",
	ReceiptBody::CarrierReceiptBody,
	Validate_Receipt
);
/// Canonical receipt Container row alias.
pub type ReceiptRow = ::Carrier::Container<ReceiptKind>;
/// Projects one receipt into its canonical Container row.
pub fn Receipt_From(
	Receipt: &crate::Activation::Receipt::ActivationReceipt,
) -> ReceiptRow {
	let ID = Receipt.Text();
	ReceiptKind::Row_Of(
		ID,
		ReceiptBody::CarrierReceiptBody {
			Invocation: Receipt.Invocation.Text(),
			Outcome: Receipt.Outcome.Name().to_string(),
			Evidence: Receipt.Evidence.clone(),
			Provenance: String::from("Operational::Activation"),
		},
	)
}
/// Canonical DerivedFrom link from a receipt row to its invocation identity.
pub fn Receipt_Link(
	Receipt: &ReceiptRow,
) -> ::Carrier::Link<::Carrier::DerivedFrom> {
	::Carrier::Link::New(
		Receipt.NoticeID.clone(),
		Receipt.Body.Invocation.clone(),
		String::from("receipt"),
	)
}

/// Typed body of one cue row.
pub mod CueBody {
	/// One cue row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierCueBody {
		/// Cue name.
		pub Name: String,
		/// Machine label.
		pub Machine: String,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one cue row body.
pub fn Validate_Cue(Body: &CueBody::CarrierCueBody) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("cue: name must not be empty"));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	CueKind,
	"Cue",
	CueBody::CarrierCueBody,
	Validate_Cue
);
/// Canonical cue Container row alias.
pub type CueRow = ::Carrier::Container<CueKind>;
/// Projects one cue into its canonical Container row.
pub fn Cue_From(Cue: &crate::Activation::Cue::ActivationCue) -> CueRow {
	CueKind::Row_Of(
		Cue.Text(),
		CueBody::CarrierCueBody {
			Name: Cue.Name.clone(),
			Machine: Cue.Machine.Name().to_string(),
			Provenance: String::from("Operational::Activation"),
		},
	)
}

/// Typed body of one guard row.
pub mod GuardBody {
	/// One guard row body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct CarrierGuardBody {
		/// Guard name.
		pub Name: String,
		/// Whether the guard allows activation.
		pub Allow: bool,
		/// Producing verb or binary.
		pub Provenance: String,
	}
}
/// Validates one guard row body.
pub fn Validate_Guard(
	Body: &GuardBody::CarrierGuardBody,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("guard: name must not be empty"));
	}
	Ok(())
}
::Carrier::Define_Container_Kind!(
	GuardKind,
	"Guard",
	GuardBody::CarrierGuardBody,
	Validate_Guard
);
/// Canonical guard Container row alias.
pub type GuardRow = ::Carrier::Container<GuardKind>;
/// Projects one guard into its canonical Container row.
pub fn Guard_From(
	Guard: &crate::Activation::Guard::ActivationGuard,
) -> GuardRow {
	GuardKind::Row_Of(
		Guard.Text(),
		GuardBody::CarrierGuardBody {
			Name: Guard.Name.clone(),
			Allow: Guard.Allow,
			Provenance: String::from("Operational::Activation"),
		},
	)
}
use ::Carrier::ContainerRow;
