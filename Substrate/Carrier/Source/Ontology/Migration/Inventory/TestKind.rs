//! # Carrier::Ontology::Migration::Inventory::TestKind: closed test declaration label
//!
//! ## Contract
//!
//! - `Enum` is the closed test-declaration label recorded by `TestRow`:
//!   `TestFn`, `DeclareTest`, `UnitControl`, `VitestIt`, `VitestDescribe`;
//!   default `TestFn`.
//!
//! ## Limits
//!
//! - Label only; test discovery and anchor derivation stay with the Maintain
//!   test-inventory owner.

crate::Define_Closed_Enum!(
	Enum,
	Default = TestFn,
	TestFn,
	DeclareTest,
	UnitControl,
	VitestIt,
	VitestDescribe
);
