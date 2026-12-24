//! # LibraryStore::Runtime::Env::Scan

use super::*;

/// Collect the literal keys one text reads in the Land-owned namespaces:
/// `option_env!("X")`, `env!("X")`, `env::var("X")`, `process.env["X"]` and
/// `process.env.X`.
pub(super) fn Fn(Text:&str, Into:&mut bbtree::unsync::BBTreeSet<String>) {
	::Hosted::Code::EnvKeys::Fn(Text, &["Tier", "Product", "Network"], Into);
}
