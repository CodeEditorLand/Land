//! # Factory::Test::Expand::Tree: authored tree expansion and provider binds
//!
//! ## Contract
//!
//! - `Tree::Out::Fn` mirrors an authored tree, expands lexemes, writes
//!   `Report.tsv`, is idempotent and refuses a missing authored directory.
//! - `Tree::OutWith::Fn` expands with a provider and `Tree::Out::Fn` refuses a
//!   bind without one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Tree/Tree_Out_Expands_Authored_Tree_And_Writes_Report.rs"]
pub mod Tree_Out_Expands_Authored_Tree_And_Writes_Report;

#[path = "Tree/Tree_Out_With_Provider_Resolves_And_Refuses_Bind.rs"]
pub mod Tree_Out_With_Provider_Resolves_And_Refuses_Bind;

#[path = "Tree/Tree_Out_Strips_Inner_Block_Doc_Comments.rs"]
pub mod Tree_Out_Strips_Inner_Block_Doc_Comments;
