//! # Hosted::ExtensionCompatibility::Test::Engine: engine range semantics and engine object evaluation unit tests
//!
//! ## Contract
//!
//! - One leaf per original unit test; each test function is named `Fn` and
//!   keeps its original body and assertions unchanged.
//!
//! ## Limits
//!
//! - Pure value evaluation; no file system or network access.

mod Allow_Engine_Ranges_With_Shared_Semantics;

mod Check_Engine_Object_Preserving_Missing_And_Empty_Product_Rules;

mod Emit_Held_Law_Rows_For_Engine_Compatibility_Coverage;
