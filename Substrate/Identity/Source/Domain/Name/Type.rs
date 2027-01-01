//! # Identity::Domain::Name::Type: the domain string one question is separated by
//!
//! ## Contract
//!
//! - `DomainNameType`: the domain string one question is separated by.
//! - `Type::Text(&self) -> &str`: the domain string itself.
//!
//! ## Limits
//!
//! - Does not parse a namespace back into a question.
//! - Does not validate schema values beyond `Schema::Value`.
//!
//! Schema index: this file holds `Name::Type::Type` and declares `Text`.

pub mod Text;

/// The domain string one question is separated by.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DomainNameType(pub(super) String);

// Carrier subject Kind for one domain name row.
Carrier::Define_Container_Kind!(
	DomainNameKind,
	"IdentityDomainName",
	DomainNameType
);

/// Canonical Container row carrying one domain name row as its Body.
pub type DomainNameContainer = Carrier::Container<DomainNameKind>;

/// Canonical Item-role alias for one domain name row Container row.
pub type DomainNameNotice = Carrier::Notice<DomainNameKind>;

impl DomainNameType {
	/// Wraps one domain name row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> DomainNameContainer {
		DomainNameContainer::From_Body(NoticeID.into(), self.clone())
	}
}
