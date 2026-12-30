//! # Connective::Test::Build::Emit: categorized test leaves
//!
//! Schema index: declares the test leaves under `Emit/`; each leaf owns one
//! test.

#[path = "Emit/Watch_And_Watch_Env_Deduplicate_While_Exact_Keeps_Duplicates.rs"]
pub mod Watch_And_Watch_Env_Deduplicate_While_Exact_Keeps_Duplicates;

#[path = "Emit/Watch_Existing_Records_Only_Existing_Paths.rs"]
pub mod Watch_Existing_Records_Only_Existing_Paths;

#[path = "Emit/Set_Flag_Value_Check_And_Warn_Replace_Or_Deduplicate.rs"]
pub mod Set_Flag_Value_Check_And_Warn_Replace_Or_Deduplicate;

#[path = "Emit/Lines_Render_In_Stable_Category_Order.rs"]
pub mod Lines_Render_In_Stable_Category_Order;

#[path = "Emit/From_Cfg_Adds_Flags_Values_And_Checks.rs"]
pub mod From_Cfg_Adds_Flags_Values_And_Checks;

#[path = "Emit/Merge_Keeps_This_Records_Order_And_Replaces_Overlapping_Values.rs"]
pub mod Merge_Keeps_This_Records_Order_And_Replaces_Overlapping_Values;

#[path = "Emit/Validate_Refuses_Line_Breaks_And_Tabs_In_Every_Field.rs"]
pub mod Validate_Refuses_Line_Breaks_And_Tabs_In_Every_Field;
