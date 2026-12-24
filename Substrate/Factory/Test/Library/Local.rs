//! # Factory::Test::Library::Local: local lexeme compilation and loading
//!
//! ## Contract
//!
//! - A local `L! { local V ... }` block MUST compile, inherit the shared
//!   shapes, expand through `V!` and be found by `Local::Find::Fn`.
//! - The S2 domain lexicon MUST live only as a local fixture in these tests.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Local/Local_Lexeme_Expands.rs"]
pub mod Local_Lexeme_Expands;

#[path = "Local/Local_Lexeme_Inherits_Shared_Shapes.rs"]
pub mod Local_Lexeme_Inherits_Shared_Shapes;

#[path = "Local/Local_Loader_Finds_Named_Table.rs"]
pub mod Local_Loader_Finds_Named_Table;

#[path = "Local/S2_Lexicon_Authored_Only_In_Factory.rs"]
pub mod S2_Lexicon_Authored_Only_In_Factory;
