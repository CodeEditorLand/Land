//! # Carrier::Ontology::Identity: canonical Type ontology identity aliases
//!
//! ## Contract
//!
//! - `TypeID` is the canonical stable identity of one `TypeDescriptor` row; it
//!   is the `NoticeID`/`EntityID` identity space (one identity space, no
//!   parallel identifier).
//! - `FamilyID` is the canonical stable identity of one type family descriptor.
//! - Canonical acronym casing is mandatory: `TypeID`/`FamilyID`, never
//!   `TypeId`/`FamilyID`.
//!
//! ## Limits
//!
//! - Identity aliases only; construction and validation live in `Descriptor`
//!   and `Validation`.

/// Stable type identity: the canonical `NoticeID`/`EntityID` identity space.
pub type TypeID = crate::NoticeID;

/// Stable type family identity.
pub type FamilyID = String;

/// Canonical human-readable type name.
pub type TypeName = String;
