//! # Composite::Test::Catalogue::Vocabulary: categorized test leaves
//!
//! Schema index: declares the test leaves under `Vocabulary/`; each leaf owns
//! one test.

#[path = "Vocabulary/Seal_Digests_Verify_And_Canonicalise.rs"]
pub mod Seal_Digests_Verify_And_Canonicalise;

#[path = "Vocabulary/Predicate_Composition.rs"]
pub mod Predicate_Composition;

#[path = "Vocabulary/Level_All_Depth_Parse_And_Name.rs"]
pub mod Level_All_Depth_Parse_And_Name;
