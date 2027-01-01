//! # Carrier::ContainerSchema: the universal Container row, Kind schema and core slot/facet/channel rows
//!
//! ## Contract
//!
//! - `Container<Subject: Kind, ...>` is the SINGLE universal row/container
//!   constructor; every concrete row is an alias: `Notice<Subject> =
//!   Container<Subject>` (Item/communication role), `Row<Subject> =
//!   Container<Subject>`, `Item<Subject> = Container<Subject>`.
//! - `Kind` is the schema of a subject binding typed slots: Body, Status,
//!   Authority, Rule, Origin, Measure, Context, Channel, Link, Ability, View,
//!   Store, Layout, Wire, Shape, Facets and `Name`; `Columns`/`Validate` are
//!   the shared hooks.
//! - Core closed families live here: `NoticeStatus::Enum`, `NoticeFacet::Enum`,
//!   `FacetRow::Struct`, `Facets`,
//!   `Channel`/`ChannelKind`/`NoticeChannelRoute`/`NoticeChannelDelivery`.
//! - Core slot rows: `RuleFields`, `OriginFields`, `ContextFields`,
//!   `LinkFields` (Measure slot payload = `ContainerMeasure`), `AbilityFields`,
//!   `ViewFields`, `StoreFields`, `LayoutFields`, `WireFields`, `ShapeFields`.
//! - Domain-neutral: this crate never depends on Element/Common; Common::Notice
//!   re-exports these names and adds domain subjects (`SurfaceKind`,
//!   `TypeShapeKind`, `GapKind`, ...).
//!
//! ## Limits
//!
//! - Core primitive only; domain rows and validators stay in their owning
//!   Elements.

/// Builds one core Kind subject with the canonical slots, optional Columns and
/// optional body validation hook.
///
/// Forms: `Define_Container_Kind!(Name, Label, Body)`,
/// `Define_Container_Kind!(Name, Label, Body, ValidatePath)`, or
/// `Define_Container_Kind!(Name, Label, Body, Columns = ["A", "B"], Validate =
/// ValidatePath)`.
#[macro_export]
macro_rules! Define_Container_Kind {

	($Name:ident, $Label:expr, $Body:ty, Columns = [$($Column:expr),* $(,)?] $(, Validate = $Validate:path)?) => {
		/// Container kind marker.
		#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
		pub struct $Name;

		impl $crate::Kind for $Name {
			type Body = $Body;

			type Status = $crate::NoticeStatus::Enum;

			type Authority = String;

			type Rule = $crate::RuleFields;

			type Origin = $crate::OriginFields;

			type Measure = $crate::ContainerMeasure;

			type Context = $crate::ContextFields;

			type Link = $crate::LinkFields;

			type Ability = $crate::AbilityFields;

			type View = $crate::ViewFields;

			type Store = $crate::StoreFields;

			type Layout = $crate::LayoutFields;

			type Wire = $crate::WireFields;

			type Shape = $crate::ShapeFields;

			type Channel = $crate::Channel;

			type Facets = $crate::NoFacets;

			const Name:&'static str = $Label;

			fn Columns() -> &'static [&'static str] { &[$($Column),*] }

			$(fn Validate(Body:&Self::Body) -> std::result::Result<(), String> { $Validate(Body) })?
		}
	};

	($Name:ident, $Label:expr, $Body:ty $(, $Validate:path)?) => {
		$crate::Define_Container_Kind!($Name, $Label, $Body, Columns = [] $(, Validate = $Validate)?);
	};
}

// Notice status taxonomy.
crate::Define_Closed_Module!(
	NoticeStatus,

	Default = Declared,

	Declared,

	Described,

	Owned,

	Implemented,

	Reachable,

	Verified,

	Disabled,

	Missing,

	Stub,

	FallbackOnly
);

impl NoticeStatus::Enum {

