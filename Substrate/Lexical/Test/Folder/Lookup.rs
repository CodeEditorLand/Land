//! # Lexical::Test::Folder::Lookup: categorized test leaves
//!
//! Schema index: declares the test leaves under `Lookup/`; each leaf owns one
//! test.

#[path = "Lookup/Index_Finds_Atoms_By_Arity_And_Shapes_By_Name.rs"]
pub mod Index_Finds_Atoms_By_Arity_And_Shapes_By_Name;

#[path = "Lookup/Fold_Composes_Atoms_And_Shapes_Into_A_Template.rs"]
pub mod Fold_Composes_Atoms_And_Shapes_Into_A_Template;

#[path = "Lookup/Fold_Refuses_Bad_Pipes_Unknown_Steps_And_Arity.rs"]
pub mod Fold_Refuses_Bad_Pipes_Unknown_Steps_And_Arity;

#[path = "Lookup/Fold_Refuses_Empty_Pipes_And_Non_Template_Atoms.rs"]
pub mod Fold_Refuses_Empty_Pipes_And_Non_Template_Atoms;
