//! # LibraryStore::Runtime::Env::Land_Key: whether a key is in a Land-owned env namespace (`Tier*`, `Product*`, `Network*`): a prefix followed by an uppercase letter or digit, not the bare spellings

/// Whether a key is in a Land-owned env namespace (`Tier*`, `Product*`,
/// `Network*`): a prefix followed by an uppercase letter or digit, so the
/// bare runtime spellings (`Product`, `Tier`) are not namespace keys.
pub(super) fn Fn(Key: &str) -> bool {
	Hosted::Code::EnvKey::Fn(Key, &["Tier", "Product", "Network"])
}

use super::*;