	/// Portable lifecycle status score (0..=100); Disabled/Missing score 0,
	/// Stub 25, FallbackOnly 60.
	pub const fn Score(self) -> u8 {
		match self {
			Self::Declared => 10,

			Self::Described => 20,

			Self::Owned => 35,

			Self::Implemented => 55,

			Self::Reachable => 75,

			Self::Verified => 100,

			Self::Disabled => 0,

			Self::Missing => 0,

			Self::Stub => 25,

			Self::FallbackOnly => 60,
		}
	}

	/// Whether the status is an unresolved absence state (Missing or Stub).
	pub const fn Is_Missing_Or_Stub(self) -> bool {
		matches!(self, Self::Missing | Self::Stub)
	}
}

/// Stable container notice identity (the canonical EntityID).
pub type NoticeID = String;

/// Stable container notice key.
pub type NoticeKey = String;

/// Container notice kind label.
pub type NoticeKind = String;

/// Container notice pattern label.
pub type NoticePattern = String;

/// Container notice state label.
pub type NoticeState = String;

/// Container policy row (compatibility alias; the canonical Rule slot row is
/// `RuleFields`).
pub type NoticePolicy = RuleFields;

/// Container authority label.
pub type NoticeAuthority = String;

/// Canonical typed Rule slot row.
pub type Rule = RuleFields;

/// Canonical typed Origin slot row.
pub type Origin = OriginFields;

/// Canonical typed Measure slot row.
pub type Measure = crate::ContainerMeasure;

/// Canonical typed Context slot row.
pub type Context = ContextFields;

/// Canonical typed Ability slot row.
pub type Ability = AbilityFields;

/// Canonical typed View slot row.
pub type View = ViewFields;

/// Canonical typed Store slot row.
pub type Store = StoreFields;

/// Canonical typed Layout slot row.
pub type Layout = LayoutFields;

/// Canonical typed Shape slot row.
pub type Shape = ShapeFields;

/// Container origin/provenance row (canonical `OriginFields`).
pub type NoticeOrigin = OriginFields;

/// Container measure row (canonical `ContainerMeasure`).
pub type NoticeMeasure = crate::ContainerMeasure;

/// Container context row (canonical `ContextFields`).
pub type NoticeContext = ContextFields;

/// Container link/relation row (canonical `LinkFields`).
pub type NoticeLink = LinkFields;

/// Container ability/capability row (canonical `AbilityFields`).
pub type NoticeAbility = AbilityFields;

/// Container view row (canonical `ViewFields`).
pub type NoticeView = ViewFields;

/// Container store row (canonical `StoreFields`).
pub type NoticeStore = StoreFields;

/// Container layout row (canonical `LayoutFields`).
pub type NoticeLayout = LayoutFields;

/// Container wire/codec row (canonical `WireFields`; `Wire = String` stays the
/// channel wire label alias).
pub type NoticeWire = WireFields;

/// Container shape row (canonical `ShapeFields`).
pub type NoticeShape = ShapeFields;

/// Container subject kind parameter (compatibility marker trait).
pub trait NoticeSubject {}

// Core channel subject kind: `Notice<ChannelSubject>` is one typed channel
// notice.
Define_Container_Kind!(ChannelSubject, "Channel", Channel);

/// Channel notice alias: `Notice<ChannelSubject>`.
pub type ChannelNotice = Notice<ChannelSubject>;

// Channel kind taxonomy.
crate::Define_Closed_Module!(
	ChannelKind,

	Default = Channel,

	Channel,

	RequestResponse,

	Notification,

	Event,

	Stream,

	Command,

	WebviewMessage,

	ExternalProtocol,

	Local,

	WindIpc,

	MainThreadProtocol,

	ExtHostRpc,

	SkyEvent,

	Topic,

	Endpoint,

	Route,

	InProcess,

	Callback,

	Signal
);

/// Notice channel aliases:
/// ChannelKind/ChannelID/Route/Table/Dispatch/Policy/Filter/Subscriber/
/// Direction/Scope/Correlation/Sequence/Retention/Backpressure/Ack/Reply/Wire/
/// Codec/Event/Message.
pub type ChannelKindValue = ChannelKind::Enum;

