//! # LibraryStore::Runtime::Env::Scan: collect the literal keys one text reads in the Land-owned namespaces: `option_env!("X")`, `env!("X")`, `env::var("X")`, `process.env["X"]`

/// Collect the literal keys one text reads in the Land-owned namespaces:
/// `option_env!("X")`, `env!("X")`, `env::var("X")`, `process.env["X"]` and
/// `process.env.X`.
pub(super) fn Fn(Text: &str, Into: &mut bbtree::unsync::BBTreeSet<String>) {
	Hosted::Code::EnvKeys::Fn(Text, &["Tier", "Product", "Network"], Into);
}

/// Collect the literal keys one file reads in the Land-owned namespaces,
/// streaming the file through `Hosted::Code::EnvKeys::Read`.
pub(super) fn Read(
	Path: &std::path::Path,

	Into: &mut bbtree::unsync::BBTreeSet<String>,
) -> std::io::Result<()> {
	Hosted::Code::EnvKeys::Read(Path, &["Tier", "Product", "Network"], Into)
}

use super::*;
