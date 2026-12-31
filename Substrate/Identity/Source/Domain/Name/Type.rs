//! # Identity::Domain::Name::Type: the domain string one question is separated by
//!
//! ## Contract
//!
//! - `Type`: the domain string one question is separated by.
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