pub type ChannelKindType = ChannelKind::Enum;

pub type ChannelID = String;

pub type ChannelKey = String;

pub type Route = String;

pub type Table = String;

pub type Dispatch = String;

pub type Policy = String;

pub type Filter = String;

pub type Subscriber = String;

pub type Direction = String;

pub type Scope = String;

pub type Correlation = String;

pub type Sequence = u64;

pub type Retention = String;

pub type Backpressure = String;

pub type Ack = String;

pub type Reply = String;

pub type Wire = String;

pub type Codec = String;

pub type Event = String;

pub type Message = String;

/// One typed notice channel: route/transport/delivery model carried by a
/// Container.
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct Channel {
	/// Channel kind.
	pub ChannelKind: ChannelKind::Enum,
	/// Channel identity.
	pub ChannelID: ChannelID,
	/// Route identity.
	pub Route: Route,
	/// Owning table.
	pub Table: Table,
	/// Dispatch identity.
	pub Dispatch: Dispatch,
	/// Delivery policy.
	pub Policy: Policy,
	/// Subscriber filter.
	pub Filter: Filter,
	/// Subscriber identity.
	pub Subscriber: Subscriber,
	/// Direction label.
	pub Direction: Direction,
	/// Scope label.
	pub Scope: Scope,
	/// Correlation identity.
	pub Correlation: Correlation,
	/// Sequence number.
	pub Sequence: Sequence,
	/// Retention policy.
	pub Retention: Retention,
	/// Backpressure policy.
	pub Backpressure: Backpressure,
	/// Ack policy.
	pub Ack: Ack,
	/// Reply policy.
	pub Reply: Reply,
	/// Wire/carrier label.
	pub Wire: Wire,
	/// Codec identity.
	pub Codec: Codec,
	/// Event label.
	pub Event: Event,
	/// Message label.
	pub Message: Message,
	/// Delivery priority.
	pub Priority: String,
	/// Ordering policy.
	pub Ordering: String,
	/// Compression policy.
	pub Compression: String,
	/// Transport hint.
	pub Transport_Hint: String,
}
/// Notice channel type alias (the Channel generic/field type).
pub type NoticeChannel = Channel;
/// Channel route service-transport struct (typed slots, not stringly bag).
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct NoticeChannelRoute {
	/// Route identity.
	pub Route: Route,
	/// Owning table.
	pub Table: Table,
	/// Dispatch identity.
	pub Dispatch: Dispatch,
	/// Direction label.
	pub Direction: Direction,
	/// Scope label.
	pub Scope: Scope,
	/// Subscriber filter.
	pub Filter: Filter,
	/// Subscriber identity.
	pub Subscriber: Subscriber,
}
/// Channel delivery service-transport struct (typed slots, not stringly bag).
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct NoticeChannelDelivery {
	/// Delivery policy.
	pub Policy: Policy,
	/// Retention policy.
	pub Retention: Retention,
	/// Backpressure policy.
	pub Backpressure: Backpressure,
	/// Ack policy.
	pub Ack: Ack,
	/// Reply policy.
	pub Reply: Reply,
	/// Correlation identity.
	pub Correlation: Correlation,
	/// Sequence number.
	pub Sequence: Sequence,
	/// Wire/carrier label.
	pub Wire: Wire,
	/// Codec identity.
	pub Codec: Codec,
	/// Event label.
	pub Event: Event,
	/// Message label.
	pub Message: Message,
}
impl Channel {
	/// Projects the route service-transport part of this channel.
	pub fn Route_Of(&self) -> NoticeChannelRoute {
		NoticeChannelRoute {
			Route: self.Route.clone(),
			Table: self.Table.clone(),
			Dispatch: self.Dispatch.clone(),
			Direction: self.Direction.clone(),
			Scope: self.Scope.clone(),
			Filter: self.Filter.clone(),
			Subscriber: self.Subscriber.clone(),
		}
	}
	/// Projects the delivery service-transport part of this channel.
	pub fn Delivery_Of(&self) -> NoticeChannelDelivery {
		NoticeChannelDelivery {
			Policy: self.Policy.clone(),
			Retention: self.Retention.clone(),
			Backpressure: self.Backpressure.clone(),
			Ack: self.Ack.clone(),
			Reply: self.Reply.clone(),
			Correlation: self.Correlation.clone(),
			Sequence: self.Sequence,
			Wire: self.Wire.clone(),
			Codec: self.Codec.clone(),
			Event: self.Event.clone(),
			Message: self.Message.clone(),
		}
	}
}
// Closed Notice facet catalog (25 facets).
crate::Define_Closed_Module!(
	NoticeFacet,
	Default = Identity,
	Identity,
	Facets,
	Metadata,
	Lifecycle,
	Observation,
	Security,
	Version,
	Presentation,
	TestEvidence,
	Delivery,
	Process,
	Composition,
	Knowledge,
	Buffer,
	Compatibility,
	Performance,
	Localization,
	Environment,
	Session,
	Audit,
	Feature,
	Conflict,
	Diagnostics,
	Extension,
	IdentityAccess
);
impl NoticeFacet::Enum {
	/// The universal relation linking a subject Container to this facet.
	pub const fn Relation(self) -> crate::RelationKind::Enum {
		crate::RelationKind::Enum::Contains
	}
	/// The inverse PartOf relation linking this facet to its subject Container.
	pub const fn Inverse_Relation(self) -> crate::RelationKind::Enum {
		crate::RelationKind::Enum::PartOf
	}
	/// The canonical field names of this facet.
	pub const fn Fields(self) -> &'static [&'static str] {
		match self {
			Self::Identity => {
				&[
					"Identity", "Id", "Key", "Ref", "Alias", "Hash", "Version",
					"Tags",
				]
			},

			Self::Facets => &["Facets", "Facet", "Kind", "Subject", "Value"],

			Self::Metadata => {
				&["Metadata", "TypeSignature", "Shape", "Member", "Family"]
			},

			Self::Lifecycle => {
				&["Lifecycle", "State", "Implementation", "Verification"]
			},

			Self::Observation => {
				&["Observation", "Tests", "Probe", "Measurement"]
			},

			Self::Security => &["Security", "Guard", "OwnerGate", "Authority"],

			Self::Version => {
				&["Version", "Provenance", "Upstream", "Digest", "Certificate"]
			},

			Self::Presentation => {
				&["Presentation", "Capability", "Tier", "Label", "Display"]
			},

			Self::TestEvidence => {
				&["TestEvidence", "Tests", "Certificate", "Verification"]
			},

			Self::Delivery => {
				&[
					"Delivery",

					"SessionScope",

					"Direction",

					"ReplyPolicy",

					"Wire",
				]
			},

			Self::Process => {
				&["Process", "Owner", "Host", "Platform", "Profile"]
			},

			Self::Composition => {
				&[
					"Composition",

					"Members",

					"Schemas",

					"Shard",

					"Union",

					"Join",

					"Merge",

					"Product",

					"Sum",

					"Tuple",

					"Record",

					"HList",

					"Contains",

					"PartOf",

					"Graph",
				]
			},

			Self::Knowledge => {
				&[
					"Knowledge",

					"Schema",

					"Version",

					"Profile",

					"Shard",

					"Provenance",

					"Measurement",

					"Instances",

					"Coverage",

					"Index",

					"Catalog",

					"Buffer",

					"Graph",
				]
			},

			Self::Buffer => {
				&[
					"Buffer",

					"Backing",

					"Layout",

					"Policy",

					"Codec",

					"Version",

					"Measurement",

					"Cursor",

					"Capability",

					"Capacity",

					"Window",

					"Ring",

					"Slice",

					"Stream",

					"Shard",
				]
			},

			Self::Compatibility => {
				&[
					"Compatibility",

					"VersionRange",

					"Overlay",

					"Diff",

					"Migration",

					"Deprecation",

					"Rename",

					"Alias",

					"Fallback",

					"Decision",
				]
			},

			Self::Performance => {
				&[
					"Performance",

					"Latency",

					"Throughput",

					"Cost",

					"Budget",

					"Size",

					"Complexity",

					"Weight",

					"Risk",

					"SupportScore",

					"Coverage",

					"Capacity",

					"Memory",

					"CPU",

					"Concurrency",
				]
			},

			Self::Localization => {
				&[
					"Localization",

					"Locale",

					"Language",

					"Timezone",

					"NLS",

					"MessageCatalog",

					"Translations",

					"Direction",
				]
			},

			Self::Environment => {
				&[
					"Environment",

					"Platform",

					"Architecture",

					"Target",

					"Variant",

					"Profile",

					"Flavor",

					"Host",

					"OS",

					"Toolchain",

					"Configuration",

					"Secrets",
				]
			},

			Self::Session => {
				&[
					"Session",

					"Scope",

					"Correlation",

					"Trace",

					"Causation",

					"Sequence",

					"Lease",

					"Generation",

					"Fence",

					"Cancellation",

					"Deadline",
				]
			},

			Self::Audit => {
				&[
					"Audit",

					"History",

					"Lineage",

					"Parent",

					"DerivedFrom",

					"Commit",

					"Timestamp",

					"Actor",

					"Action",

					"Result",

					"Evidence",

					"Signature",
				]
			},

			Self::Feature => {
				&[
					"Feature",

					"Capability",

					"Flag",

					"Tier",

					"Profile",

					"Variant",

					"Strategy",

					"Implementation",

					"Availability",

					"Gate",
				]
			},

			Self::Conflict => {
				&[
					"Conflict",

					"Resolution",

					"Collision",

					"Override",

					"Merge",

					"Precedence",

					"Winner",

					"Loser",

					"Refusal",

					"Fallback",
				]
			},

			Self::Diagnostics => {
				&[
					"Diagnostics",

					"ErrorTaxonomy",

					"DiagnosticCode",

					"MessageCatalog",

					"Refusal",

					"BoundaryError",

					"Limit",

					"Violation",

					"Warning",

					"Error",

					"Recovery",
				]
			},

			Self::Extension => {
				&[
					"Extension",

					"ExtensionManifest",

					"ExtensionCompatibility",

					"Proposal",

					"Grant",

					"Trust",

					"Signature",

					"VSIX",

					"Engine",

					"Dependency",
				]
			},

			Self::IdentityAccess => {
				&[
					"IdentityAccess",

					"Identity",

					"Id",

					"Key",

					"Ref",

					"Alias",

					"Hash",

					"Version",

					"Tags",

					"Principal",

					"Tenant",

					"Workspace",

					"Session",
				]
			},
		}
	}
}

