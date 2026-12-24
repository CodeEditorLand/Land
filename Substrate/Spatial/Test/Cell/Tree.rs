//! # Spatial::Test::Cell::Tree: categorized test leaves
//!
//! Schema index: declares the test leaves under `Tree/`; each leaf owns one
//! test.

#[path = "Tree/Contains_And_Range_Select_The_Subtree.rs"]
pub mod Contains_And_Range_Select_The_Subtree;

#[path = "Tree/Token_Trims_Trailing_Zeros.rs"]
pub mod Token_Trims_Trailing_Zeros;

#[path = "Tree/Cover_Sorts_Dedups_And_Filters_Valid_Keys.rs"]
pub mod Cover_Sorts_Dedups_And_Filters_Valid_Keys;

#[path = "Tree/Path_Cells_And_Validate_Helpers_Split_And_Refuse.rs"]
pub mod Path_Cells_And_Validate_Helpers_Split_And_Refuse;

#[path = "Tree/Cell_Of_Path_Makes_Prefixes_Ancestors_And_Refuses_Depth.rs"]
pub mod Cell_Of_Path_Makes_Prefixes_Ancestors_And_Refuses_Depth;
