//! # Lexical::Test::Table: compile, table, reference and expansion
//!
//! ## Contract
//!
//! - `Compile::All::Fn`/`Compile::Fn::Fn`/`Compile::Body::Fn` MUST read `L!`
//!   blocks, refuse unlexable or grammar-broken source and name a missing
//!   block.
//! - `Table::From_Block::Fn` MUST build atom/shape rows, refuse duplicates and
//!   panic tokens, and `Table::PipelineTable::Reference`/`Neutral`/`Merge` MUST
//!   preserve rows.
//! - `Table::PipelineTable::Expand` MUST expand calls and pipes and refuse
//!   unknown steps, wrong arity, zero-parameter pipe shapes and trailing
//!   tokens.
//!
//! ## Limits
//!
//! - Fixed synthetic lexicons only; no authored Factory tables.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

//! Schema index: declares the test leaves under `Table/`; each leaf owns one
//! test.

#[path = "Table/Compile_All_And_Fn_Read_Blocks_In_Source_Order.rs"]
pub mod Compile_All_And_Fn_Read_Blocks_In_Source_Order;

#[path = "Table/Compile_Body_Parses_One_Block_Without_A_File.rs"]
pub mod Compile_Body_Parses_One_Block_Without_A_File;

#[path = "Table/Table_Builds_Atom_Shape_Rows_And_Reference.rs"]
pub mod Table_Builds_Atom_Shape_Rows_And_Reference;

#[path = "Table/Table_Refuses_Duplicates_And_Panic_Tokens.rs"]
pub mod Table_Refuses_Duplicates_And_Panic_Tokens;

#[path = "Table/Table_Merge_Lets_Local_Rows_Shadow_Base_By_Name.rs"]
pub mod Table_Merge_Lets_Local_Rows_Shadow_Base_By_Name;

#[path = "Table/Expand_Calls_And_Pipes_Produce_The_Same_Template.rs"]
pub mod Expand_Calls_And_Pipes_Produce_The_Same_Template;

#[path = "Table/Expand_Refuses_Unknown_Names_Wrong_Arity_And_Malformed_Pipes.rs"]
pub mod Expand_Refuses_Unknown_Names_Wrong_Arity_And_Malformed_Pipes;

#[path = "Table/Support.rs"]
pub mod Support;
