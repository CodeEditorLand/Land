//! # Carrier::Ontology::UniversalType: typed metadata view over one type descriptor
//!
//! ## Contract
//!
//! - `UniversalType = Container<UniversalTypeKind>` is a metadata view holding
//!   an optional `TypeDescriptor` row plus its typed `Roles` and `Capabilities`
//!   (multiple allowed); it is not a parallel root and never re-declares
//!   descriptor rows.
//! - `UniversalType::New(Descriptor)` copies roles/capabilities from the
//!   descriptor and uses its `TypeID` as the Container identity;
//!   `With_Role`/`With_Capability` extend the view.
//! - Absence law L7: the optional descriptor is `Option<TypeDescriptor>`;
//!   validation refuses a view without a descriptor, roles or capabilities.
//!
//! ## Limits
//!
//! - Metadata view only; validation lives in `Validation`, persistence in
//!   Store::Derived.

/// Typed body row of one `UniversalType` Container.
pub mod UniversalTypeRow {
	/// One universal type metadata view row.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct Struct {
		/// Descriptor row this view classifies (absent until resolved).
		pub Descriptor: Option<super::super::Descriptor::TypeDescriptor>,

		/// Roles the type plays (multiple allowed).
		pub Roles: Vec<super::super::Classification::TypeRole::Enum>,

		/// Capabilities the type carries (multiple allowed).
		pub Capabilities: Vec<super::super::Capabilities::Capability::Enum>,
	}
}

/// Kind of the canonical `UniversalType = Container<UniversalTypeKind>`
/// metadata view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UniversalTypeKind;

impl Kind for UniversalTypeKind {
	type Body = UniversalTypeRow::Struct;

	type Status = NoticeStatus::Enum;

	type Authority = String;

	type Rule = RuleFields;

	type Origin = OriginFields;

	type Measure = ContainerMeasure;

	type Context = ContextFields;

	type Link = LinkFields;

	type Ability = AbilityFields;

	type View = ViewFields;

	type Store = StoreFields;

	type Layout = LayoutFields;

	type Wire = WireFields;

	type Shape = ShapeFields;

	type Channel = Channel;

	type Facets = Facets;

	const Name: &'static str = "UniversalType";

	fn Validate(Body: &Self::Body) -> Result<(), String> {
		super::Validation::Validate_UniversalType_Body(Body)
	}
}

/// Canonical universal type metadata view: `Container<UniversalTypeKind>`.
pub type UniversalType = Container<UniversalTypeKind>;

impl UniversalType {
	/// Builds one metadata view from a descriptor (roles/capabilities copied).
	pub fn New(Descriptor: TypeDescriptor) -> Self {
		let Roles = Descriptor.Body.Roles.clone();

		let Capabilities = Descriptor.Body.Capabilities.clone();

		let ID = Descriptor.Body.TypeID.clone();

		Self::From_Body(
			ID,
			UniversalTypeRow::Struct {
				Descriptor: Some(Descriptor),
				Roles,
				Capabilities,
			},
		)
	}

	/// The descriptor this view classifies, when resolved.
	pub fn Descriptor_Of(&self) -> Option<&TypeDescriptor> {
		self.Body.Descriptor.as_ref()
	}

	/// Whether the view plays one role.
	pub fn Has_Role(&self, Role: TypeRole::Enum) -> bool {
		self.Body.Roles.contains(&Role)
	}

	/// Whether the view carries one capability.
	pub fn Has_Capability(&self, Value: Capability::Enum) -> bool {
		self.Body.Capabilities.contains(&Value)
	}

	/// Adds one role when absent.
	pub fn With_Role(mut self, Role: TypeRole::Enum) -> Self {
		if !self.Body.Roles.contains(&Role) {
			self.Body.Roles.push(Role);
		}

		self
	}

	/// Adds one capability when absent.
	pub fn With_Capability(mut self, Value: Capability::Enum) -> Self {
		if !self.Body.Capabilities.contains(&Value) {
			self.Body.Capabilities.push(Value);
		}

		self
	}
}

use super::{
	Capabilities::Capability,
	Classification::TypeRole,
	Descriptor::TypeDescriptor,
	Prelude::*,
};
