//! # LibraryStore::Test::Discard::unhandled_and_routed_refuse_a_missing_route: unhandled and routed refuse a missing route
//!
//! ## Contract
//!
//! - `Fn` pins the `unhandled_and_routed_refuse_a_missing_route` case as
//!   authored.

#[test]
fn Fn() {

	let Err(Error) = Discard::Unhandled::Fn("x:y") else {
		panic!("an unhandled command must be an error");
	};

	assert!(Error.contains("unimplemented"));

	assert!(Discard::Routed::Fn(None, "x:y").is_err());

	assert_eq!(
		Discard::Routed::Fn(Some(Ok(serde_json::json!(1))), "x:y")
			.expect("routed"),

		serde_json::json!(1)
	);
}

use LibraryStore::Foundation::Discard;
