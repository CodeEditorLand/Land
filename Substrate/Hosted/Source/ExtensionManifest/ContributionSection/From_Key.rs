//! # Hosted::ExtensionManifest::ContributionSection::From_Key: classify one contributes section key

impl super::Enum {
	/// Classify one `contributes` section key; `None` means the key is outside
	/// the closed set and fails the section gate.
	pub fn From_Key(Key: &str) -> Option<Self> {
		Self::All.iter().copied().find(|Each| Each.Key() == Key)
	}
}
