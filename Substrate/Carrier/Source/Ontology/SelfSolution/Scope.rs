//! # Carrier::Ontology::SelfSolution::Scope: exactness scope and required Containers
//!
//! ## Contract
//!
//! - RequiredContainer is one required Container row in an exactness scope:
//!   ContainerID, Name, Kind, Owner, Plane, lifecycle Status
//!   (NoticeStatus::Enum) and Required flag.
//! - Scope = Container<ScopeKind> carries ScopeID, Name, MetaLevel,
//!   ObjectLevel, Allow_Unresolved and Required rows. Exactness is
//!   scope-relative and stratified: MetaLevel == ObjectLevel + 1 (meta-level
//!   n+1 describes object-level n), a scope never contains itself, and an exact
//!   scope allows zero unresolved rows.
//! - Coverage counts required Containers that are not
//!   Missing/Stub/FallbackOnly/Disabled; Fulfillment counts required Containers
//!   with Status Verified; Progress is done/total.
//!
//! ## Limits
//!
//! - Scope row and its predicates only; exactness measurement lives in
//!   Report::Check_Exactness.

/// One required Container row of an exactness scope.
pub mod RequiredContainer {
	/// Typed required-container row.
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
		/// Stable required Container identity (same space as NoticeID/TypeID).
		pub ContainerID: String,

		/// Canonical name.
		pub Name: String,

		/// Canonical kind label of the required Container.
		pub Kind: String,

		/// Owning crate/module/Element.
		pub Owner: String,

		/// Owning realization plane label.
		pub Plane: String,

		/// Canonical lifecycle status.
		pub Status: crate::NoticeStatus::Enum,

		/// Whether the Container is required for exactness.
		pub Required: bool,
	}

	impl Struct {
		/// Builds one required Container row.
		pub fn New(
			ContainerID: &str,
			Name: &str,
			Kind: &str,
			Owner: &str,
			Plane: &str,
			Status: crate::NoticeStatus::Enum,
			Required: bool,
		) -> Self {
			Self {
				ContainerID: ContainerID.to_string(),
				Name: Name.to_string(),
				Kind: Kind.to_string(),
				Owner: Owner.to_string(),
				Plane: Plane.to_string(),
				Status,
				Required,
			}
		}

		/// Whether the Container is covered (not
		/// Missing/Stub/FallbackOnly/Disabled).
		pub fn Is_Covered(&self) -> bool {
			!matches!(
				self.Status,
				crate::NoticeStatus::Enum::Missing
					| crate::NoticeStatus::Enum::Stub
					| crate::NoticeStatus::Enum::FallbackOnly
					| crate::NoticeStatus::Enum::Disabled
			)
		}

		/// Whether the Container is fulfilled (Status Verified).
		pub fn Is_Fulfilled(&self) -> bool {
			matches!(self.Status, crate::NoticeStatus::Enum::Verified)
		}
	}
}

/// Typed body row of one exactness Scope Container.
pub mod ScopeRow {
	/// One scope row.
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
		/// Stable scope identity.
		pub ScopeID: String,

		/// Canonical scope name.
		pub Name: String,

		/// Meta-level n+1 that describes the object-level rows.
		pub MetaLevel: u8,

		/// Object-level n described by the meta-level.
		pub ObjectLevel: u8,

		/// Explicit unresolved allowance; zero for an exact scope.
		pub Allow_Unresolved: u64,

		/// Required Container rows of the scope.
		pub Required: Vec<super::RequiredContainer::Struct>,
	}
}

crate::Define_Container_Kind!(
	ScopeKind,
	"Scope",
	ScopeRow::Struct,
	super::Validation::Validate_Scope_Body
);

/// Canonical exactness scope row: Scope = Container<ScopeKind>.
pub type Scope = crate::Container<ScopeKind>;

impl Scope {
	/// Builds one stratified scope (MetaLevel 1 describes ObjectLevel 0, zero
	/// unresolved allowance).
	pub fn New(ScopeID: &str, Name: &str) -> Self {
		Self::From_Body(
			ScopeID.to_string(),
			ScopeRow::Struct {
				ScopeID: ScopeID.to_string(),
				Name: Name.to_string(),
				MetaLevel: 1,
				ObjectLevel: 0,
				Allow_Unresolved: 0,
				Required: Vec::new(),
			},
		)
	}

	/// Adds one required Container row.
	pub fn With_Required(
		mut self,
		Row: super::RequiredContainer::Struct,
	) -> Self {
		self.Body.Required.push(Row);
		self
	}

	/// Whether the scope is stratified (meta-level n+1 describes object-level
	/// n).
	pub fn Stratified(&self) -> bool {
		self.Body.MetaLevel == self.Body.ObjectLevel.saturating_add(1)
	}

	/// Whether the scope allows zero unresolved rows.
	pub fn Is_Exact_Scope(&self) -> bool { self.Body.Allow_Unresolved == 0 }

	/// Number of required Container rows.
	pub fn Required_Count(&self) -> crate::ContainerCount {
		crate::ContainerCount::New(
			self.Body.Required.iter().filter(|Each| Each.Required).count()
				as u64,
		)
	}

	/// Number of covered required Container rows.
	pub fn Covered_Count(&self) -> crate::ContainerCount {
		crate::ContainerCount::New(
			self.Body
				.Required
				.iter()
				.filter(|Each| Each.Required && Each.Is_Covered())
				.count() as u64,
		)
	}

	/// Number of fulfilled required Container rows.
	pub fn Fulfilled_Count(&self) -> crate::ContainerCount {
		crate::ContainerCount::New(
			self.Body
				.Required
				.iter()
				.filter(|Each| Each.Required && Each.Is_Fulfilled())
				.count() as u64,
		)
	}
}
