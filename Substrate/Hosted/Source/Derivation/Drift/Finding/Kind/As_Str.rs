//! # Hosted::Derivation::Drift::Finding::Kind::As_Str: canonical spelling of the finding class

impl super::Enum {
	/// Canonical spelling of the finding class.
	pub fn As_Str(&self) -> &'static str {
		match self {
			Self::StaleInput => "StaleInput",

			Self::MissingInput => "MissingInput",

			Self::ExtraInput => "ExtraInput",

			Self::StaleOutput => "StaleOutput",

			Self::MissingOutput => "MissingOutput",

			Self::ExtraOutput => "ExtraOutput",

			Self::StaleRows => "StaleRows",

			Self::MissingRows => "MissingRows",

			Self::ExtraRows => "ExtraRows",

			Self::FindingError => "FindingError",

			Self::CertificateProblem => "CertificateProblem",

			Self::CertificateDrift => "CertificateDrift",
		}
	}
}
