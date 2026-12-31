//! # Evidential::Record: the record words and their rendered lines
//!
//! ## Contract
//!
//! - Declares the leaves: `Word` (the record vocabulary), `Text`, `Nested`,
//!   `Refused`, `Join` and `Error_Line` (the tab-joined line renderers).
//! - `Record::Join::Fn(<Record>, <Field>)` MUST join fields with tabs and MUST
//!   fold tabs/newlines/CR in each field to spaces.
//! - `Record::Text::Fn(<Word>, <Field>)` / `Record::Nested::Fn(<Word>,
//!   <Field>)` MUST render one line; `Record::Nested::Fn` prefixes one tab.
//! - `Record::Refused::Fn(<Subject>, <Word>, <Detail>)` MUST render
//!   `warn\t<subject>\t<word>\t<detail>` with cleaned fields.
//!
//! ## Limits
//!
//! - No I/O or product names; one record is one line.

pub mod Error_Line;

pub mod Join;

pub mod Nested;

pub mod Refused;

pub mod Row;

pub mod Text;

pub mod Word;
