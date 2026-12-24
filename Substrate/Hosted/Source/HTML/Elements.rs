//! # Hosted::HTML::Elements: HTML attributes and element builders
//!
//! Router for the element children; each child owns its contract.

#[path = "Attribute.rs"]
pub mod Attribute;

#[path = "Attr.rs"]
pub mod Attr;

#[path = "Class.rs"]
pub mod Class;

#[path = "RawAttr.rs"]
pub mod RawAttr;

#[path = "Tag.rs"]
pub mod Tag;

#[path = "Raw.rs"]
pub mod Raw;

#[path = "Fragment.rs"]
pub mod Fragment;

#[path = "Text.rs"]
pub mod Text;
