//! # Carrier::Ontology::Capabilities: closed Capability family and typed role/capability profiles
//!
//! ## Contract
//!
//! - `Capability::SchemeCapabilityEnum` is the closed capability family:
//!   Contain, Store, Organize, Notify, Announce, Transform, Separate, Generate,
//!   Observe, Reference; each capability maps to a canonical `TypeRole` and
//!   communication/structure capabilities are marked.
//! - `CapabilityProfile::Struct` is a typed `{ Roles, Capabilities }` pair;
//!   descriptors and `UniversalType` carry multiple roles/capabilities (no
//!   inheritance tree, no stringly bag).
//! - `Container` is the Structure-family role (Container role:
//!   Contain/Store/Organize/Separate); `Notice` is the Information-family role
//!   (Subject/Communicator/Contained roles: Notify/Announce/Reference/Observe).
//!
//! ## Limits
//!
//! - Classification metadata only; capability enforcement belongs to owning
//!   gates/validators.

// Closed capability family: what a type can do in the Container/Notice algebra.
crate::Define_Closed_Module!(
	Capability,
	Default = Contain,
	Contain,
	Store,
	Organize,
	Notify,
	Announce,
	Transform,
	Separate,
	Generate,
	Observe,
	Reference
);

/// Typed role/capability profile carried by descriptors and `UniversalType`.
pub mod CapabilityProfile {
	/// One typed profile: multiple roles and multiple capabilities.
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
		/// Roles this profile plays.
		pub Roles: Vec<super::super::Classification::TypeRole::Enum>,

		/// Capabilities this profile carries.
		pub Capabilities: Vec<super::Capability::Enum>,
	}

	impl Struct {
		/// Builds an empty profile.
		pub fn New() -> Self { Self::default() }

		/// Adds one role when absent.
		pub fn With_Role(
			mut self,
			Value: super::super::Classification::TypeRole::Enum,
		) -> Self {
			if !self.Roles.contains(&Value) {
				self.Roles.push(Value);
			}
			self
		}

		/// Adds one capability when absent.
		pub fn With_Capability(
			mut self,
			Value: super::Capability::Enum,
		) -> Self {
			if !self.Capabilities.contains(&Value) {
				self.Capabilities.push(Value);
			}
			self
		}

		/// Whether the profile plays one role.
		pub fn Has_Role(
			&self,
			Value: super::super::Classification::TypeRole::Enum,
		) -> bool {
			self.Roles.contains(&Value)
		}

		/// Whether the profile carries one capability.
		pub fn Has_Capability(&self, Value: super::Capability::Enum) -> bool {
			self.Capabilities.contains(&Value)
		}

		/// Validates that the profile declares at least one role and one
		/// capability.
		pub fn Validate(&self) -> Result<(), String> {
			if self.Roles.is_empty() {
				return Err(String::from(
					"a capability profile needs at least one role",
				));
			}

			if self.Capabilities.is_empty() {
				return Err(String::from(
					"a capability profile needs at least one capability",
				));
			}

			Ok(())
		}
	}
}

/// Container = Structure-family role: Container role with structure
/// capabilities.
pub const Container_Roles: &[super::Classification::TypeRole::Enum] =
	&[super::Classification::TypeRole::Enum::Container];

/// Container = Structure-family capabilities.
pub const Container_Capabilities: &[Capability::Enum] = &[
	Capability::Enum::Contain,
	Capability::Enum::Store,
	Capability::Enum::Organize,
	Capability::Enum::Separate,
];

/// Notice = Information-family role: Subject/Communicator/Contained roles.
pub const Notice_Roles: &[super::Classification::TypeRole::Enum] = &[
	super::Classification::TypeRole::Enum::Subject,
	super::Classification::TypeRole::Enum::Communicator,
	super::Classification::TypeRole::Enum::Contained,
];

/// Notice = Information-family capabilities.
pub const Notice_Capabilities: &[Capability::Enum] = &[
	Capability::Enum::Notify,
	Capability::Enum::Announce,
	Capability::Enum::Reference,
	Capability::Enum::Observe,
];

/// Builds the canonical Container profile (Structure family role).
pub fn Container_Profile() -> CapabilityProfile::Struct {
	CapabilityProfile::Struct {
		Roles: Container_Roles.to_vec(),

		Capabilities: Container_Capabilities.to_vec(),
	}
}

/// Builds the canonical Notice profile (Information family role).
pub fn Notice_Profile() -> CapabilityProfile::Struct {
	CapabilityProfile::Struct {
		Roles: Notice_Roles.to_vec(),

		Capabilities: Notice_Capabilities.to_vec(),
	}
}

/// Closed-family projections: capability -> role and communication/structure
/// predicates (stay next to the family per Define_Closed_Module! contract).
impl Capability::Enum {
	/// Canonical role of this capability.
	pub const fn Role(self) -> super::Classification::TypeRole::Enum {
		match self {
			Self::Contain => super::Classification::TypeRole::Enum::Container,

			Self::Store => super::Classification::TypeRole::Enum::Container,

			Self::Organize => super::Classification::TypeRole::Enum::Container,

			Self::Notify => super::Classification::TypeRole::Enum::Communicator,

			Self::Announce => {
				super::Classification::TypeRole::Enum::Communicator
			},

			Self::Transform => super::Classification::TypeRole::Enum::Origin,

			Self::Separate => super::Classification::TypeRole::Enum::Origin,

			Self::Generate => super::Classification::TypeRole::Enum::Origin,

			Self::Observe => super::Classification::TypeRole::Enum::Observer,

			Self::Reference => super::Classification::TypeRole::Enum::Subject,
		}
	}

	/// Whether this capability is a communication capability (Notify/Announce).
	pub const fn Is_Communication(self) -> bool {
		matches!(self, Self::Notify | Self::Announce)
	}

	/// Whether this capability is a structure capability
	/// (Contain/Store/Organize/Separate).
	pub const fn Is_Structure(self) -> bool {
		matches!(
			self,
			Self::Contain | Self::Store | Self::Organize | Self::Separate
		)
	}
}
