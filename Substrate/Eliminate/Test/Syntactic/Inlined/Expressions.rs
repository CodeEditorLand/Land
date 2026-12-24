//! # Eliminate::Test::Syntactic::Inlined::Expressions: categorized test leaves
//!
//! Schema index: declares the test leaves under `Expressions/`; each leaf owns
//! one test.

#[path = "Expressions/URLPatternInlined.rs"]
pub mod URLPatternInlined;

#[path = "Expressions/MatchExprInlined.rs"]
pub mod MatchExprInlined;

#[path = "Expressions/BlockExprInlined.rs"]
pub mod BlockExprInlined;

#[path = "Expressions/TypeAnnotationKept.rs"]
pub mod TypeAnnotationKept;

#[path = "Expressions/NestedScopeInlined.rs"]
pub mod NestedScopeInlined;

#[path = "Expressions/BorrowInlined.rs"]
pub mod BorrowInlined;

#[path = "Expressions/PositionDtoInlined.rs"]
pub mod PositionDtoInlined;
