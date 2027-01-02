//! # Tabular::Test::Address::Support::Scratch: a scratch root with Element and Substrate/Store directories

pub fn Fn(Name: &str) -> std::path::PathBuf {
	let Root = TestSupport::Scratch::Dir::Fn("TabularAddress", Name);

	std::fs::create_dir_all(Root.join("Element")).expect("Element dir");

	std::fs::create_dir_all(Root.join("Substrate").join("Store"))
		.expect("Substrate dir");

	Root
}

use Tabular::Storage::Address;
