//! # LibraryStore::Build::Freeze::Platform: platform.ts flags frozen for a build target
//!
//! ## Contract
//!
//! - `Target::Fn(Env) -> Target`: resolve the build target from the build
//!   environment: the OS (`PlatformOS` / `TargetOS` / `CARGO_CFG_TARGET_OS`,
//!   else the host OS) and the host mode (`PlatformHost`, else `Electron` /
//!   `Variant` / `LandPreset` / `Browser` / `Product`).
//! - `Source::Exports(Text) -> Vec<Export>`: read VS Code's pinned
//!   `vs/base/common/platform.ts` and return every boolean-looking `export
//!   const is*/has* = <expression>` in source order, deduplicated.
//! - `Values::Fn(Source, Target, Variant) -> Result<Vec<Flag>, String>`:
//!   evaluate each export for the target. The six core flags (`isWindows`,
//!   `isMacintosh`, `isLinux`, `isNative`, `isElectron`, `isWeb`) MUST be
//!   exported when the source exists, otherwise the derivation refuses. Flags
//!   that depend on browser user-agent probing are frozen `false` for a native
//!   target (where `userAgent` is undefined) and stay runtime reads for a web
//!   target. When the source is absent, the eleven host flags are emitted so
//!   scratch stores keep working.
//! - `Rows::Fn(Root, Variant, Env) -> Result<Vec<Freeze>, String>`: emit one
//!   `Platform` Freeze row per flag, keyed by `Variant` and digested through
//!   `Digest_For`.
//! - `Derivation::PlatformFreeze`: the same computation as a typed
//!   `Hosted::Derivation::Domain`; `Artifacts` renders the certificate manifest
//!   at `.config/land/generated/platform-freeze/Certificate.json`.
//! - `MUST NOT` hand-maintain the flag list: every name and expression comes
//!   from `platform.ts`, the target axes come from the build environment.
//!
//! ## Limits
//!
//! - Only target-decidable boolean flags are frozen. `language`, `platform`,
//!   `OS`, `userAgent`, `locale`, `translationsConfigFile` and timing helpers
//!   are not booleans and stay runtime values.
//! - `Target::Fn` reads the process environment as well as the store's `Env`
//!   rows: a profile build sets `Variant`/`LandPreset`/`Product` there, and the
//!   Store CLI may run with only the `.env.Land*` rows.
//! - `isCI` follows the explicit `PlatformCI` flag only; ambient `CI` /
//!   `GITHUB_WORKSPACE` markers are not frozen so a freeze set stays
//!   reproducible between a developer shell and a CI runner.
//!
//! ## Hierarchy
//!
//! - `Target`: the build target axes.
//! - `Source`: the `platform.ts` export scanner.
//! - `Values`: expression evaluation and flag derivation.
//! - `Rows`: Freeze row construction.
//! - `Derivation`: the shared-engine domain, cache encoding and certificate.
//!
//! Because: Rest's `Define::Rules` already folds `vs/base/common/platform`
//! exports from these rows; deriving them from the pinned source for the
//! actual target makes that fold complete and correct for web, worker, Node
//! and Electron builds instead of freezing a native host table for every one.

pub mod Derivation;

pub mod Rows;

pub mod Source;

pub mod Target;

pub mod Values;