/// Facet row type for the closed Notice facet families
/// (Identity/Metadata/Lifecycle/Observation/Security/Version/Presentation/
/// TestEvidence/Delivery/Process/...).
pub mod FacetRow {
	use crate::NoticeFacet;

	/// One typed facet row carried by the canonical `Facet =
	/// Container<FacetKind>`.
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
		/// Stable facet identity (Subject/Facet).
		pub ID: String,
		/// Closed facet family.
		pub Facet: super::NoticeFacet::Enum,
		/// Subject Container identity.
		pub Subject: String,
		/// Canonical facet name label.
		pub Name: String,
		/// Facet value (typed text from the canonical row).
		pub Value: String,
		/// Upstream/derived source.
		pub Source: String,
		/// Provenance label.
		pub Provenance: String,
		/// Portable weight.
		pub Weight: u32,
	}
}
/// No facets default (fields can be added through Facets without exploding
/// Container generics).
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	Default,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct NoFacets;
/// Typed facet collection carried by Container: closed facet family ->
/// canonical `Facet` row (linked by Contains/PartOf).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Facets {
	/// Facet rows keyed by the closed facet family.
	pub Rows: BBTreeMap<NoticeFacet::Enum, Facet>,
}
impl Facets {
	/// Builds an empty typed facet collection.
	pub fn New() -> Self { Self::default() }
	/// Inserts or replaces one canonical facet row keyed by its closed facet
	/// family.
	pub fn Insert(&mut self, Row: Facet) {
		let _ = self.Rows.insert(Row.Body.Facet, Row);
	}
	/// Returns the facet row for one closed facet family.
	pub fn Get(&self, Kind: NoticeFacet::Enum) -> Option<&Facet> {
		self.Rows.get(&Kind)
	}
	/// Number of facet rows.
	pub fn Len(&self) -> usize { self.Rows.len() }
	/// Whether the collection carries no facet rows.
	pub fn Is_Empty(&self) -> bool { self.Rows.is_empty() }
	/// Validates every canonical facet row through the Container validation
	/// hook.
	pub fn Validate(&self) -> Result<(), String> {
		for Row in self.Rows.values() {
			Row.Validate()?;
		}
		Ok(())
	}
}
/// Richer typed field rows for
/// Rule/Origin/Measure/Context/Link/Ability/View/Store/Layout/Wire/Shape.
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct RuleFields {
	pub Policy: String,
	pub Guard: String,
	pub Effect: String,
	pub Reply: String,
	pub Tier: String,
	pub Capability: String,
}
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct OriginFields {
	pub Generator: String,
	pub Upstream_Version: String,
	pub Upstream_Digest: String,
	pub Certificate: String,
	pub Source: String,
}

