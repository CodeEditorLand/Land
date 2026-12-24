//! # Eliminate::Stage::TypeScript::Tests::Functions::Kept: categorized test leaves
//!
//! Schema index: declares the test leaves under `Kept/`; each leaf owns one
//! test.

#[path = "Kept/ThisFunctionKept.rs"]
pub mod ThisFunctionKept;

#[path = "Kept/RecursiveFunctionKept.rs"]
pub mod RecursiveFunctionKept;

#[path = "Kept/FunctionMemberKept.rs"]
pub mod FunctionMemberKept;

#[path = "Kept/FunctionConstructedKept.rs"]
pub mod FunctionConstructedKept;

#[path = "Kept/ShadowedFunctionKept.rs"]
pub mod ShadowedFunctionKept;

#[path = "Kept/FunctionDeclarationCommentKept.rs"]
pub mod FunctionDeclarationCommentKept;
