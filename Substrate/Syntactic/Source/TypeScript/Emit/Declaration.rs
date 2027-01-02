//! # Syntactic::TypeScript::Emit::Declaration: typed declaration emitters for shapes outside Model
//!
//! ## Contract
//!
//! - `Typed_Const::Fn`: builds and prints one `const` declaration with an optional OXC type
//!   annotation and OXC expression value, optionally `export`ed.
//! - `Arrow::Fn`: builds and prints one `const <Name> = (params): Return => Body;`
//!   declaration with OXC-typed parameters, return annotation and expression body.
//! - `Function::Fn`: builds and prints one named function declaration with OXC-typed
//!   parameters, return annotation and `FunctionBody`, optionally `export`ed.
//! - Every declaration is printed through `Emit::Node::Fn` (OXC `oxc_codegen`);
//!   no declaration text is hand-built.
//!
//! ## Limits
//!
//! - Composes OXC AST nodes passed by the caller; does not parse source text, infer types
//!   or write files.

/// OXC-backed typed const declaration emitter.
pub mod Typed_Const;

/// OXC-backed arrow const declaration emitter.
pub mod Arrow;

/// OXC-backed named function declaration emitter.
pub mod Function;
