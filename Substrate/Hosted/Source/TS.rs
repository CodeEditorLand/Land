//! # Hosted::TS: structured TypeScript emitter nodes
//!
//! ## Contract
//!
//! - Declares the leaves: `Args`, `Array`, `Array_Spaced`, `Arrow`, `As`,
//!   `Assign`, `Binary`, `Blank`, `Block`, `Bool`, `Call`, `Call_Function`,
//!   `Call_Function_Lines`, `Comment`, `Const`, `Const_Satisfies`, `Declare`,
//!   `Doc`, `DocBlock`, `Document`, `Export`, `ExportDefault`, `Export_From`,
//!   `Field`, `ForOf`, `Function`, `Function_Lines`, `Generic`, `If`, `Indent`,
//!   `Index`, `InlineArray`, `InlineObject`, `InlineTypeLiteral`, `Interface`,
//!   `Invoke`, `Invoke_Function`, `Invoke_Lines`, `Lines`, `Member`, `Method`,
//!   `ModuleComment`, `New`, `Null`, `Number`, `Object`, `Object_Spaced`,
//!   `Param`, `Param_Default`, `Paren`, `Property`, `Quote`, `Return`,
//!   `Signature`, `Template`, `Ternary`, `Try`, `TypeAlias`, `TypeAlias_Lines`,
//!   `TypeLiteral`, `Unary`, `Undefined`, `Union`, `Union_Lines` (`Fn`).
//! - `MUST` indent by tabs only and leave empty lines empty (mechanism:
//!   `Indent::Fn`).
//! - Pure string builders: no parsing or validation of the TypeScript they
//!   receive.
//! - Callers MUST compose nodes and never embed whole TypeScript blocks in
//!   string literals.
//!
//! ## Limits
//!
//! - Every leaf exposes one `Fn`; `Template` and the line-oriented invocations
//!   keep their private helpers.
//!
//! Schema index: `TS` declares its child modules.

pub mod Args;

pub mod Array;

pub mod Array_Spaced;

pub mod Arrow;

pub mod As;

pub mod Assign;

pub mod Binary;

pub mod Blank;

pub mod Block;

pub mod Bool;

pub mod Call;

pub mod Call_Function;

pub mod Call_Function_Lines;

pub mod Comment;

pub mod Const;

pub mod Const_Satisfies;

pub mod Declare;

pub mod Doc;

pub mod DocBlock;

pub mod Document;

pub mod Export;

pub mod ExportDefault;

pub mod Export_From;

pub mod Field;

pub mod ForOf;

pub mod Function;

pub mod Function_Lines;

pub mod Generic;

pub mod If;

pub mod Indent;

pub mod Index;

pub mod InlineArray;

pub mod InlineObject;

pub mod InlineTypeLiteral;

pub mod Interface;

pub mod Invoke;

pub mod Invoke_Function;

pub mod Invoke_Lines;

pub mod Lines;

pub mod Member;

pub mod Method;

pub mod ModuleComment;

pub mod New;

pub mod Null;

pub mod Number;

pub mod Object;

pub mod Object_Spaced;

pub mod Param;

pub mod Param_Default;

pub mod Paren;

pub mod Property;

pub mod Quote;

pub mod Return;

pub mod Signature;

pub mod Template;

pub mod Ternary;

pub mod Try;

pub mod TypeAlias;

pub mod TypeAlias_Lines;

pub mod TypeLiteral;

pub mod Unary;

pub mod Undefined;

pub mod Union;

pub mod Union_Lines;
