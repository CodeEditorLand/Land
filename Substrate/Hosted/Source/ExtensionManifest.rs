//! # Hosted::ExtensionManifest: the one typed VS Code extension manifest parser and normalizer
//!
//! ## Contract
//!
//! - `Parse::Fn(<Directory>, &Value) -> Manifest::Struct`: reads one
//!   extension's `package.json` value once and derives its identity (`ID`,
//!   `Publisher`, `Name`, `Version`), runnable entries (`Main`, `Browser`),
//!   declared and normalized activation events, and typed contribution rows
//!   (`Commands`, `Menus`, `Keybindings`, `Configurations`,
//!   `ConfigurationDefaults`, `Views`, `ViewContainers`, `Languages`,
//!   `Grammars`, `Themes`, `Sections`) and one typed `SectionEntries` row for
//!   every declared contributes entry (section, group, index, extracted
//!   identifier and verbatim value).
//! - `ContributionSection::Enum` is the closed classification of every
//!   upstream `contributes` key, keyed by the contributes key (not the
//!   registered extension point id): `ContributionSection::Enum::Route` names
//!   typed-row sections versus raw stock pass-through sections.
//!   `Section::Section_Entries::Fn` and `Section::Validate_Sections::Fn`
//!   project and validate the section entry rows, failing unknown sections and
//!   per-section count mismatches instead of dropping them from coverage.
//! - `Activation::Implicit_Activation_Events::Fn(&Value) -> Vec<String>`
//!   mirrors upstream `ImplicitActivationEvents`: every contributes extension
//!   point that registers an `activationEventsGenerator` yields its event
//!   (`onCommand:`, `onLanguage:` only with a language `configuration`,
//!   `onView:`, `onTerminalProfile:`, `onAuthenticationRequest:`,
//!   `onWalkthrough:`, `onCustomEditor:`, `onNotebookSerializer:`,
//!   `onRenderer:`, chat and language-model generators, and the rest of
//!   `Generator_Sections::Const`).
//! - `Activation::Normalized_Activation_Events::Fn(<ID>, &Value, &[String])
//!   -> Vec<String>` is the sorted union of the declared events (with `onUri`
//!   rewritten to `onUri:<lowercase extension id>`) and the implicit events;
//!   both are empty when the manifest has neither `main` nor `browser`.
//! - `Projection::ToFactRow::Fn(&Manifest::Struct, <Directory>) -> Value`
//!   projects the exact `Land.VSCodeContributions/1` manifest row Rest
//!   publishes.
//! - `Projection::Normalized::Fn(&Manifest::Struct) -> Value` projects the
//!   typed manifest into the one cross-Element boundary row tagged
//!   `Land.ExtensionManifest/1` (identity, entries, engines, contributes,
//!   activation events, typed contribution rows and every manifest metadata
//!   field Mountain's `ExtensionDescriptionStateDTO` and Cocoon's InitData
//!   carry); `Projection::ParseNormalized::Fn(&Value) -> Option<Manifest::Struct>`
//!   is the inverse for a boundary row, so caches and scanners consume the
//!   typed row instead of rehydrating raw `package.json` values.
//!   `Projection::ContributionRows::Fn(&Manifest::Struct) -> Value` projects
//!   the camelCase contribution rows embedded in the boundary.
//! - `Localization::Messages::Fn(&Value) -> Map`,
//!   `Localization::Resolve::Fn(&mut Value, &Map)`,
//!   `Localization::ResolveCounted::Fn(...)` and
//!   `Localization::ContainsPlaceholders::Fn(&Value)` own NLS flattening and
//!   `%key%` substitution for Rest and Mountain.
//! - `Inventory::IsDeniedDirectory::Fn`, `Inventory::IsTestOnlyExtension::Fn`
//!   and `Inventory::IsIncludedBuiltin::Fn(<Directory>, &[String], <Deny>,
//!   <TestOnly>, <IncludeTestOnly>) -> bool` are the one built-in inventory
//!   predicate shared by Rest's build-time manifest scan and Mountain's
//!   runtime scan; `Inventory::IsShippedBuiltin::Fn` is the Test-off default.
//!   The policy lists stay owned by
//!   `Common::Probe::ExtensionScan::Deny`.
//! - Refuses nothing: a malformed or partial manifest yields the deterministic
//!   fallbacks upstream uses (publisher from directory, name from directory,
//!   version `0.0.0`, empty contribution rows).
//!
//! ## Limits
//!
//! - Pure value transformation; reading `package.json` / NLS files from disk
//!   stays with the scanner that owns the runtime IO path. `Parse::Fn` itself
//!   never refuses an unknown section; the Rest fact gate calls
//!   `Section::Validate_Sections::Fn` so the fact fails explicitly.
//! - `configurationDefaults` contributes no property definition row; it is
//!   projected to its own `ConfigurationDefaults` rows and counted in
//!   `Sections`.
//! - A menu entry without a `command` (a submenu-only entry) is counted in
//!   `Sections` but produces no menu row.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own; `Raw` is the private raw-value reader layer shared by the parsing and
//! projection stages.

pub mod Activation;

pub mod ContributionSection;

pub mod ContributionSectionRoute;

pub mod Generator_Sections;

pub mod Inventory;

pub mod Localization;

pub mod Manifest;

pub mod Parse;

pub mod Projection;

mod Raw;

pub mod Row;

pub mod Schema;

pub mod Section;

#[cfg(test)]
mod Test;
