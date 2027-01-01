//! # Syntactic::TypeScript::Rewrite: AST-located source rewrites
//!
//! ## Contract
//!
//! - `Fn::Fn(<Source>, <FilePath>, <Pass>)` MUST parse once through
//!   `Parse::File::Fn`, refuse diagnostics as structured `Fault::Parse`, run
//!   the caller's pass over the OXC `Program`, and apply only the collected
//!   edits through `Text::Patch::Fn::Fn`; replacements are never re-parsed as
//!   source.
//! - `Edits::RewriteEdits` MUST derive each edit's `Expected` bytes from the parsed
//!   source and refuse bad spans before any text is built.
//! - `Import_Call::Fn` MUST locate a computed dynamic-import argument by its
//!   OXC `ImportExpression` identifier and replace only that argument span with
//!   an OXC-rendered string literal; no byte scan or `Text.replace`.
//! - `Module::Source::Fn` MUST locate static import and re-export source
//!   literals through OXC and replace only each literal span, preserving the
//!   surrounding text and quote style.
//! - `Import_Specifier::Fn` MUST collect every static import, `export ...
//!   from`, literal dynamic `import()` and literal
//!   `require()`/`importAMDNodeModule()` specifier of one module by walking the
//!   OXC AST, never by regex or byte scan; consumers that only need the
//!   specifiers share this one walk.
//! - `Call::Argument::Fn` MUST replace the selected call argument at its parsed
//!   span with an OXC-rendered expression; `Call::String_Argument::Fn` replaces
//!   it with an OXC-rendered JavaScript string literal.
//!
//! ## Limits
//!
//! - No module resolution, bundling, type checking or file I/O.
//! - Span edits preserve authored bytes outside the replaced node; a replaced
//!   node is normalised by OXC codegen. Use `Machine` for typed declarations
//!   and whole-module generation, and `Emit::Program` only when normalising the
//!   whole program is intended.
//! - Semantic scoping is not automatic; a pass that needs symbols can build OXC
//!   semantic data inside the closure.

pub mod Call;

pub mod Edits;

pub mod Fault;

pub mod Fn;

pub mod Import_Call;

pub mod Import_Specifier;

pub mod Module;
