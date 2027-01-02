//! # Reactor::Codec::Shape::Parse: tolerant type-text to shape parser
//!
//! ## Contract
//!
//! - `Parse(text)` is total: every input yields a `Shape` and nothing panics,
//!   including unterminated brackets, quotes, comments and deeply nested text.
//! - Comments are stripped before scanning; quoted strings are skipped while
//!   looking for separators.
//! - String literal types decode single-character escapes plus `\xHH`, `\uHHHH`
//!   (including surrogate pairs) and `\u{...}` code-point escapes.
//! - Numeric literal types accept decimal, `0x`, `0b` and `0o` forms with `_`
//!   separators between digits; numeric property names are accepted.
//! - Function types are recognized before union/intersection splitting so the
//!   return type of `(a: string) => void | T` is the whole union.
//! - Recursion is capped at `MAX_DEPTH`; deeper input degrades to `Unknown`.
//!
//! ## Limits
//!
//! - No type resolution: aliases, conditional types, mapped types, template
//!   literal types, `keyof`, `typeof` and utility wrappers stay permissive
//!   (`UnknownNamed` or `Unknown`).
//! - `extends` is only treated as a conditional when it appears at top level
//!   followed by a top-level `?`.
//!
//! ## Hierarchy
//!
//! - 31 one-function leaves: Parse (public entry), Parse_Number_Literal and Is_Identifier (shape-level helpers), 28 private parser helpers; each keeps its original docs/body and imports sibling leaves through footer aliases.

#[path = "Parse/Parse.rs"]
pub mod Parse;

#[path = "Parse/Parse_At.rs"]
pub mod Parse_At;

#[path = "Parse/Has_Top_Level_Arrow.rs"]
pub mod Has_Top_Level_Arrow;

#[path = "Parse/Is_Conditional.rs"]
pub mod Is_Conditional;

#[path = "Parse/Try_Function.rs"]
pub mod Try_Function;

#[path = "Parse/Parse_Param_Shapes.rs"]
pub mod Parse_Param_Shapes;

#[path = "Parse/Parse_Tuple.rs"]
pub mod Parse_Tuple;

#[path = "Parse/Parse_Object_Type.rs"]
pub mod Parse_Object_Type;

#[path = "Parse/Parse_Field_Name.rs"]
pub mod Parse_Field_Name;

#[path = "Parse/Parse_Named.rs"]
pub mod Parse_Named;

#[path = "Parse/Split_Label.rs"]
pub mod Split_Label;

#[path = "Parse/Find_Top_Level_Colon.rs"]
pub mod Find_Top_Level_Colon;

#[path = "Parse/Flatten_Union.rs"]
pub mod Flatten_Union;

#[path = "Parse/Flatten_Intersection.rs"]
pub mod Flatten_Intersection;

#[path = "Parse/Strip_Keyword.rs"]
pub mod Strip_Keyword;

#[path = "Parse/Strip_Comments.rs"]
pub mod Strip_Comments;

#[path = "Parse/Split_Top_Level.rs"]
pub mod Split_Top_Level;

#[path = "Parse/Top_Level_Positions.rs"]
pub mod Top_Level_Positions;

#[path = "Parse/Split_Members.rs"]
pub mod Split_Members;

#[path = "Parse/Matching_Delimiter.rs"]
pub mod Matching_Delimiter;

#[path = "Parse/Parse_String_Literal.rs"]
pub mod Parse_String_Literal;

#[path = "Parse/Decode_Hex.rs"]
pub mod Decode_Hex;

#[path = "Parse/Is_Number_Literal.rs"]
pub mod Is_Number_Literal;

#[path = "Parse/Parse_Number_Literal.rs"]
pub mod Parse_Number_Literal;

#[path = "Parse/Parse_Radix_Literal.rs"]
pub mod Parse_Radix_Literal;

#[path = "Parse/Underscores_Between.rs"]
pub mod Underscores_Between;

#[path = "Parse/Is_Decimal_Literal.rs"]
pub mod Is_Decimal_Literal;

#[path = "Parse/Is_Ident_Start.rs"]
pub mod Is_Ident_Start;

#[path = "Parse/Is_Ident_Continue.rs"]
pub mod Is_Ident_Continue;

#[path = "Parse/Is_Identifier.rs"]
pub mod Is_Identifier;

#[path = "Parse/Is_Dotted_Identifier.rs"]
pub mod Is_Dotted_Identifier;
