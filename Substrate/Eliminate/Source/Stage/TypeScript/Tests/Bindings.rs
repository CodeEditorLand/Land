//! # Eliminate::Stage::TypeScript::Tests::Bindings: categorized test leaves
//!
//! Schema index: declares the test leaves under `Bindings/`; each leaf owns one
//! test.

#[path = "Bindings/LoaderLoopKept.rs"]
pub mod LoaderLoopKept;

#[path = "Bindings/AdjacentFirstInlined.rs"]
pub mod AdjacentFirstInlined;

#[path = "Bindings/CollisionBeforeReadKept.rs"]
pub mod CollisionBeforeReadKept;

#[path = "Bindings/MemberReadPastStatementKept.rs"]
pub mod MemberReadPastStatementKept;

#[path = "Bindings/TemplateWithExpressionKept.rs"]
pub mod TemplateWithExpressionKept;

#[path = "Bindings/TypedConstCarriesAnnotation.rs"]
pub mod TypedConstCarriesAnnotation;

#[path = "Bindings/ExportInitialiserInlined.rs"]
pub mod ExportInitialiserInlined;

#[path = "Bindings/SequenceArgumentParenthesised.rs"]
pub mod SequenceArgumentParenthesised;

#[path = "Bindings/DeclarationCommentKept.rs"]
pub mod DeclarationCommentKept;

#[path = "Bindings/LeadingCommentCarriedWhenOptIn.rs"]
pub mod LeadingCommentCarriedWhenOptIn;

#[path = "Bindings/LeadingCommentKept.rs"]
pub mod LeadingCommentKept;
