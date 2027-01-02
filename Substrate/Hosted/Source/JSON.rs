//! # Hosted::JSON: JSON file reads and writes (serde_json)
//!
//! ## Contract
//!
//! - Declares the leaves: `Parse` (JSON text), `Read` (read and parse),
//!   `ReadOptional` (`None` on failure), `Write` (pretty) and `WriteText`
//!   (compact), plus `Field` (string-field extraction from parsed values).
//! - `MUST` refuse unreadable, unparsable or unwritable JSON as `Err(String)`
//!   (mechanism: `Result`).
//! - `MUST` write through `File::Writes::Write`, which skips bytes that are already
//!   identical (mechanism: `Write::Fn`/`WriteText::Fn`).
//!
//! ## Limits
//!
//! - No schema validation is performed.
//! - Parsing and rendering are direct `serde_json` calls; these leaves add only
//!   the file boundary.
//!
//! Schema index: `JSON` declares its child modules.

pub mod Parse;

pub mod Read;

pub mod ReadOptional;

pub mod Field;

pub mod Write;

pub mod WriteText;
