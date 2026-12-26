//! # Tabular::Test::Address::Root_Finds_Nearest_Land_Ancestor_And_Falls_Back_Outside

#[test]
fn Fn() {

	let Root = Scratch("root");

	let Store = Root.join("Substrate").join("Store").join("Knowledge.redb");

	assert_eq!(Address::Root::Fn(&Store).unwrap(), Root);

	let Outside = std::env::temp_dir()
		.join(format!("TabularAddress-Outside-{}.dir", std::process::id()));

	let _ = std::fs::remove_dir_all(&Outside);

	let Outside_Store = Outside.join("Sub").join("Knowledge.redb");

	std::fs::create_dir_all(Outside_Store.parent().unwrap())
		.expect("outside store dir");

	assert_eq!(Address::Root::Fn(&Outside_Store).unwrap(), Outside.join("Sub"));

	let _ = std::fs::remove_dir_all(&Root);

	let _ = std::fs::remove_dir_all(&Outside);
}

use Tabular::Storage::Address;

use crate::Support::Scratch::Fn as Scratch;