#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct ContextFields {
	pub Session: String,
	pub Window: String,
	pub Profile: String,
	pub Variant: String,
	pub Scope: String,
}
/// Canonical Link slot row: Source/Target/Relation/Label + inverse
/// Part_Of/Contains + Role/Cardinality/Order/Weight.
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct LinkFields {
	pub Source: String,
	pub Target: String,
	pub Relation: String,
	pub Label: String,
	pub Part_Of: String,
	pub Contains: String,
	pub Role: String,
	pub Cardinality: String,
	pub Order: u64,
	pub Weight: u64,
}
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct AbilityFields {
	pub Capability: String,
	pub Tier: String,
	pub Gate: String,
	pub Authority: String,
}
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct ViewFields {
	pub Kind: String,
	pub Selector: String,
	pub Projection: String,
	pub Owner: String,
}
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct StoreFields {
	pub Owner: String,
	pub Kind: String,
	pub Key: String,
	pub Shard: String,
	pub Version: String,
}
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct LayoutFields {
	pub Kind: String,
	pub Backing: String,
	pub Cursor: String,
	pub Shard: String,
}
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct WireFields {
	pub Codec: String,
	pub Transport: String,
	pub Direction: String,
	pub Framing: String,
}
#[derive(
	Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize,
)]
pub struct ShapeFields {
	pub Name: String,
	pub Kind: String,
	pub Signature: String,
	pub Pattern: String,
}
/// Compatibility aliases: every facet alias is the single canonical `Facet =
/// Container<FacetKind>` row; the closed facet family lives in `Body.Facet:
/// NoticeFacet::Enum`.
pub type IdentityFacet = Facet;
pub type FacetsFacet = Facet;
pub type MetadataFacet = Facet;
pub type LifecycleFacet = Facet;
pub type ObservationFacet = Facet;
pub type SecurityFacet = Facet;
pub type VersionFacet = Facet;
pub type PresentationFacet = Facet;
pub type TestEvidenceFacet = Facet;
pub type DeliveryFacet = Facet;
pub type ProcessFacet = Facet;
pub type CompositionFacet = Facet;
pub type KnowledgeFacet = Facet;
pub type BufferFacet = Facet;
pub type CompatibilityFacet = Facet;
pub type PerformanceFacet = Facet;
pub type LocalizationFacet = Facet;
pub type EnvironmentFacet = Facet;
pub type SessionFacet = Facet;
pub type AuditFacet = Facet;
pub type FeatureFacet = Facet;
pub type ConflictFacet = Facet;
pub type DiagnosticsFacet = Facet;
pub type ExtensionFacet = Facet;
pub type IdentityAccessFacet = Facet;
/// Canonical typed facet collection carried by Container (same as
/// `FacetCollection`).
pub type NoticeFacets = Facets;

