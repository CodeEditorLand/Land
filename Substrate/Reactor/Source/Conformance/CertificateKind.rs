//! # Reactor::Conformance::CertificateKind: Container row Kind for one conformance certificate
//!
//! ## Contract
//!
//! - `CertificateKind` implements canonical `Carrier::Kind` with `Body =
//!   Certificate`; `CertificateContainer = Carrier::Container<CertificateKind>`
//!   is the canonical Container row carrying one conformance certificate, and
//!   `CertificateNotice` is its Item-role alias.
//! - `Certificate::Into_Container(NoticeID)` wraps one certificate body with
//!   its identity and canonical Carrier slots; no parallel certificate row root
//!   exists.
//!
//! ## Limits
//!
//! - Domain body row only; persistence and generated projections stay with
//!   Store::Derived and Maintain.

Carrier::Define_Container_Kind!(
	CertificateKind,
	"ConformanceCertificate",
	Certificate
);

/// Canonical Container row carrying one conformance certificate as its Body.
pub type CertificateContainer = Carrier::Container<CertificateKind>;

/// Canonical Item-role alias for one conformance certificate Container row.
pub type CertificateNotice = Carrier::Notice<CertificateKind>;

impl Certificate {
	/// Wraps this certificate in one canonical Container row with its identity.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> CertificateContainer {
		CertificateContainer::From_Body(NoticeID.into(), self.clone())
	}
}

use super::Certificate;
