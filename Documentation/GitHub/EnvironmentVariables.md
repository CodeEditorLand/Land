# Land Environment Variables Reference

This document catalogs every `.env` variable used across the [`Land`][Land] 🏞️
codebase, organized by domain, with descriptions of defaults, production
overrides, sourcing behavior, and consumer mapping.

[`Land`][Land] 🏞️ uses a multi-file `.env.Land*` system. The checked-in files
are the `.Sample` defaults plus the flavor overlays (`.env.Land.RustOnly`,
`.env.Land.NodeFirst`, `.env.Land.Full` and `.env.Land.Reactor`; the resolver's
`Flavors::Const` in
`Element/Maintain/Configuration/Source/Build/Resolution/Variant/Flavor/Flavors.rs`
also lists `Bundled`, whose dev file is gitignored and whose `.Sample` is
checked in); local overrides are gitignored copies (`.env.Land`,
`.env.Land.Node`, `.env.Land.Telemetry`, ...). Telemetry is `OTLP`-only and
development opt-in. Builds are single-Variant through
`Maintain Build --Variant <name>` or `--Profile <name>`.

The single typed row owner for environment variables is
`Hosted::Environment::Registry::Rows()` in
`Substrate/Hosted/Source/Environment/Registry.rs`. The
`Maintain Codegen EnvironmentRegistry` owner projects those rows to the Rust
accessors in `Substrate/Hosted/Source/Environment/Typed.rs` and the TypeScript
projections in `Element/Common/TypeScript/Generated/EnvironmentRegistry.ts` plus
the modules under `Element/Common/TypeScript/Generated/EnvironmentRegistry/`:
the only raw `process.env` access lives in `EnvironmentRegistry/Reader.ts`,
which exposes the read helpers (`ReadEnvironment`, `ReadEnvironmentText`) and
the write helpers (`WriteEnvironmentText`, `ReplaceEnvironment`); per-owner
typed accessors live in `EnvironmentRegistry/<Owner>.ts` and the main module
re-exports both. The `environment-registry` validator checks row uniqueness and
projection freshness and reports the current row count.

The layered `.env.Land*` files, their `.Sample` fallbacks and the
`environment_variables`, `env_prefixes` and `profile_aliases` blocks of
`.vscode/land-config.json` are generated projections of the one
`Template::EnvironmentLayerDescriptor` owner in
`Element/Maintain/Configuration/Source/Template/EnvironmentLayerDescriptor/`:
`Maintain Codegen Profiles` (also folded into `Maintain Template`) projects them
as digest-keyed write-if-changed outputs, `--Check` and the `TemplateCheck` gate
verify freshness, and `Validate::Fn` checks every active layer key through
`Hosted::Environment::Vocabulary::Known` and the `environment-registry`
validator checks the vocabulary. `Hosted::Environment::Vocabulary` is the one
typed vocabulary owner for every environment-variable name: `Registry::Rows()`
rows with generated accessors classify `Registry`, the land-config inventory
rows live once in `External_Rows()` and classify `External` (or `Registry` when
they overlap a registry row), and build-computed overlay keys (`CargoFeatures`,
`Skip`, `Mute`, `Wire`) live in `Derived_Rows()` with their consumer owner.
`Template::EnvironmentLayerDescriptor` owns only the `.env.Land*` layer rows,
the inventory layer layout/comments and the route aliases. Its projection also
emits the `.gitignore` `environment-ignores` region for the gitignored local
overrides and validates that `turbo.json` `globalDependencies`/`globalEnv` cover
every projected env file and vocabulary name (`Validate::Turbo`). Edit the
descriptor or the vocabulary, never the generated `.Sample` files, the generated
land-config blocks or the generated `.gitignore` region. This document is the
domain reference for the `.env.Land*` layers and runtime knobs; it does not pin
a row count.

---

## Table of Contents 📑