/// The one Kind trait carrying every associated generic of Container.
pub trait Kind: 'static {
	type Body;
	type Status;
	type Authority;
	type Rule;
	type Origin;
	type Measure;
	type Context;
	type Link;
	type Ability;
	type View;
	type Store;
	type Layout;
	type Wire;
	type Shape;
	type Channel;
	type Facets;
	const Name: &'static str;
	fn Columns() -> &'static [&'static str] { &[] }
	fn Validate(_Body: &Self::Body) -> Result<(), String> { Ok(()) }
}

/// The SINGLE universal row/container constructor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Container<
	Subject: Kind,
	Body = <Subject as Kind>::Body,
	Status = <Subject as Kind>::Status,
	Authority = <Subject as Kind>::Authority,
	Rule = <Subject as Kind>::Rule,
	Origin = <Subject as Kind>::Origin,
	Measure = <Subject as Kind>::Measure,
	Context = <Subject as Kind>::Context,
	Channel = <Subject as Kind>::Channel,
	Link = <Subject as Kind>::Link,
	Ability = <Subject as Kind>::Ability,
	View = <Subject as Kind>::View,
	Store = <Subject as Kind>::Store,
	Layout = <Subject as Kind>::Layout,
	Wire = <Subject as Kind>::Wire,
	Shape = <Subject as Kind>::Shape,
	Facets = <Subject as Kind>::Facets,
