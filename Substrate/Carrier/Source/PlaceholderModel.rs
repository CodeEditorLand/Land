//! # Carrier::PlaceholderModel: typed Placeholder<Container, Notice> hole, PlaceholderState and PlaceholderFields
//!
//! ## Contract
//!
//! - `Placeholder<Container, Notice> = Container<PlaceholderKind<Container,
//!   Notice>>` is the typed hole for an expected unresolved Entity;
//!   `PlaceholderState::Enum` is closed (Reserved, Planned, Missing, Stub,
//!   Unresolved, Deferred, FallbackOnly, Resolved).
//! - `PlaceholderFields::Struct { Slot, Expected, ExpectedContainer, State,
//!   Resolution, Fallback, Required, Cardinality, Constraints, Origin,
//!   Provenance }` is the placeholder body.
//! - A Placeholder is countable as 1 C, is not a Link, and gates count
//!   unresolved placeholders as Missing/Stub (Is_Missing_Or_Stub /
//!   Is_Unresolved).
//! - Absence law L7: optional value fields use Option<Value>; expected
//!   unresolved Entities use Placeholder; existing rows use Status
//!   Missing/Stub; links resolve to existing EntityID.
//!
//! ## Limits
//!
//! - Declaration and state predicates only; resolution is performed by the
//!   owning Element.

// Closed placeholder state family.
crate::Define_Closed_Module!(
	PlaceholderState,

	Default = Reserved,

	Reserved,

	Planned,

	Missing,

	Stub,

	Unresolved,

	Deferred,

	FallbackOnly,

	Resolved
);

impl PlaceholderState::Enum {

	/// Whether the hole is resolved.
	pub const fn Is_Resolved(self) -> bool { matches!(self, Self::Resolved) }

	/// Whether the hole is an unresolved absence state (Missing, Stub,
	/// Unresolved, Deferred or FallbackOnly).
	pub const fn Is_Unresolved(self) -> bool {
		matches!(
			self,

			Self::Missing
				| Self::Stub
				| Self::Unresolved
				| Self::Deferred
				| Self::FallbackOnly
		)
	}

	/// Whether gates count this state as Missing/Stub.
	pub const fn Is_Missing_Or_Stub(self) -> bool {
		matches!(self, Self::Missing | Self::Stub)
	}

	/// Portable state score (0..=100); unresolved absence states score 0..=25.
	pub const fn Score(self) -> u8 {
		match self {
			Self::Reserved => 10,

			Self::Planned => 20,

			Self::Missing => 0,

			Self::Stub => 25,

			Self::Unresolved => 0,

			Self::Deferred => 10,

			Self::FallbackOnly => 60,

			Self::Resolved => 100,
		}
	}
}

/// Typed placeholder body row.
pub mod PlaceholderFields {
	/// One typed placeholder body.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Slot/position this hole fills.
		pub Slot: String,
		/// Expected entity kind/label.
		pub Expected: String,
		/// Expected owning container identity.
		pub ExpectedContainer: String,
		/// Closed placeholder state.
		pub State: super::PlaceholderState::Enum,
		/// Resolved entity identity (empty while unresolved).
		pub Resolution: String,
		/// Fallback value/identity when the hole is unresolved.
		pub Fallback: String,
		/// Whether the hole is required.
		pub Required: bool,
		/// Expected cardinality label.
		pub Cardinality: String,
		/// Constraint label(s).
		pub Constraints: String,
		/// Origin/provenance row.
		pub Origin: crate::OriginFields,
		/// Provenance label.
		pub Provenance: String,
	}
}

/// Validates one placeholder body through the Kind hook.
pub fn Validate_Placeholder(
	Body: &PlaceholderFields::Struct,
) -> Result<(), String> {
	if Body.Slot.trim().is_empty() {
		return Err(String::from("placeholder: slot must not be empty"));
	}
	if Body.State.Is_Resolved() && Body.Resolution.trim().is_empty() {
		return Err(String::from(
			"placeholder: resolved state requires a resolution identity",
		));
	}
	Ok(())
}

/// Placeholder Kind marker parameterized by expected container and expected
/// notice types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaceholderKind<
	ExpectedContainer = crate::ContainerRef,
	ExpectedNotice = crate::EntityID,
> {
	Marker:
		std::marker::PhantomData<fn() -> (ExpectedContainer, ExpectedNotice)>,
}
impl<ExpectedContainer, ExpectedNotice> Default
	for PlaceholderKind<ExpectedContainer, ExpectedNotice>
{
	fn default() -> Self { Self { Marker: std::marker::PhantomData } }
}
impl<ExpectedContainer: 'static, ExpectedNotice: 'static> crate::Kind
	for PlaceholderKind<ExpectedContainer, ExpectedNotice>
{
	type Body = PlaceholderFields::Struct;
	type Status = crate::NoticeStatus::Enum;
	type Authority = String;
	type Rule = crate::RuleFields;
	type Origin = crate::OriginFields;
	type Measure = crate::ContainerMeasure;
	type Context = crate::ContextFields;
	type Link = crate::LinkFields;
	type Ability = crate::AbilityFields;
	type View = crate::ViewFields;
	type Store = crate::StoreFields;
	type Layout = crate::LayoutFields;
	type Wire = crate::WireFields;
	type Shape = crate::ShapeFields;
	type Channel = crate::Channel;
	type Facets = crate::NoFacets;
	const Name: &'static str = "Placeholder";
	fn Validate(Body: &Self::Body) -> Result<(), String> {
		Validate_Placeholder(Body)
	}
}
/// Typed placeholder alias: `Placeholder<Container, Notice> =
/// Container<PlaceholderKind<Container, Notice>>`.
pub type Placeholder<
	Container = crate::ContainerRef,
	Notice = crate::EntityID,
> = crate::Container<PlaceholderKind<Container, Notice>>;
impl<ExpectedContainer: 'static, ExpectedNotice: 'static>
	crate::Container<PlaceholderKind<ExpectedContainer, ExpectedNotice>>
{
	/// Whether the hole is in an unresolved absence state.
	pub fn Is_Unresolved(&self) -> bool { self.Body.State.Is_Unresolved() }
	/// Whether the hole is resolved.
	pub fn Is_Resolved(&self) -> bool { self.Body.State.Is_Resolved() }
	/// Whether gates count the hole as Missing/Stub.
	pub fn Is_Missing_Or_Stub(&self) -> bool {
		self.Body.State.Is_Missing_Or_Stub()
	}
	/// Placeholder is countable as one Container unit (1 C).
	pub fn Container_Count(&self) -> crate::ContainerCount {
		crate::ContainerCount::New(1)
	}
	/// Resolves the hole to an existing entity identity.
	pub fn Resolve(&mut self, EntityID: &str) {
		self.Body.Resolution = EntityID.to_string();
		self.Body.State = PlaceholderState::Enum::Resolved;
	}
	/// Resolves the hole to one text value; empty text resolves to the
	/// canonical empty-text identity (`Text/Empty`) so no per-value synthetic
	/// identity is needed.
	pub fn Resolve_Text(&mut self, Value: &str) {
		self.Body.Resolution = if Value.is_empty() {
			String::from(Empty_Text_Resolution)
		} else {
			Value.to_string()
		};
		self.Body.State = PlaceholderState::Enum::Resolved;
	}
	/// Marks the hole missing.
	pub fn Mark_Missing(&mut self) {
		self.Body.State = PlaceholderState::Enum::Missing;
	}
}

/// Canonical resolution identity for an empty text value.
pub const Empty_Text_Resolution: &str = "Text/Empty";