1. [1. Overview](#1-overview)
2. [2. File Hierarchy](#2-file-hierarchy)
3. [3. Sourcing Cascade](#3-sourcing-cascade)
4. [4. Variables by Domain](#4-variables-by-domain)
5. [5. Tier-Gating Feature Mapping](#5-tier-gating-feature-mapping)
6. [6. Consumer Mapping](#6-consumer-mapping)
7. [7. Usage Examples](#7-usage-examples)
8. [Appendices](#appendices)
9. [Related Documentation](#related-documentation)

---

## 1. Overview 📋

[`Land`][Land] 🏞️ uses a multi-file `.env` system rather than a single
monolithic environment file. The system is designed around tier-gating:
environment variables control which implementation variants (tiers) are compiled
into [`Mountain`][Mountain] ⛰️ and activated at runtime by
[`Cocoon`][Cocoon] 🦋, [`Wind`][Wind] 🍃, [`Sky`][Sky] 🌌, and
[`Rest`][Rest] ⛱️.

### Naming Convention ⚙️

All variables follow a strict naming convention:

- Single-word PascalCase verbs (e.g., `ProductVersion`, `TierFileSystem`,
  `Capture`)
- No `LAND_` prefix - variables are named for what they do, not where they come
  from. This keeps them concise when used as `Cargo` feature flags, `Vite`
  `define` keys, and `std::env::var` lookups.
- One variable per line, `KEY=value` format. The files are read by the strict
  parser in `Substrate/Compositional/Source/Environment/Parse/Apply_Strict.rs`;
  they are not shell-sourced.

### Multi-File Design 🗺️

The `.env` system has a Core root plus six domain overlays (Node, Extensions,
Telemetry, Diagnostics, Bundled, Shim), each with a dev file, a checked-in
`.Sample` fallback, and a production sibling:

| File Kind     | Purpose                                                                                 |
| ------------- | --------------------------------------------------------------------------------------- |
| Dev           | Local, gitignored overrides active during development                                   |
| `.Sample`     | Clean template checked in; used as fallback when the dev file is absent                 |
| `.Production` | Overrides applied when `NODE_ENV=production` or `Profile` contains the string "release" |

This design allows:

- Safe local overrides without touching checked-in production values
- Clean clones that work immediately via the `.Sample` fallback
- Production runs (`NODE_ENV=production` or a release profile) that
  automatically swap in production overlays without modifying dev files
- Bisecting - developers can disable all [`Land`][Land] 🏞️ transforms via
  `Disable=true` in `.env.Land.Diagnostics`

---

## 2. File Hierarchy 🗺️

The layer hierarchy below is the static projection of
`Template::EnvironmentLayerDescriptor::Source::Layers()` (generated tables; do
not hand-edit rows - edit the descriptor and regenerate with
`Maintain Template`/`Maintain Codegen Profiles` when verification is
authorized). `Sample` is the `.Sample` fallback relation (`Same`, `Own` or
`Absent`); `Active` marks whether an entry is active in that layer.

| Layer file                         | Sample relation | Active keys | Keys                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| ---------------------------------- | --------------- | ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `.env.Land`                        | `Same`          | 49/54       | `ProductVersion`, `ProductCommit`, `ProductQuality`, `ProductNameShort`, `ProductNameLong`, `ProductApplicationName`, `ProductDataFolderName`, `ProductURLProtocol`, `ProductServerApplicationName`, `ProductEmbedderIdentifier`, `ProductFlavor`, `NetworkMountainPort`, `NetworkCocoonPort`, `TierRemoteProcedureCall`, `TierHTTPProxy`, `TierLogger`, `TierIPC`, `TierFileSystem`, `TierFindFiles`, `TierGlob`, `TierFileWatcher`, `TierSchemeAssets`, `TierConfiguration`, `TierDiagnostics`, `TierClipboard`, `TierOpenExternal`, `TierDocumentMirror`, `TierExtensionActivation`, `TierExtensionScan`, `TierModuleCache`, `TierTelemetry`, `TierTerminal`, `TierSCM`, `TierDebug`, `TierLanguageFeatures`, `TierSearch`, `TierOutputChannel`, `TierNativeHost`, `TierTreeView`, `TierStorage`, `TierModel`, `TierTasks`, `TierAuth`, `TierEncryption`, `TierExtensionHost`, `TierWebSocket`, `MistDNS`, `TierCommandEventBroadcast`, `Disable` |
| `.env.Land.Bundled`                | `Same`          | 2/2         | `Pack`, `Boot`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `.env.Land.Extensions`             | `Same`          | 1/8         | `Install`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `.env.Land.Node`                   | `Same`          | 1/2         | `Require`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `.env.Land.Production`             | `Same`          | 47/47       | `ProductVersion`, `ProductCommit`, `ProductQuality`, `ProductNameShort`, `ProductNameLong`, `ProductApplicationName`, `ProductDataFolderName`, `ProductURLProtocol`, `ProductServerApplicationName`, `ProductEmbedderIdentifier`, `NetworkMountainPort`, `NetworkCocoonPort`, `TierRemoteProcedureCall`, `TierHTTPProxy`, `TierLogger`, `TierIPC`, `TierFileSystem`, `TierFindFiles`, `TierGlob`, `TierFileWatcher`, `TierSchemeAssets`, `TierConfiguration`, `TierDiagnostics`, `TierClipboard`, `TierOpenExternal`, `TierDocumentMirror`, `TierExtensionActivation`, `TierExtensionScan`, `TierModuleCache`, `TierTelemetry`, `TierTerminal`, `TierSCM`, `TierDebug`, `TierLanguageFeatures`, `TierSearch`, `TierOutputChannel`, `TierNativeHost`, `TierTreeView`, `TierStorage`, `TierModel`, `TierTasks`, `TierAuth`, `TierEncryption`, `TierExtensionHost`, `TierWebSocket`, `TierCommandEventBroadcast`, `Disable`                             |
| `.env.Land.Production.Bundled`     | `Same`          | 2/2         | `Pack`, `Boot`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `.env.Land.Production.Extensions`  | `Same`          | 4/8         | `Skip`, `Mute`, `Wire`, `Install`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `.env.Land.Production.Node`        | `Same`          | 1/2         | `Require`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| `.env.Land.Production.Telemetry`   | `Same`          | 5/5         | `Pipe`, `Emit`, `Capture`, `Trace`, `Record`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `.env.Land.Production.Diagnostics` | `Same`          | 9/9         | `Inspect`, `Watch`, `HotReload`, `LiveReloadPort`, `Smoke`, `DebugServer`, `Trace`, `Record`, `Disable`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `.env.Land.Production.Shim`        | `Own`           | 2/2         | `TierShim`, `ProductFlavor`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| `.env.Land.Telemetry`              | `Own`           | 5/5         | `Pipe`, `Emit`, `Capture`, `Trace`, `Record`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `.env.Land.Diagnostics`            | `Own`           | 5/13        | `Inspect`, `Watch`, `HotReload`, `LiveReloadPort`, `DebugServer`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| `.env.Land.Shim`                   | `Own`           | 18/18       | `TierShim`, `TierIPC`, `TierTerminal`, `TierSCM`, `TierDebug`, `TierLanguageFeatures`, `TierSearch`, `TierOutputChannel`, `TierNativeHost`, `TierTreeView`, `TierStorage`, `TierModel`, `TierTasks`, `TierAuth`, `TierEncryption`, `TierExtensionHost`, `TierWebSocket`, `ProductFlavor`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |

---

## 3. Sourcing Cascade 🗺️

The resolver is
`Substrate/Compositional/Source/Environment/Resolve/Resolve_Files.rs`;
`Maintain Script Environment` and `Maintain Build` call it through
`CodegenProduct::Product::Environment`
(`Element/Maintain/CodegenProduct/Source/Product/Environment/Fn.rs`). Each file
is merged in order, so later files override earlier ones for the same key.

### Sourcing Order 📊

| Step | File                               | Role                                                                         | Fallback                                     |
| ---- | ---------------------------------- | ---------------------------------------------------------------------------- | -------------------------------------------- |
| 1    | `.env.Land`                        | Core dev defaults                                                            | `.env.Land.Sample` (used if dev file absent) |
| 2    | `.env.Land.Production`             | Core prod overlay (if `NODE_ENV=production` or `Profile` contains `release`) | -                                            |
| 3    | `.env.Land.Node`                   | `Node.js` runtime dev defaults                                               | `.env.Land.Node.Sample`                      |
| 4    | `.env.Land.Production.Node`        | `Node.js` runtime prod overlay                                               | -                                            |
| 5    | `.env.Land.Extensions`             | Extension dirs dev defaults                                                  | `.env.Land.Extensions.Sample`                |
| 6    | `.env.Land.Production.Extensions`  | Extension dirs prod overlay                                                  | -                                            |
| 7    | `.env.Land.Telemetry`              | `OTLP` telemetry dev defaults                                                | `.env.Land.Telemetry.Sample`                 |
| 8    | `.env.Land.Production.Telemetry`   | `OTLP` telemetry prod overlay                                                | -                                            |
| 9    | `.env.Land.Diagnostics`            | Debug knobs dev defaults                                                     | `.env.Land.Diagnostics.Sample`               |
| 10   | `.env.Land.Production.Diagnostics` | Debug knobs prod overlay                                                     | -                                            |
| 11   | `.env.Land.Bundled`                | Bundle layout dev defaults                                                   | `.env.Land.Bundled.Sample`                   |
| 12   | `.env.Land.Production.Bundled`     | Bundle layout prod overlay                                                   | -                                            |
| 13   | `.env.Land.Shim`                   | Shim activation and tier overrides                                           | `.env.Land.Shim.Sample`                      |
| 14   | `.env.Land.Production.Shim`        | Shim prod overlay                                                            | -                                            |
| 15   | Caller variables                   | `Tier*`, `Product*`, `Network*`, and `Common::Environment::Keys::Caller`     | -                                            |

```mermaid
graph TB
    A["1. .env.Land<br/>fallback: .env.Land.Sample"] --> B["2. .env.Land.Production"]
    B --> C["3. .env.Land.Node<br/>fallback: .env.Land.Node.Sample"]
    C --> D["4. .env.Land.Production.Node"]
    D --> E["5. .env.Land.Extensions<br/>fallback: .env.Land.Extensions.Sample"]
    E --> F["6. .env.Land.Production.Extensions"]
    F --> G["7. .env.Land.Telemetry<br/>fallback: .env.Land.Telemetry.Sample"]
    G --> H["8. .env.Land.Production.Telemetry"]
    H --> I["9. .env.Land.Diagnostics<br/>fallback: .env.Land.Diagnostics.Sample"]
    I --> J["10. .env.Land.Production.Diagnostics"]
    J --> K["11. .env.Land.Bundled<br/>fallback: .env.Land.Bundled.Sample"]
    K --> L["12. .env.Land.Production.Bundled"]
    L --> M["13. .env.Land.Shim<br/>fallback: .env.Land.Shim.Sample"]
    M --> N["14. .env.Land.Production.Shim"]
    N --> O["15. Caller variables<br/>Tier* / Product* / Network* / Caller keys"]
    O --> P["Final environment<br/>last write wins"]
```

### Key Rules 📌

1. Overlay conditional: Production overlays are only merged when
   `NODE_ENV=production` or the `Profile` variable contains the substring
   `release` (or `Release`). For all development profiles, only the dev files
   (steps 1, 3, 5, 7, 9, 11, 13) are loaded.
2. Fallback chain: If a dev file (e.g., `.env.Land`) is absent, the
   corresponding `.Sample` file is merged as a fallback. Production files have
   no `.Sample` fallback; copy the template to the production name to activate
   the overlay.
3. Last-write-wins: Since all files are merged into the same map, identical keys
   in later files silently override earlier values. For example, `Trace=all` in
   `.env.Land.Diagnostics` is overridden by `Trace=` (empty) in
   `.env.Land.Production.Diagnostics`.
4. Absent files skipped: Files that do not exist on disk are silently skipped.
   No error is raised.
5. Strict parser: A malformed line or a `$`/backtick outside single quotes is
   refused with `file:line`. The files are not shell-sourced, so there is no
   shell expansion.
6. Caller variables: The caller's own exported `Tier*`, `Product*`, `Network*`
   and `Common::Environment::Keys::Caller` variables win over the files.
7. Build-time vs runtime: Variables set during the cascade are available at:
    - Build time: Read by [`Mountain`][Mountain] ⛰️'s build script for
      `cargo:rustc-env`, [`Rest`][Rest] ⛱️/`Astro`/`Vite` `define`
      substitutions, and the [`Cocoon`][Cocoon] 🦋 `BundlePlan.ts` define file.
    - Runtime: Read by [`Mountain`][Mountain] ⛰️ (`LandFixTier::Resolve` /
      `std::env::var`), [`Cocoon`][Cocoon] 🦋 (`process.env` and the compiled
      defines), [`Wind`][Wind] 🍃 (`import.meta.env` /
      `globalThis.__LandTiers`), and [`Sky`][Sky] 🌌 (`ResolveDefines` /
      generated product identity).

---

## 4. Variables by Domain ⚙️

The variable tables below are the static projection of
`Hosted::Environment::Registry::Rows()` grouped by owner (generated tables; edit
the registry, never these rows). `Kind` and `Scope` are the typed registry
enums; `Default` is empty when the variable has no documented fallback;
`Allowed` lists the closed enum values when present.

### Hosted (15)

| Variable                        | Kind      | Scope     | Default | Allowed                   | Documentation                                                                                                     |
| ------------------------------- | --------- | --------- | ------- | ------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| `LAND_REACTOR_BUILD`            | `Boolean` | `Runtime` | `true`  | -                         | Reactor build cache gate; 0, false, off, no or disabled disable the cache.                                        |
| `LAND_SHARED_CACHE`             | `Path`    | `Build`   | -       | -                         | Shared cache base directory for all Land worktrees and agents; absolute or relative to the shared workspace root. |
| `LAND_DERIVER_CACHE`            | `Enum`    | `Build`   | `off`   | `"off", "auto", "verify"` | Derivation incremental cache mode.                                                                                |
| `LAND_DERIVER_WORKERS`          | `Integer` | `Build`   | -       | -                         | Worker cap for the derivation incremental cache; zero, unset or invalid uses memory-aware adaptive sizing.        |
| `LAND_FACT_CACHE`               | `Boolean` | `Runtime` | `true`  | -                         | Fact scan cache gate.                                                                                             |
| `LAND_FACT_CACHE_DIR`           | `Path`    | `Runtime` | -       | -                         | Fact scan cache directory override.                                                                               |
| `LAND_FACT_CACHE_MAX_BYTES`     | `Integer` | `Runtime` | -       | -                         | Fact scan cache byte limit.                                                                                       |
| `LAND_FACT_SCAN_THREADS`        | `Integer` | `Runtime` | -       | -                         | Fact scan worker thread count.                                                                                    |
| `LAND_BUILD_IDENTITY`           | `String`  | `Build`   | -       | -                         | Compile-time build identity embedded in BuildVersion.                                                             |
| `LAND_DERIVER_CACHE_DIR`        | `Path`    | `Build`   | -       | -                         | Derivation incremental cache directory override.                                                                  |
| `LAND_TESTSUPPORT_STDIO_MARKER` | `Path`    | `Test`    | -       | -                         | Marker file written by the stdio closed-pipe test.                                                                |
| `LAND_NODE_VERSION`             | `String`  | `Build`   | -       | -                         | Node host version override for package engine checks.                                                             |
| `LAND_NPM_VERSION`              | `String`  | `Build`   | -       | -                         | npm host version override for package engine checks.                                                              |
| `LAND_LINKER`                   | `Path`    | `Build`   | -       | -                         | Linker executable override for toolchain probes.                                                                  |
| `PROTOC`                        | `Path`    | `Build`   | -       | -                         | protoc executable override for proto capability probes.                                                           |

### Store (2)

| Variable                | Kind     | Scope     | Default | Allowed  | Documentation                                                    |
| ----------------------- | -------- | --------- | ------- | -------- | ---------------------------------------------------------------- |
| `LAND_STORE_DURABILITY` | `Enum`   | `Runtime` | -       | `"none"` | Store durability opt-in; none skips the fsync per commit.        |
| `LAND_STORE`            | `String` | `Test`    | -       | -        | Store location selected by store model and server product tests. |

### Console (3)

| Variable           | Kind      | Scope     | Default                 | Allowed | Documentation                                                                               |
| ------------------ | --------- | --------- | ----------------------- | ------- | ------------------------------------------------------------------------------------------- |
| `ConsoleTelemetry` | `Boolean` | `Runtime` | `false`                 | -       | Console telemetry switch; on, true or 1 enable telemetry.                                   |
| `Pipe`             | `String`  | `Runtime` | `http://127.0.0.1:4318` | -       | OTLP telemetry pipe endpoint; empty falls back to the OTel endpoint then the local default. |
| `Trace`            | `String`  | `Runtime` | -                       | -       | Dev log and Cocoon debug trace tag list; comma separated.                                   |

### OTel (1)

| Variable                      | Kind     | Scope     | Default | Allowed | Documentation                                                |
| ----------------------------- | -------- | --------- | ------- | ------- | ------------------------------------------------------------ |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | `String` | `Process` | -       | -       | OpenTelemetry OTLP endpoint fallback for the telemetry pipe. |

### Mist (2)

| Variable                  | Kind      | Scope     | Default    | Allowed                 | Documentation                                                                     |
| ------------------------- | --------- | --------- | ---------- | ----------------------- | --------------------------------------------------------------------------------- |
| `LAND_MIST_WS_TIMEOUT_MS` | `Integer` | `Runtime` | -          | -                       | Mist WebSocket per-request deadline in milliseconds; zero degrades to one second. |
| `MistDNS`                 | `Enum`    | `Baked`   | `Disabled` | `"Enabled", "Disabled"` | Mist DNS server enablement; runtime value wins over the compile-time value.       |

### Cache (1)

| Variable                     | Kind      | Scope     | Default | Allowed | Documentation                                      |
| ---------------------------- | --------- | --------- | ------- | ------- | -------------------------------------------------- |
| `LAND_ASSET_CACHE_MAX_BYTES` | `Integer` | `Runtime` | -       | -       | Mapped-byte budget for the asset memory map cache. |

### Eliminate (3)

| Variable                      | Kind      | Scope   | Default | Allowed | Documentation                                                                   |
| ----------------------------- | --------- | ------- | ------- | ------- | ------------------------------------------------------------------------------- |
| `LAND_REACTOR_BUILD_CACHE`    | `Path`    | `Build` | -       | -       | Emit cache directory override; relative paths resolve under the workspace root. |
| `LAND_REACTOR_BUILD_PARALLEL` | `Integer` | `Build` | -       | -       | Worker count for the Eliminate emit batch.                                      |
| `LAND_REACTOR_EMIT_CACHE`     | `String`  | `Build` | -       | -       | Prefix for the emit cache limit variables.                                      |

### Rest (8)

| Variable                  | Kind      | Scope     | Default | Allowed | Documentation                                                                                                        |
| ------------------------- | --------- | --------- | ------- | ------- | -------------------------------------------------------------------------------------------------------------------- |
| `LAND_REACTOR_REST_CACHE` | `String`  | `Build`   | -       | -       | Prefix for the Rest build cache limit variables.                                                                     |
| `REST_WORKERS`            | `Integer` | `Build`   | -       | -       | Worker cap for the Rest parallel compile and walk fan-out; zero, unset or invalid uses memory-aware adaptive sizing. |
| `LandTestJobs`            | `Integer` | `Test`    | -       | -       | Worker cap for the Rest test compile and extension pools; zero, unset or invalid uses memory-aware adaptive sizing.  |
| `ProductFlavor`           | `String`  | `Build`   | -       | -       | Product flavor selected by the build tooling.                                                                        |
| `LAND_MODEL_WRITE`        | `Boolean` | `Test`    | `false` | -       | Rest model write switch used by tests.                                                                               |
| `LAND_SERVE_GENERATED`    | `Path`    | `Test`    | -       | -       | Generated serve entry override for tests.                                                                            |
| `LAND_TEST_BROWSER_MODE`  | `String`  | `Test`    | -       | -       | Automation browser mode for tests.                                                                                   |
| `REST_BINARY_PATH`        | `Path`    | `Runtime` | -       | -       | Rest CLI binary path override.                                                                                       |

### Mountain (22)

| Variable                                  | Kind      | Scope     | Default          | Allowed | Documentation                                                                                                 |
| ----------------------------------------- | --------- | --------- | ---------------- | ------- | ------------------------------------------------------------------------------------------------------------- |
| `LAND_RUNTIME_WORKERS`                    | `Integer` | `Runtime` | -                | -       | Multi-thread Tokio worker count for the Mountain boot runtime; default available parallelism clamped 1..=512. |
| `LAND_RUNTIME_MAX_BLOCKING`               | `Integer` | `Runtime` | `64`             | -       | Blocking-pool thread cap for the Mountain boot runtime; clamped 1..=512.                                      |
| `LAND_REACTOR_LANES_INTERACTIVE_CAPACITY` | `Integer` | `Runtime` | `64`             | -       | Bounded execution lanes interactive capacity; invalid or zero values are ignored.                             |
| `LAND_REACTOR_LANES_NORMAL_CAPACITY`      | `Integer` | `Runtime` | `128`            | -       | Bounded execution lanes normal capacity; invalid or zero values are ignored.                                  |
| `LAND_REACTOR_LANES_BACKGROUND_CAPACITY`  | `Integer` | `Runtime` | `32`             | -       | Bounded execution lanes background capacity; invalid or zero values are ignored.                              |
| `LAND_TAURI_PROFILE_ACL`                  | `Boolean` | `Build`   | `false`          | -       | Opt-in per-profile Tauri ACL table.                                                                           |
| `LAND_REPL_PORT`                          | `Integer` | `Test`    | -                | -       | Mountain REPL port for the test harness.                                                                      |
| `LAND_REPL_TIMEOUT_MS`                    | `Integer` | `Test`    | -                | -       | Mountain REPL timeout in milliseconds for the test harness.                                                   |
| `LAND_REPL_REQUIRE`                       | `String`  | `Test`    | -                | -       | Mountain REPL prelude requirement for the test harness.                                                       |
| `MOUNTAIN_APP_BINARY`                     | `Path`    | `Test`    | -                | -       | Packaged Mountain binary override for first-launch tests.                                                     |
| `TierCommandEventBroadcast`               | `String`  | `Baked`   | `Off`            | -       | Command event broadcast tier; runtime value wins over the baked build-only input.                             |
| `Boot`                                    | `Boolean` | `Build`   | `false`          | -       | Boot switch for the Mountain boot path.                                                                       |
| `HotReload`                               | `Boolean` | `Build`   | `true`           | -       | Hot reload switch for the Mountain development host.                                                          |
| `Inspect`                                 | `String`  | `Build`   | `1`              | -       | Inspect mode value for the Mountain host.                                                                     |
| `Install`                                 | `Boolean` | `Build`   | `true`           | -       | Install switch for the Mountain build profile.                                                                |
| `LiveReloadPort`                          | `Integer` | `Build`   | `8129`           | -       | Live reload port for the Mountain development host.                                                           |
| `NetworkCocoonPort`                       | `Integer` | `Build`   | `50052`          | -       | Cocoon network port for the Mountain host.                                                                    |
| `NetworkMountainPort`                     | `Integer` | `Build`   | `50051`          | -       | Mountain network port for the Mountain host.                                                                  |
| `Pack`                                    | `String`  | `Build`   | -                | -       | Pack selection for the Mountain build profile.                                                                |
| `ProductApplicationName`                  | `String`  | `Build`   | `fiddee`         | -       | Product application name baked into the Mountain build profile.                                               |
| `ProductDataFolderName`                   | `String`  | `Build`   | `.fiddee`        | -       | Product data folder name baked into the Mountain build profile.                                               |
| `ProductEmbedderIdentifier`               | `String`  | `Build`   | `fiddee-desktop` | -       | Product embedder identifier baked into the Mountain build profile.                                            |

### Maintain (7)

| Variable             | Kind      | Scope     | Default | Allowed                               | Documentation                                                                                                          |
| -------------------- | --------- | --------- | ------- | ------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `MAINTAIN_WORKERS`   | `Integer` | `Runtime` | -       | -                                     | Worker cap for Maintain and Rest rayon and tokio pools; zero, unset or invalid uses memory-aware adaptive sizing.      |
| `LAND_ASSET_WORKERS` | `Integer` | `Build`   | -       | -                                     | Worker cap for the Maintain asset materialization copy lane; zero, unset or invalid uses memory-aware adaptive sizing. |
| `LAND_QUERY_MODE`    | `String`  | `Build`   | -       | -                                     | Maintain Intake query mode.                                                                                            |
| `LAND_BUILD_GC`      | `Enum`    | `Build`   | `off`   | `"apply", "dry-run", "report", "off"` | Build garbage collection hook mode.                                                                                    |
| `LAND_BUILD_GC_KEEP` | `Integer` | `Build`   | -       | -                                     | Incremental sessions kept by the build garbage collection hook.                                                        |
| `Profile`            | `String`  | `Build`   | -       | -                                     | Land build profile name; release profiles mark production runs.                                                        |
| `TAURI_CLI`          | `Path`    | `Build`   | -       | -                                     | Tauri CLI executable override for toolchain probes.                                                                    |

### Cargo (10)

| Variable             | Kind      | Scope   | Default | Allowed | Documentation                                                                                              |
| -------------------- | --------- | ------- | ------- | ------- | ---------------------------------------------------------------------------------------------------------- |
| `CARGO_BUILD_JOBS`   | `Integer` | `Build` | -       | -       | Explicit Cargo job cap passed to build children; zero, unset or invalid uses memory-aware adaptive sizing. |
| `CARGO_MANIFEST_DIR` | `Path`    | `Build` | -       | -       | Cargo crate manifest directory available to build scripts and tests.                                       |
| `CARGO_TARGET_DIR`   | `Path`    | `Build` | -       | -       | Cargo target directory override used by the fact scan cache.                                               |
| `OUT_DIR`            | `Path`    | `Build` | -       | -       | Cargo build-script output directory.                                                                       |
| `CARGO_PKG_VERSION`  | `String`  | `Build` | -       | -       | Cargo package version available at compile time.                                                           |
| `CARGO_PKG_NAME`     | `String`  | `Build` | -       | -       | Cargo package name available at compile time.                                                              |
| `CARGO`              | `Path`    | `Build` | -       | -       | Cargo executable override for toolchain probes and build launchers.                                        |
| `RUSTC`              | `Path`    | `Build` | -       | -       | rustc executable override for toolchain probes.                                                            |
| `RUSTDOC`            | `Path`    | `Build` | -       | -       | rustdoc executable override for documentation verification.                                                |
| `RUSTUP_TOOLCHAIN`   | `String`  | `Build` | -       | -       | Rust toolchain channel override for cargo, rustc and rustdoc probes.                                       |

### Grove (1)

| Variable                  | Kind     | Scope     | Default | Allowed | Documentation                                       |
| ------------------------- | -------- | --------- | ------- | ------- | --------------------------------------------------- |
| `MountainWebSocketSecret` | `String` | `Runtime` | -       | -       | Shared secret for the Mountain WebSocket transport. |

### SideCar (3)

| Variable   | Kind      | Scope   | Default | Allowed | Documentation                                                               |
| ---------- | --------- | ------- | ------- | ------- | --------------------------------------------------------------------------- |
| `LandTree` | `Path`    | `Build` | -       | -       | SideCar serve tree root override.                                           |
| `Node`     | `Path`    | `Build` | -       | -       | Node executable override for toolchain probes and the SideCar serve binary. |
| `Port`     | `Integer` | `Build` | -       | -       | SideCar serve port override.                                                |

### OS (14)

| Variable            | Kind      | Scope     | Default | Allowed | Documentation                                                       |
| ------------------- | --------- | --------- | ------- | ------- | ------------------------------------------------------------------- |
| `PATHEXT`           | `String`  | `Process` | -       | -       | Windows executable suffix list used to resolve Node.                |
| `PATH`              | `String`  | `Process` | -       | -       | Process executable search path.                                     |
| `HOME`              | `Path`    | `Process` | -       | -       | POSIX home directory used for dev log discovery.                    |
| `APPDATA`           | `Path`    | `Process` | -       | -       | Windows roaming application data directory.                         |
| `XDG_DATA_HOME`     | `Path`    | `Process` | -       | -       | XDG data home directory.                                            |
| `LANG`              | `String`  | `Process` | -       | -       | Locale language for NLS.                                            |
| `LC_ALL`            | `String`  | `Process` | -       | -       | Locale override for NLS.                                            |
| `VSLANG`            | `String`  | `Process` | -       | -       | VS Code display language override.                                  |
| `HOST`              | `String`  | `Process` | -       | -       | Host name for debug host detection.                                 |
| `PORT`              | `Integer` | `Process` | -       | -       | Process port for the test harness vendor server.                    |
| `VCINSTALLDIR`      | `Path`    | `Build`   | -       | -       | Visual C++ installation root used for MSVC capability probes.       |
| `VSINSTALLDIR`      | `Path`    | `Build`   | -       | -       | Visual Studio installation root used for MSVC capability probes.    |
| `VCToolsInstallDir` | `Path`    | `Build`   | -       | -       | Visual C++ tools installation root used for MSVC capability probes. |
| `LLVM_CONFIG`       | `Path`    | `Build`   | -       | -       | llvm-config executable override for LLVM capability probes.         |

### Air (6)

| Variable                 | Kind     | Scope     | Default | Allowed | Documentation                                 |
| ------------------------ | -------- | --------- | ------- | ------- | --------------------------------------------- |
| `LAND_WINDOWS_UPDATER`   | `Path`   | `Runtime` | -       | -       | Windows updater executable override.          |
| `LAND_MACOS_INSTALL_DIR` | `Path`   | `Runtime` | -       | -       | macOS install directory override for updates. |
| `LAND_RPM_INSTALLER`     | `Path`   | `Runtime` | -       | -       | RPM installer executable override.            |
| `LAND_DEB_INSTALLER`     | `Path`   | `Runtime` | -       | -       | DEB installer executable override.            |
| `LAND_APPIMAGE_PATH`     | `Path`   | `Runtime` | -       | -       | Current AppImage path override.               |
| `LAND_UPDATE_PUBLIC_KEY` | `String` | `Runtime` | -       | -       | Base64 update signature public key override.  |

### Node (5)

| Variable     | Kind     | Scope     | Default | Allowed                               | Documentation                                                |
| ------------ | -------- | --------- | ------- | ------------------------------------- | ------------------------------------------------------------ |
| `NODE_ENV`   | `Enum`   | `Process` | -       | `"production", "development", "test"` | Node environment name; production marks a production run.    |
| `DEBUG`      | `String` | `Process` | -       | -                                     | Node debug namespaces.                                       |
| `NODE_DEBUG` | `String` | `Process` | -       | -                                     | Node debug namespaces for the vendor test harness.           |
| `NPM`        | `Path`   | `Build`   | -       | -                                     | npm executable override for host engine checks.              |
| `PNPM`       | `Path`   | `Build`   | -       | -                                     | pnpm executable override for toolchain probes and launchers. |

### Test (1)

| Variable       | Kind      | Scope     | Default | Allowed | Documentation       |
| -------------- | --------- | --------- | ------- | ------- | ------------------- |
| `MOCHA_COLORS` | `Boolean` | `Process` | `false` | -       | Mocha color switch. |

### Cocoon (34)

| Variable                          | Kind      | Scope     | Default     | Allowed | Documentation                                                                               |
| --------------------------------- | --------- | --------- | ----------- | ------- | ------------------------------------------------------------------------------------------- |
| `LAND_ACTIVATION_MARKER`          | `Path`    | `Test`    | -           | -       | Activation marker file for extension-host tests.                                            |
| `LAND_PARITY_MARKER`              | `Path`    | `Test`    | -           | -       | Parity marker file for extension-host tests.                                                |
| `LAND_INIT_MARKER`                | `Path`    | `Test`    | -           | -       | Initialization marker file for extension-host tests.                                        |
| `LAND_HANDSHAKE_MARKER`           | `Path`    | `Test`    | -           | -       | Handshake marker file for extension-host tests.                                             |
| `LAND_VSCODE_OUT`                 | `Path`    | `Runtime` | -           | -       | Cocoon output directory override.                                                           |
| `LAND_INIT_DATA_FILE`             | `Path`    | `Runtime` | -           | -       | Init-data file override for Cocoon.                                                         |
| `LAND_ENVIRONMENT_DESCRIPTOR`     | `String`  | `Runtime` | -           | -       | Serialized environment descriptor for init-data assembly.                                   |
| `LAND_STORAGE_HOME`               | `Path`    | `Runtime` | -           | -       | Cocoon storage home override.                                                               |
| `LAND_LOGS_DIR`                   | `Path`    | `Runtime` | -           | -       | Cocoon logs directory override.                                                             |
| `LAND_NORMALIZED_EXTENSIONS_FILE` | `Path`    | `Runtime` | -           | -       | Normalized extension inventory file override.                                               |
| `LAND_EXTENSION_DIRS`             | `String`  | `Runtime` | -           | -       | Colon-separated extension directories override.                                             |
| `LAND_EXTENSION_DELTA_FILE`       | `Path`    | `Runtime` | -           | -       | Extension delta file override for the Cocoon drive.                                         |
| `LAND_SHIM_EXIT_AFTER_MS`         | `Integer` | `Runtime` | -           | -       | Delayed exit for the Cocoon shim in milliseconds.                                           |
| `LAND_DRIVE_DELAY_MS`             | `Integer` | `Runtime` | -           | -       | Drive startup delay in milliseconds.                                                        |
| `LAND_ACTIVATE_EVENT`             | `String`  | `Runtime` | -           | -       | Activation event override for the Cocoon drive.                                             |
| `LAND_MOUNTAIN_GRPC`              | `String`  | `Runtime` | -           | -       | Full Mountain gRPC address override.                                                        |
| `MOUNTAIN_GRPC_HOST`              | `String`  | `Runtime` | `127.0.0.1` | -       | Mountain gRPC host.                                                                         |
| `MOUNTAIN_GRPC_PORT`              | `Integer` | `Runtime` | -           | -       | Mountain gRPC port.                                                                         |
| `MOUNTAIN_TLS_CA`                 | `Path`    | `Runtime` | -           | -       | Mountain TLS certificate authority path.                                                    |
| `VINE_AUTH_TOKEN`                 | `String`  | `Runtime` | -           | -       | Vine relay authorization token.                                                             |
| `COCOON_GRPC_PORT`                | `Integer` | `Runtime` | -           | -       | Cocoon gRPC stream port.                                                                    |
| `VSCODE_NLS_CONFIG`               | `String`  | `Runtime` | -           | -       | VS Code NLS configuration JSON.                                                             |
| `VSCODE_EXTHOST_IPC_HOOK`         | `String`  | `Runtime` | -           | -       | VS Code extension host IPC hook path.                                                       |
| `VSCODE_PARENT_PID`               | `Integer` | `Runtime` | -           | -       | Parent process ID of the extension host.                                                    |
| `VSCODE_WILL_SEND_MESSAGE_PORT`   | `Boolean` | `Runtime` | `false`     | -       | Whether VS Code sends the message port handshake.                                           |
| `Mend`                            | `String`  | `Runtime` | `short`     | -       | Cocoon LandFix log mode or comma-separated tag allowlist; off, short or long select a mode. |
| `ProductCommit`                   | `String`  | `Runtime` | -           | -       | Product commit override for init-data.                                                      |
| `ProductQuality`                  | `String`  | `Runtime` | -           | -       | Product quality override for init-data.                                                     |
| `ProductVersion`                  | `String`  | `Runtime` | -           | -       | Product version override for init-data.                                                     |
| `ProductURLProtocol`              | `String`  | `Runtime` | -           | -       | Product URL protocol override.                                                              |
| `DebugServer`                     | `String`  | `Runtime` | -           | -       | Cocoon debug server mode.                                                                   |
| `DebugServerPort`                 | `Integer` | `Runtime` | -           | -       | Cocoon debug server port.                                                                   |
| `DebugServerPortCocoon`           | `Integer` | `Runtime` | -           | -       | Cocoon debug server Cocoon port.                                                            |
| `DebugServerPortMountain`         | `Integer` | `Runtime` | -           | -       | Cocoon debug server Mountain port.                                                          |

### Wind (9)

| Variable                   | Kind      | Scope         | Default | Allowed | Documentation                                 |
| -------------------------- | --------- | ------------- | ------- | ------- | --------------------------------------------- |
| `VSCODE_SMOKE_TEST_DRIVER` | `Boolean` | `Runtime`     | `false` | -       | VS Code smoke-test driver opt-in.             |
| `PROD`                     | `Boolean` | `BuildDefine` | `false` | -       | Build define marking a production bundle.     |
| `DEV`                      | `Boolean` | `BuildDefine` | `false` | -       | Build define marking a development bundle.    |
| `Disable`                  | `Boolean` | `BuildDefine` | `false` | -       | Build define disabling optional features.     |
| `DisableUIFixes`           | `Boolean` | `BuildDefine` | `false` | -       | Build define disabling UI fixes.              |
| `Render`                   | `Boolean` | `BuildDefine` | `true`  | -       | Build define enabling renderer features.      |
| `Smoke`                    | `Boolean` | `BuildDefine` | `false` | -       | Build define enabling the smoke-test driver.  |
| `Capture`                  | `Boolean` | `BuildDefine` | `true`  | -       | Build define enabling telemetry span capture. |
| `Emit`                     | `Boolean` | `BuildDefine` | `true`  | -       | Build define enabling telemetry emission.     |

### Sky (1)

| Variable  | Kind      | Scope         | Default | Allowed | Documentation                                      |
| --------- | --------- | ------------- | ------- | ------- | -------------------------------------------------- |
| `__DEV__` | `Boolean` | `BuildDefine` | `false` | -       | Development flag used for injected tier overrides. |

---

## 5. Tier-Gating Feature Mapping 🏗️

Tier values from `.env.Land*` are runtime `Tier*` environment constants.
`Element/Maintain/CodegenTier/Source/Output/Tier/CargoFeatures.rs` is empty: no
`Tier*` value activates a `Cargo` feature in a consumer crate. The compile-time
defaults are emitted by
`Substrate/Compositional/Source/Environment/Emit/Emit_Tier_Defaults.rs`;
[`Mountain`][Mountain] ⛰️ reads them through `LandFixTier::Resolve` (the runtime
environment wins over the baked value), [`Wind`][Wind] 🍃 reads
`Element/Wind/Source/Utility/Tier.ts`, and [`Cocoon`][Cocoon] 🦋 receives
`CocoonTierDefine`/`__LAND_DEFINES__` in its build.

| Variable                    | Default                   | Values                                                   |
| --------------------------- | ------------------------- | -------------------------------------------------------- |
| `TierRemoteProcedureCall`   | `gRPC`                    | `gRPC`, `SharedMemory`                                   |
| `TierHTTPProxy`             | `HandRolled`              | `HandRolled`, `Hyper`                                    |
| `TierLogger`                | `Standard`                | `Standard`, `Ring`                                       |
| `TierFileSystem`            | `Layer2`                  | `Layer2`, `Layer3`, `Layer4`                             |
| `TierFindFiles`             | `Layer3`                  | `Layer3`, `Layer4`                                       |
| `TierGlob`                  | `JavaScript`              | `JavaScript`, `Native`                                   |
| `TierFileWatcher`           | `Layer4`                  | `Stub`, `Layer4`                                         |
| `TierSchemeAssets`          | `Embedded`                | `Embedded`, `FileSystem`, `Hybrid`                       |
| `TierConfiguration`         | [`Cache`][Cache] 📦       | [`Cache`][Cache], `Eager`                                |
| `TierDiagnostics`           | `Full`                    | `Full`, `Delta`                                          |
| `TierClipboard`             | `Layer3`                  | `Layer3`, `Layer4`, `Layer5`                             |
| `TierOpenExternal`          | `Layer3`                  | `Layer3`, `Layer4`                                       |
| `TierDocumentMirror`        | `Full`                    | `Full`, `Lazy`                                           |
| `TierExtensionActivation`   | `Parallel8`               | `Sequential`, `Parallel4`, `Parallel8`, `Parallel16`     |
| `TierExtensionScan`         | `Sequential`              | `Sequential`, `Parallel`                                 |
| `TierModuleCache`           | `Simple`                  | `Off`, `Simple`, `Shared`                                |
| `TierTelemetry`             | `Synchronous`             | `Synchronous`, `Batched`, `Off`                          |
| `TierIPC`                   | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `NodeDeferred`, `Node`           |
| `TierTerminal`              | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierSCM`                   | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierDebug`                 | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierLanguageFeatures`      | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierSearch`                | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierOutputChannel`         | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierNativeHost`            | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierTreeView`              | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierStorage`               | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierModel`                 | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierTasks`                 | `Node`                    | [`Mountain`][Mountain] ⛰️, `Node`, `WebSocket`           |
| `TierAuth`                  | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain] ⛰️, `Node`, `WebSocket`           |
| `TierEncryption`            | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                           |
| `TierExtensionHost`         | `Process`                 | `Process`, `Disabled`                                    |
| `TierWebSocket`             | `Disabled`                | `Disabled`, [`Mountain`][Mountain] ⛰️, [`Mist`][Mist] 🌫️ |
| `TierCommandEventBroadcast` | `Off`                     | `Off`, `On`                                              |
| `MistDNS`                   | `Disabled`                | `Disabled`, `Enabled`                                    |

### Notes 📋

- The capability table lives in
  `Element/Maintain/CodegenTier/Source/Output/Tier/Table/Capabilities.rs`.
  `TierSchemeAssets` defaults to `Embedded` in that table and in
  [`Wind`][Wind] 🍃's fallback; `.env.Land.Sample` sets `FileSystem` for
  development, and `.env.Land.Production` sets `Embedded`.
- `Tier*` values are read at build time into the generated `LandFixTier` table
  and at runtime via `std::env::var`; a shell `export TierX=Node` overrides
  without a rebuild.
- `TierIPC` is the routing tier for [`Wind`][Wind] 🍃's
  `TauriMainProcessService` and [`Mountain`][Mountain] ⛰️'s IPC dispatch; it is
  a runtime switch.
- `MistDNS` and `TierCommandEventBroadcast` are plain runtime switches (not
  `Tier*` capabilities): `MistDNS=Enabled` starts the local `editor.land`
  authoritative DNS server when the feature is compiled in, and
  `TierCommandEventBroadcast=On` opts in to the dual-emit on the `gRPC`
  `Command.Execute` arm.

---

## 6. Consumer Mapping 🗺️

This table shows which Elements read which variables and through what mechanism.

```mermaid
graph LR
    V["Environment variables"] --> B["Mountain build.rs / LandFixTier"]
    V --> R["Mountain runtime<br/>std::env::var"]
    V --> C["Cocoon (Node.js)<br/>BundlePlan defines"]
    V --> W["Wind (TypeScript)<br/>import.meta.env / __LAND_DEFINES__"]
    V --> S["Sky (Astro)<br/>ResolveDefines / ProductIdentity"]
    V --> L["localStorage<br/>runtime override"]
    V --> X["Maintain verbs<br/>Build / Script / Run"]
    V --> A["Air (Rust)<br/>std::env::var"]
    V --> N["Vine (Rust)<br/>build.rs"]
```

| Variable                       | `Mountain build.rs` | [`Mountain`][Mountain] ⛰️ runtime (`Rust`) | [`Cocoon`][Cocoon] 🦋 (`Node.js`) | [`Wind`][Wind] 🍃 (`TypeScript`) | [`Sky`][Sky] 🌌 (`Astro`) | Build scripts                  |
| ------------------------------ | ------------------- | ------------------------------------------ | --------------------------------- | -------------------------------- | ------------------------- | ------------------------------ |
| `ProductVersion`               | -                   | `LandFixTier`                              | `process.env`                     | `product.json`                   | `ProductIdentity.ts`      | `Maintain Codegen Product`     |
| `ProductCommit`                | -                   | `LandFixTier`                              | `process.env`                     | `product.json`                   | `ProductIdentity.ts`      | `Maintain Codegen Product`     |
| `ProductQuality`               | -                   | `LandFixTier`                              | `process.env`                     | `productService`                 | `ProductIdentity.ts`      | `Maintain Codegen Product`     |
| `ProductNameShort`             | -                   | `LandFixTier`                              | `process.env`                     | -                                | `ProductIdentity.ts`      | `Maintain Codegen Product`     |
| `ProductNameLong`              | -                   | `LandFixTier`                              | `process.env`                     | -                                | `ProductIdentity.ts`      | `Maintain Codegen Product`     |
| `ProductApplicationName`       | -                   | `LandFixTier`                              | -                                 | -                                | `ProductIdentity.ts`      | `Maintain Codegen Product`     |
| `ProductDataFolderName`        | -                   | `LandFixTier`                              | -                                 | -                                | -                         | -                              |
| `ProductURLProtocol`           | -                   | `LandFixTier`                              | `process.env`                     | -                                | -                         | -                              |
| `ProductServerApplicationName` | -                   | -                                          | -                                 | -                                | -                         | -                              |
| `ProductEmbedderIdentifier`    | -                   | -                                          | -                                 | -                                | -                         | -                              |
| `ProductFlavor`                | -                   | `LandFixTier`                              | -                                 | -                                | `product.json`            | `Maintain Codegen Product`     |
| `NetworkMountainPort`          | `option_env!`       | -                                          | `MOUNTAIN_GRPC_PORT`              | -                                | -                         | -                              |
| `NetworkCocoonPort`            | `option_env!`       | -                                          | `COCOON_GRPC_PORT`                | -                                | -                         | -                              |
| `Tier*`                        | `cargo:rustc-env`   | `LandFixTier` / `std::env::var`            | `CocoonTierDefine`                | `Tier.ts`                        | `ResolveDefines`          | `Maintain Script Environment`  |
| `TierIPC`                      | -                   | `std::env::var`                            | -                                 | `TauriMainProcessService`        | -                         | -                              |
| `Pick`                         | -                   | `NodeResolver`                             | Spawn binary selection            | -                                | -                         | -                              |
| `Require`                      | -                   | `NodeResolver`                             | Version check                     | -                                | -                         | -                              |
| `Ship`                         | -                   | `std::env::var`                            | `process.env`                     | -                                | -                         | -                              |
| `Lodge`                        | -                   | `std::env::var`                            | `process.env`                     | -                                | -                         | -                              |
| `Extend`                       | -                   | `std::env::var`                            | `process.env`                     | -                                | -                         | -                              |
| `Probe`                        | -                   | `std::env::var`                            | `process.env`                     | -                                | -                         | -                              |
| `Skip`                         | -                   | -                                          | `process.env`                     | -                                | -                         | -                              |
| `Mute`                         | -                   | -                                          | `process.env`                     | -                                | -                         | -                              |
| `Wire`                         | -                   | -                                          | Dependency install                | -                                | -                         | -                              |
| `Install`                      | -                   | -                                          | Dependency install                | -                                | -                         | -                              |
| `Pipe`                         | `env!`              | `std::env::var`                            | `__LAND_DEFINES__`                | `import.meta.env`                | `ResolveDefines`          | -                              |
| `Emit`                         | `env!`              | `std::env::var`                            | `__LAND_DEFINES__`                | `import.meta.env`                | `ResolveDefines`          | -                              |
| `Capture`                      | `env!`              | `std::env::var`                            | `__LAND_DEFINES__`                | `import.meta.env`                | `ResolveDefines`          | -                              |
| `Trace`                        | `env!`              | `std::env::var`                            | `process.env`                     | `import.meta.env`                | `ResolveDefines`          | -                              |
| `Record`                       | -                   | `std::env::var`                            | -                                 | -                                | -                         | -                              |
| `Inspect`                      | -                   | `std::env::var`                            | -                                 | -                                | -                         | -                              |
| `Smoke`                        | -                   | `std::env::var`                            | -                                 | Smoke harness                    | -                         | -                              |
| `Disable`                      | -                   | -                                          | -                                 | -                                | `SkyBridge`               | `Rest Server`                  |
| `DisableUIFixes`               | -                   | -                                          | -                                 | -                                | -                         | `Rest Server`, [`Sky`][Sky] 🌌 |
| `DebugServer`                  | -                   | `std::env::var`                            | `process.env`                     | -                                | -                         | -                              |
| `DebugServerPort`              | -                   | `std::env::var`                            | -                                 | -                                | -                         | -                              |
| `HotReload`                    | -                   | -                                          | -                                 | -                                | -                         | `Maintain Run`                 |
| `Watch`                        | -                   | -                                          | -                                 | -                                | -                         | `Maintain Run`                 |
| `LiveReloadPort`               | -                   | -                                          | -                                 | -                                | -                         | `Maintain Run`                 |
| `LandDevURL`                   | -                   | `std::env::var`                            | -                                 | -                                | -                         | -                              |
| `BundleLevel`                  | -                   | -                                          | -                                 | -                                | -                         | `Maintain Script Sign`         |
| `CopyToDesktop`                | -                   | -                                          | -                                 | -                                | -                         | `Maintain Script Sign`         |
| `MountainDir`                  | -                   | -                                          | -                                 | -                                | -                         | `Maintain Script Sign`         |
| `Pack`                         | -                   | -                                          | -                                 | -                                | Workbench render          | `Maintain Build`               |
| `Boot`                         | -                   | -                                          | -                                 | -                                | Layout toggle             | `Maintain Build`               |

### How Each Element Consumes Variables 🔌

| Element                                    | Mechanism                               | Details                                                                                                                                                                            |
| ------------------------------------------ | --------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Mountain build.rs`                        | `cargo:rustc-env`                       | Emits `Tier*` defaults, `LAND_BUILD_ROUTE`, `LAND_SERVER_ENTRY` and `MOUNTAIN_TAURI_CONFIG_HASH`.                                                                                  |
| [`Mountain`][Mountain] ⛰️ runtime (`Rust`) | `LandFixTier` / `std::env::var`         | `LandFixTier::Resolve` reads the generated tier table with the runtime environment winning; `std::env::var` reads the remaining keys.                                              |
| [`Cocoon`][Cocoon] 🦋 (`Node.js`)          | `__LAND_DEFINES__` / `CocoonTierDefine` | `Element/Cocoon/Source/Configuration/BundlePlan.ts` writes a define file that `Rest Compile`/`Rest Bundle` substitute into the bundle.                                             |
| [`Wind`][Wind] 🍃 (`TypeScript`)           | `import.meta.env` / `__LAND_DEFINES__`  | `Element/Wind/Source/Utility/Tier.ts` resolves `import.meta.env.Tier*`, then `globalThis.__LandTiers`, then defaults.                                                              |
| [`Sky`][Sky] 🌌 (`Astro`)                  | `ResolveDefines` / generated product    | `astro.config.ts` uses `ResolveDefines` from `Element/Wind/Source/Configuration/Defines.ts`; product identity comes from `Element/Common/TypeScript/Generated/ProductIdentity.ts`. |
| [`Air`][Air] 🪁 (`Rust`)                   | `std::env::var`                         | Reads `ProductVersion` for update channel selection; verifies updates with `LAND_UPDATE_PUBLIC_KEY`.                                                                               |
| [`Vine`][Vine] 🌿 (`Rust`)                 | `build.rs` identity                     | Compiles `Element/Vine/Proto/Vine.proto` with `tonic_prost_build`; no port numbers are baked into the stubs.                                                                       |
| `localStorage`                             | Runtime override                        | `localStorage.setItem("Disable", "1")` and `localStorage.setItem("Smoke", "1")` in `DevTools` can flip gates at runtime without restarting.                                        |

### localStorage Runtime Overrides ⚙️

The following variables can be toggled at runtime via the browser `DevTools`
console:

```javascript
// Disable all Land transforms and SkyBridge installation
localStorage.setItem("Disable", "1");

// Enable boot-time smoke harness
localStorage.setItem("Smoke", "1");
```

Changes take effect on the next application cycle. A restart may be required for
some gates.

---

## 7. Usage Examples 💻

### 7.1 Overriding for Parallel Development Sessions 💻

If you need to run multiple [`Land`][Land] 🏞️ instances side-by-side with
different tier configurations, edit the `.Sample` file and point specific
sessions at it:

```bash
# Session 1: Default dev (reads .env.Land, falling back to .env.Land.Sample)
cd <repo-root>
cargo build -p Mountain

# Session 2: Experimental layers
# Temporarily swap .env.Land with a custom file
cp .env.Land .env.Land.backup
cat > .env.Land << 'EOF'
TierFileSystem=Layer4
TierFindFiles=Layer4
TierFileWatcher=Layer4
EOF
cargo build -p Mountain

# Restore original
mv .env.Land.backup .env.Land
```

Alternatively, use the `.Sample` file as a clean baseline for experiments:

```bash
# Keep your main .env.Land unchanged, experiment with Sample
cp .env.Land.Sample .env.Land.Experimental
# Edit .env.Land.Experimental with your changes
# The resolver falls back to .Sample when no dev file exists
```

### 7.2 Enabling Telemetry Debugging 📈

To debug `OTLP` telemetry flows:

```bash
# In .env.Land.Telemetry:
Pipe=http://127.0.0.1:4318
Emit=true
Capture=true
Trace=all
Record=0
```

Then run a local `Jaeger` instance:

```bash
# Jaeger all-in-one with OTLP HTTP receiver on port 4318
docker run -d --name jaeger \
	-p 16686:16686 \
	-p 4318:4318 \
	jaegertracing/all-in-one:latest
```

- `Trace=all` captures spans for all elements. Narrow it down with
  `Trace=mountain,cocoon` to reduce noise.
- `Record=1` persists [`Mountain`][Mountain] ⛰️'s dev log to
  `<app-data>/logs/<timestamp>/Mountain.dev.log`. Useful for offline inspection.

### 7.3 Using localStorage to Flip Gates at Runtime ⚙️

No restart required for these gates - toggle them in the `DevTools` console:

```javascript
// Enable boot-time smoke test harness
localStorage.setItem("Smoke", "1");

// Disable all Land transforms and SkyBridge installation
localStorage.setItem("Disable", "1");
```

To revert:

```javascript
// Clear the override (or set to "0"/"false")
localStorage.removeItem("Smoke");
localStorage.removeItem("Disable");
```

### 7.4 Disabling All Land Customizations for Bisecting ⚙️

When bisecting a regression, you may need to run with all
[`Land`][Land] 🏞️-specific transforms and bridges disabled:

**Method 1: `.env.Land.Diagnostics` file**

```bash
# In .env.Land.Diagnostics or .env.Land.Diagnostics.Sample:
Disable=true
```

**Method 2: `localStorage` (runtime only)**

```javascript
localStorage.setItem("Disable", "1");
```

When `Disable=true`:

- `Rest Server` skips the payloads and downstream transforms (a vanilla tree)
- `SkyBridge` is not installed
- The application falls back to vanilla VS Code behavior

This is ideal for `git bisect` to determine whether a regression originates in
[`Land`][Land] 🏞️'s customization layer or upstream VS Code.

### 7.5 Switching Extension Loading Modes 🧩

```bash
# Load only user extensions, skip all built-ins
Skip=true

# Completely mute all extensions (no extension host)
Mute=true

# Load development extensions from a custom path (always loads, regardless of enablement)
Probe=/path/to/my-extension

# Add additional extension directories (colon-separated on macOS/Linux)
Extend=/opt/custom-extensions:/home/user/more-extensions
```

### 7.6 Building for Production 📦

The production overlay chain is triggered automatically:

```bash
export NODE_ENV=production
# or
export Profile=release
```

This causes the resolver to merge all `.env.Land.Production.*` overlays after
their dev counterparts. Key differences:

| Variable           | Dev           | Production                             |
| ------------------ | ------------- | -------------------------------------- |
| `ProductQuality`   | `development` | `stable`                               |
| `ProductCommit`    | `dev`         | `release` (or the git SHA at tag time) |
| `Wire`             | `true`        | `false`                                |
| `Capture`          | `false`       | `false`                                |
| `Emit`             | `false`       | `false`                                |
| `Boot`             | `false`       | `true`                                 |
| `Pack`             | _(empty)_     | `electron browser sessions workbench`  |
| `TierSchemeAssets` | `FileSystem`  | `Embedded`                             |
| `Disable`          | `false`       | `false`                                |

The production overlay files are gitignored; copy the matching
`.env.Land.Production*.Sample` template to the production name to activate the
overlay.

### 7.7 Debugging [`Cocoon`][Cocoon] 🦋's `Node.js` Version 🔬

```bash
# Force a specific Node.js binary
Pick=/opt/homebrew/opt/node@24/bin/node

# Check your current Node.js version (must be >= Require value)
node --version

# Change the minimum required version
Require=22
```

If [`Cocoon`][Cocoon] 🦋 detects a version below `Require`, it will fail to
spawn with a version mismatch error.

### 7.8 Enabling Persistent [`Mountain`][Mountain] ⛰️ Logging 📋

```bash
# In .env.Land.Diagnostics:
Record=1
```

[`Mountain`][Mountain] ⛰️'s dev log will be written to:

```text
<app-data>/logs/<timestamp>/Mountain.dev.log
```

This is separate from the standard application log and includes all tagged
output (if `Trace` is also set).

---

## Appendices 📖

### A. [`Common`][Common] 🧑🏻‍🏭 Trace Tags 🏷️

When `Trace` is set in `.env.Land.Diagnostics` (or `.env.Land.Telemetry`), these
are the most common tag values:

| Tag             | Covers                                                      |
| --------------- | ----------------------------------------------------------- |
| `all`           | Every tag (verbose)                                         |
| `lifecycle`     | Application startup, shutdown, window lifecycle             |
| `ipc`           | Inter-process communication messages                        |
| `extensions`    | Extension loading, activation, deactivation                 |
| `exthost`       | Extension host calls                                        |
| `cocoon`        | [`Cocoon`][Cocoon] 🦋 (`Node.js`) process lifecycle and IPC |
| `grpc`          | `gRPC` request/response tracing                             |
| `scheme-assets` | Custom asset scheme handler operations                      |
| `filewatcher`   | Native file-watcher operations                              |
| `terminal`      | Terminal pane operations                                    |
| `task`          | Task execution                                              |
| `telemetry`     | Telemetry bridge operations                                 |
| `config`        | Configuration service operations                            |
| `storage`       | Storage operations                                          |
| `commands`      | Command dispatch                                            |
| `search`        | Search provider operations                                  |
| `scm`           | Source control operations                                   |
| `nativehost`    | Native host operations                                      |
| `model`         | Data-structure subsystem operations                         |
| `output`        | Output channel operations                                   |
| `server`        | Server operations                                           |

Combine tags: `Trace=lifecycle,ipc,extensions,grpc`

### B. File Paths Summary 📋

| File                   | Relative Path (from repo root)                                        |
| ---------------------- | --------------------------------------------------------------------- |
| Core dev               | `.env.Land`                                                           |
| Core sample            | `.env.Land.Sample`                                                    |
| Core production        | `.env.Land.Production`                                                |
| Node dev               | `.env.Land.Node`                                                      |
| Node sample            | `.env.Land.Node.Sample`                                               |
| Node production        | `.env.Land.Production.Node`                                           |
| Extensions dev         | `.env.Land.Extensions`                                                |
| Extensions sample      | `.env.Land.Extensions.Sample`                                         |
| Extensions production  | `.env.Land.Production.Extensions`                                     |
| Telemetry dev          | `.env.Land.Telemetry`                                                 |
| Telemetry sample       | `.env.Land.Telemetry.Sample`                                          |
| Telemetry production   | `.env.Land.Production.Telemetry`                                      |
| Diagnostics dev        | `.env.Land.Diagnostics`                                               |
| Diagnostics sample     | `.env.Land.Diagnostics.Sample`                                        |
| Diagnostics production | `.env.Land.Production.Diagnostics`                                    |
| Bundled dev            | `.env.Land.Bundled`                                                   |
| Bundled sample         | `.env.Land.Bundled.Sample`                                            |
| Bundled production     | `.env.Land.Production.Bundled`                                        |
| Shim dev               | `.env.Land.Shim`                                                      |
| Shim sample            | `.env.Land.Shim.Sample`                                               |
| Shim production        | `.env.Land.Production.Shim`                                           |
| Flavor RustOnly        | `.env.Land.RustOnly`                                                  |
| Flavor NodeFirst       | `.env.Land.NodeFirst`                                                 |
| Flavor Full            | `.env.Land.Full`                                                      |
| Flavor Reactor         | `.env.Land.Reactor`                                                   |
| Sourcing script        | `Maintain Script Environment`                                         |
| Resolver               | `Substrate/Compositional/Source/Environment/Resolve/Resolve_Files.rs` |

---

## Related Documentation 📖

- [Building][BuildingDoc] - build entry points and profile usage
- [BuildPipeline][BuildPipelineDoc] - build pipeline stages
- [BuildMatrix][BuildMatrixDoc] - build profile matrix
- [Shim][ShimDoc] - shim layer and `TierShim` behavior
- [Workflow][WorkflowDoc] - system workflow overview
- [Environment Variables (Filesystem
  Footprint)][FilesystemFootprintEnvironmentVariablesDoc] - environment
  variables in the filesystem footprint

---

_Last updated: December 2026_

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
[BuildMatrixDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildMatrix.md
[BuildPipelineDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[BuildingDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
[FilesystemFootprintEnvironmentVariablesDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/EnvironmentVariables.md
[ShimDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Shim.md
[WorkflowDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow.md
