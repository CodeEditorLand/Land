//! # Syntactic::TypeScript::Machine::Convert: convert OXC nodes to model values
//!
//! ## Contract
//!
//! - `From_Expression::Fn`, `Is_Const::Fn`, `From_Type::Fn`, `From_Array::Fn`
//!   and `From_Object::Fn` MUST convert OXC expressions and types into the
//!   typed `Model::Value::ModelValueEnum` and `Model::Type::Enum` trees for
//!   round-trip checks.
//!
//! ## Limits
//!
//! - Conversion only; no parse or render.

pub mod From_Array;

pub mod From_Expression;

pub mod From_Object;

pub mod From_Type;

pub mod Is_Const;
