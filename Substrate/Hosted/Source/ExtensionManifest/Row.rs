//! # Hosted::ExtensionManifest::Row: typed manifest contribution and section row shapes
//!
//! ## Contract
//!
//! - One row struct per contribution family: `MenuRow`, `KeybindingRow`,
//!   `ConfigurationRow`, `ConfigurationDefaultRow`, `ViewRow`,
//!   `ViewContainerRow`, `LanguageRow`, `GrammarRow`, `ThemeRow`.
//! - `SectionRow` carries one contributes section count and `SectionEntryRow`
//!   one typed contributes entry (section, group, index, extracted identifier
//!   and verbatim value); each `Option` field on `ConfigurationRow` skips
//!   serialization when absent.
//!
//! ## Limits
//!
//! - Row shapes only: extraction, ordering and validation live in `Parse`,
//!   `Section` and `Projection`.

pub mod ConfigurationDefaultRow;

pub mod ConfigurationRow;

pub mod GrammarRow;

pub mod KeybindingRow;

pub mod LanguageRow;

pub mod MenuRow;

pub mod SectionEntryRow;

pub mod SectionRow;

pub mod ThemeRow;

pub mod ViewContainerRow;

pub mod ViewRow;
