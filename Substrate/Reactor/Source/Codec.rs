//! # Reactor::Codec: typed value shapes and validation for schema signatures
//!
//! ## Contract
//!
//! - Type text parses into a normalized `Shape` without panicking on unknown or
//!   malformed TypeScript syntax; unknown parts remain `Unknown`.
//! - `Shape::Parse` recognizes primitives (`any`, `unknown`, `never`, `null`,
//!   `undefined`, `void`, `boolean`, `number`, `string`), literals (string,
//!   number, boolean), arrays (`T[]`, `Array<T>`, `ReadonlyArray<T>`), tuples
//!   (`[A, B]`, including labeled elements), unions (`A | B`), intersections
//!   (`A & B`), string literals with single-character, `\xHH`, `\uHHHH`
//!   (including surrogate pairs) and `\u{...}` escapes, decimal/`0x`/`0b`/`0o`
//!   numeric literals with `_` separators, object literals (`{ a: string; b?:
//!   number }` including numeric property names), index signatures (`{ [key:
//!   string]: T }` -> `Record(T)`), function types (`(a: string) => void`),
//!   `Thenable<T>`, `Promise<T>`, `Disposable`, `readonly T[]`, `Record<string,
//!   T>` and named references (`Uri`, `TextDocument`, `T`, `Foo<Bar>`) as
//!   `UnknownNamed`.
//! - Utility wrappers such as `Partial<T>`, `Pick<T, K>` and `Omit<T, K>` are
//!   kept as permissive `UnknownNamed` shapes: the substrate never
//!   over-promises a structural rewrite it cannot prove.
//! - Validation reports structured paths and expected shapes rather than
//!   silently coercing values. `Any`, `Unknown`, `Function`, `Thenable`,
//!   `Promise`, `Disposable` and `UnknownNamed` accept any JSON value: they are
//!   structural metadata, not runtime predicates.
//! - `Undefined` and `Void` accept JSON `null` (JSON has no `undefined`), so a
//!   missing optional field is handled by the object shape and a `void` result
//!   is validated as `null`.
//! - Object validation checks required fields and validates every present known
//!   field; unknown extra fields are allowed. `Record` validates every value of
//!   a JSON object in sorted key order for deterministic errors.
//! - Parsing and validation cap structural nesting at [`MAX_DEPTH`]; deeper
//!   input degrades to `Unknown` while parsing and is rejected with a
//!   structured error while validating.
//! - `Shape::Describe` renders stable text that round-trips through
//!   `Shape::Parse` for parsed shapes.
//!
//! ## Limits
//!
//! - Shapes are structural validators, not a TypeScript type checker: aliases,
//!   imports, conditional types, mapped types, template literal types, `keyof`,
//!   `typeof` and utility wrappers are not resolved.
//! - `Number` accepts any JSON number; integer, range and brand constraints are
//!   not modeled. `Tuple` has a fixed length; tuple rest or optional elements
//!   degrade to a permissive named shape.
//! - Numeric literal shapes are compared as `f64`, so a literal beyond `f64`
//!   range (for example `1e999`) parses as `LiteralNumber` but never matches a
//!   finite JSON number. BigInt literals (`123n`) are not modeled: they are not
//!   numeric literal shapes, degrade to a permissive `Unknown` shape, and
//!   therefore accept every JSON value rather than validating as integers.
//! - `Function` shapes record parameter and return shapes for metadata only;
//!   functions are never executed or validated.
//! - Validation never mutates or coerces the input value.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Maximum structural nesting depth accepted by `Shape::Parse` and validation.
///
/// The parser returns `Shape::Unknown` below this depth; validation returns a
/// structured `CodecError` when a manually built shape exceeds it.
pub const MAX_DEPTH: usize = 64;

#[path = "Codec/CodecError.rs"]
mod CodecError_Impl;

pub use CodecError_Impl::CodecError;

#[path = "Codec/Shape.rs"]
mod Shape_Impl;

pub use Shape_Impl::Shape;