> {
	/// Stable container notice identity.
	pub NoticeID: String,
	/// Typed body row.
	pub Body: Body,
	/// Typed status.
	pub Status: Status,
	/// Typed authority.
	pub Authority: Authority,
	/// Typed rule/policy.
	pub Rule: Rule,
	/// Typed origin/provenance.
	pub Origin: Origin,
	/// Typed measure.
	pub Measure: Measure,
	/// Typed context.
	pub Context: Context,
	/// Typed link/relation.
	pub Link: Link,
	/// Typed ability/capability.
	pub Ability: Ability,
	/// Typed view.
	pub View: View,
	/// Typed store.
	pub Store: Store,
	/// Typed layout.
	pub Layout: Layout,
	/// Typed wire/codec.
	pub Wire: Wire,
	/// Typed shape.
	pub Shape: Shape,
	/// Typed channel (route/transport/delivery model).
	pub Channel: Channel,
	/// Typed facets (default NoFacets).
	pub Facets: Facets,
	Marker: std::marker::PhantomData<fn() -> Subject>,
}

impl<
	Subject: Kind,
	Body,
	Status,
	Authority,
	Rule,
	Origin,
	Measure,
	Context,
	Channel,
	Link,
	Ability,
	View,
	Store,
	Layout,
	Wire,
	Shape,
	Facets,
>
	Container<
		Subject,
		Body,
		Status,
		Authority,
		Rule,
		Origin,
		Measure,
		Context,
		Channel,
		Link,
		Ability,
		View,
		Store,
		Layout,
		Wire,
		Shape,
		Facets,
	>
{
	/// Builds one container with explicit fields.
	#[allow(clippy::too_many_arguments)]
	pub fn From_Parts(
		NoticeID: String,
		Body: Body,
		Status: Status,
		Authority: Authority,
		Rule: Rule,
		Origin: Origin,
		Measure: Measure,
		Context: Context,
		Link: Link,
		Ability: Ability,
		View: View,
		Store: Store,
		Layout: Layout,
		Wire: Wire,
		Shape: Shape,
		Channel: Channel,
		Facets: Facets,
	) -> Self {
		Self {
			NoticeID,
			Body,
			Status,
			Authority,
			Rule,
			Origin,
			Measure,
			Context,
			Link,
			Ability,
			View,
			Store,
			Layout,
			Wire,
			Shape,
			Channel,
			Facets,
			Marker: std::marker::PhantomData,
		}
	}
	/// The stable container identity.
	pub fn Id(&self) -> &str { &self.NoticeID }
	/// Describe the container.
	pub fn Describe(&self) -> String
	where
		Subject: Kind,
		Body: std::fmt::Debug, {
		format!("{}:{}", Subject::Name, self.NoticeID)
	}
}

