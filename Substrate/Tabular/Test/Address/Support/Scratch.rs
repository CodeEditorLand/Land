//! # Tabular::Test::Address::Support::Scratch

pub fn Fn(Name:&str) -> std::path::PathBuf {

	let Root = std::env::temp_dir()
		.join(format!("TabularAddress-{Name}-{}.dir", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(Root.join("Element")).expect("Element dir");

	std::fs::create_dir_all(Root.join("Substrate").join("Store"))
		.expect("Substrate dir");

	Root
}

use Tabular::Storage::Address;
