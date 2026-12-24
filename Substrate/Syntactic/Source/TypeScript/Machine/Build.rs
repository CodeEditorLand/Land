//! # Syntactic::TypeScript::Machine::Build: build typed OXC values and types
//!
//! ## Contract
//!
//! - `Build::Fn`, `Build_Array::Fn`, `Build_Object::Fn`, `Build_Type::Fn`,
//!   `Build_Type_Value::Fn`, `Parse_Expression::Fn`, `Parse_Type::Fn`,
//!   `Matches::Fn` and `Render::Type_Text::Fn` MUST build and parse generated
//!   values and types as OXC AST nodes, never hand-printed text.
//!
//! ## Limits
//!
//! - OXC AST construction only; no module assembly.

pub mod Build;

pub mod Build_Array;

pub mod Build_Object;

pub mod Build_Type;

pub mod Build_Type_Value;

pub mod Matches;

pub mod Parse_Expression;

pub mod Parse_Type;