impl<Subject: Kind>
	Container<
		Subject,
		Subject::Body,
		Subject::Status,
		Subject::Authority,
		Subject::Rule,
		Subject::Origin,
		Subject::Measure,
		Subject::Context,
		Subject::Channel,
		Subject::Link,
		Subject::Ability,
		Subject::View,
		Subject::Store,
		Subject::Layout,
		Subject::Wire,
		Subject::Shape,
		Subject::Facets,
	>
where
	Subject::Body: Clone,
	Subject::Status: Default,
	Subject::Authority: Default,
	Subject::Rule: Default,
	Subject::Origin: Default,
	Subject::Measure: Default,
	Subject::Context: Default,
	Subject::Link: Default,
	Subject::Ability: Default,
	Subject::View: Default,
	Subject::Store: Default,
	Subject::Layout: Default,
	Subject::Wire: Default,
	Subject::Shape: Default,
	Subject::Channel: Default,
	Subject::Facets: Default,
{
	/// Builds one container from identity and body with default
	/// authority/rule/origin/measure/context/link/ability/view/store/layout/
	/// wire/shape/channel/facets.
	pub fn From_Body(NoticeID: String, Body: Subject::Body) -> Self {
		Self {
			NoticeID,
			Body,
			Status: Subject::Status::default(),
			Authority: Subject::Authority::default(),
			Rule: Subject::Rule::default(),
			Origin: Subject::Origin::default(),
			Measure: Subject::Measure::default(),
			Context: Subject::Context::default(),
			Link: Subject::Link::default(),
			Ability: Subject::Ability::default(),
			View: Subject::View::default(),
			Store: Subject::Store::default(),
			Layout: Subject::Layout::default(),
			Wire: Subject::Wire::default(),
			Shape: Subject::Shape::default(),
			Channel: Subject::Channel::default(),
			Facets: Subject::Facets::default(),
			Marker: std::marker::PhantomData,
		}
	}
	/// Validate the body through the Kind hook.
	pub fn Validate(&self) -> Result<(), String> {
		Subject::Validate(&self.Body)
	}
	/// Verify equals validate for the core container.
	pub fn Verify(&self) -> Result<(), String> { self.Validate() }
	/// Project the typed body row.
	pub fn Project(&self) -> Subject::Body { self.Body.clone() }
	/// Measure the container as a one-line description.
	pub fn Measure_Text(&self) -> String {
		format!("container {}:{}", Subject::Name, self.NoticeID)
	}
}

// Typed Facet container row kind (one generic facet row).
Define_Container_Kind!(FacetKind, "Facet", FacetRow::Struct);
/// Typed Facet row alias: Facet = Container<FacetKind>.
pub type Facet = Container<FacetKind>;
/// Typed Facets collection alias.
pub type FacetCollection = Facets;

/// Canonical generic typed Container row: `Row<Subject>` is the
/// `Container<Subject>` instance.
pub type Row<Subject> = Container<Subject>;
/// Canonical Item role alias: `Notice<Subject>` is the Container viewed as an
/// Item of its parent.
pub type Notice<Subject> = Container<Subject>;
/// Canonical Item role alias: `Item<Subject>` is the Container viewed as an
/// Item of its parent.
pub type Item<Subject> = Container<Subject>;

use bbtree::unsync::BBTreeMap;
