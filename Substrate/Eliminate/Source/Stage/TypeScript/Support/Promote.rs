//! # Eliminate::Stage::TypeScript::Support::Promote: promote functions to async and await their callers
//!
//! ## Contract
//!
//! - `Fn(Source:&str, Program:&Program, Nodes:&AstNodes, Semantic:&Semantic, Entries:&[Entry]) -> PromotionResult`:
//!   process promoted `Entry::Binding` import bindings (every local reference
//!   must be a direct call; each call gains `await` with precedence
//!   parentheses and its enclosing function is promoted) and `Entry::Function`
//!   seeds (an already `async` seed needs no edit); every promoted function
//!   gains `async`, a synchronous return annotation is wrapped
//!   `Promise<...>`, its local callers gain `await` and are promoted
//!   recursively, and each promoted function's exported names are reported in
//!   `Exports`.
//! - `MUST` return the first concrete `Blocker` instead of edits when a
//!   binding/function is written, used as a type, used as a non-call value,
//!   called at top level or in a method/accessor/constructor/class field, is
//!   overloaded, has an explicit variable type annotation, or cannot be named
//!   for its callers (mechanism: `Identity::Fn`, `Enclosing::Fn`).
//!
//! ## Limits
//!
//! - Does not touch import/export declarations; cross-file propagation turns
//!   `Exports` into workspace `Promote::Entry::Binding` work in importing
//!   modules.
//! - Does not re-emit code; edits are byte splices at the existing spans.
//!
//! ## Hierarchy
//!
//! - 11 one-export leaves under `Promote/`: PromotionResult (Struct), Entry (Enum), PendingFunction (Struct), Fn (Fn), CheckRead (Fn), AwaitEdit (Fn), EnsurePending (Fn), PushExport (Fn), ExportedNames (Fn), PushSymbol (Fn), ModuleName (Fn).

#[path = "Promote/PromotionResult.rs"]
pub mod PromotionResult;

#[path = "Promote/Entry.rs"]
pub mod Entry;

#[path = "Promote/PendingFunction.rs"]
pub mod PendingFunction;

#[path = "Promote/Fn.rs"]
pub mod Fn;

#[path = "Promote/CheckRead.rs"]
pub mod CheckRead;

#[path = "Promote/AwaitEdit.rs"]
pub mod AwaitEdit;

#[path = "Promote/EnsurePending.rs"]
pub mod EnsurePending;

#[path = "Promote/PushExport.rs"]
pub mod PushExport;

#[path = "Promote/ExportedNames.rs"]
pub mod ExportedNames;

#[path = "Promote/PushSymbol.rs"]
pub mod PushSymbol;

#[path = "Promote/ModuleName.rs"]
pub mod ModuleName;
