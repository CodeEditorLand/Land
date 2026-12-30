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
the only raw `process.env` access lives in `EnvironmentRegistry/Reader.ts`, which
exposes the read helpers (`ReadEnvironment`, `ReadEnvironmentText`) and the write
helpers (`WriteEnvironmentText`, `ReplaceEnvironment`); per-owner typed accessors
live in `EnvironmentRegistry/<Owner>.ts` and the main module re-exports both. The
`environment-registry` validator checks row uniqueness and projection freshness
and reports the current row count. This document is the domain reference for
the `.env.Land*` layers and runtime knobs; it does not pin a row count.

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
- Release pipelines that automatically swap in production overlays without
  modifying dev files
- Bisecting - developers can disable all [`Land`][Land] 🏞️ transforms via
  `Disable=true` in `.env.Land.Diagnostics`

---

## 2. File Hierarchy 🗺️

A working tree carries 32 `.env.Land*` files: 18 tracked files (14 `.Sample`
defaults plus the four flavor overlays `.env.Land.RustOnly`,
`.env.Land.NodeFirst`, `.env.Land.Full` and `.env.Land.Reactor`) and 14
gitignored local overrides.

### Core (`.env.Land`) ⚙️

| File       | Path                                                            | Purpose                                                                             |
| ---------- | --------------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| Dev        | `.env.Land`                                                     | Product identity, tier-gating defaults, network ports                               |
| Sample     | `.env.Land.Sample`                                              | Clean template with all tier defaults                                               |
| Production | `.env.Land.Production` (template `.env.Land.Production.Sample`) | Production product identity (e.g., `ProductCommit` set to `release` or a `git` SHA) |

### Node (`.env.Land.Node`) ⚙️

| File       | Path                        | Purpose                                                      |
| ---------- | --------------------------- | ------------------------------------------------------------ |
| Dev        | `.env.Land.Node`            | `Node.js` runtime config (binary path override, min version) |
| Sample     | `.env.Land.Node.Sample`     | Template for `Node.js` runtime defaults                      |
| Production | `.env.Land.Production.Node` | Production `Node.js` overrides                               |

### Extensions (`.env.Land.Extensions`) ⚙️

| File       | Path                              | Purpose                                                                    |
| ---------- | --------------------------------- | -------------------------------------------------------------------------- |
| Dev        | `.env.Land.Extensions`            | Extension directory roots, dev/dev-load behavior, dependency install flags |
| Sample     | `.env.Land.Extensions.Sample`     | Template for extension directory defaults                                  |
| Production | `.env.Land.Production.Extensions` | Production extension layout overrides                                      |

### Telemetry (`.env.Land.Telemetry`) 📈

| File       | Path                             | Purpose                                                    |
| ---------- | -------------------------------- | ---------------------------------------------------------- |
| Dev        | `.env.Land.Telemetry`            | `OTLP` endpoint, exporter toggle, kill switch, span filter |
| Sample     | `.env.Land.Telemetry.Sample`     | Template with telemetry off                                |
| Production | `.env.Land.Production.Telemetry` | Production overlay (telemetry off)                         |

### Diagnostics (`.env.Land.Diagnostics`) 🔬

| File       | Path                               | Purpose                                                                           |
| ---------- | ---------------------------------- | --------------------------------------------------------------------------------- |
| Dev        | `.env.Land.Diagnostics`            | Debug-only knobs (DevTools, watch, log tracing, disk logging, master kill switch) |
| Sample     | `.env.Land.Diagnostics.Sample`     | Template with the development defaults                                            |
| Production | `.env.Land.Production.Diagnostics` | Production overrides (most knobs hard-disabled)                                   |

### Bundled (`.env.Land.Bundled`) 📦

| File       | Path                           | Purpose                                           |
| ---------- | ------------------------------ | ------------------------------------------------- |
| Dev        | `.env.Land.Bundled`            | Workbench bundle layout (`Pack` and `Boot` flags) |
| Sample     | `.env.Land.Bundled.Sample`     | Template for bundled workbench defaults           |
| Production | `.env.Land.Production.Bundled` | Production bundle layout overrides                |

### Shim (`.env.Land.Shim`) 🧩

| File       | Path                        | Purpose                                        |
| ---------- | --------------------------- | ---------------------------------------------- |
| Dev        | `.env.Land.Shim`            | `TierShim` activation level and tier overrides |
| Sample     | `.env.Land.Shim.Sample`     | Template for the shim overlay                  |
| Production | `.env.Land.Production.Shim` | Production overlay (`TierShim=None`)           |

### Flavors (`.env.Land.RustOnly`, `.env.Land.NodeFirst`, `.env.Land.Full`, `.env.Land.Reactor`) 🧭

| File                  | Purpose                                                                                                            |
| --------------------- | ------------------------------------------------------------------------------------------------------------------ |
| `.env.Land.RustOnly`  | Route every subsystem tier to [`Mountain`][Mountain] ⛰️ (`ProductFlavor=IWTAMMMMMM`)                               |
| `.env.Land.NodeFirst` | Route every subsystem tier to `Node` (`ProductFlavor=INTNNNNNNN`)                                                  |
| `.env.Land.Full`      | `NodeDeferred` IPC, [`Mist`][Mist] 🌫️ WebSocket, `Node` Tasks/Auth (`ProductFlavor=IFTNMMMMMM`)                   |
| `.env.Land.Reactor`   | Opt in to the Reactor/Proactor core (`CargoFeatures=ReactorBackend`); orthogonal to the tier and packaging flavors |

`Element/Maintain/Configuration/Source/Build/Resolution/Variant/Flavor/Flavors.rs`
(`Flavors::Const`) is the typed owner of the flavor overlay names (`RustOnly`,
`NodeFirst`, `Full`, `Bundled`, `Reactor`); `Bundled` is also the Bundled
domain overlay in section 4.6. The tier flavor overlays are selected by
`Maintain Build --Flavor <name>` or as a `--Variant <name>` expression; they
set `TierShim=None` as well as the tier rows. The `Reactor` overlay sets
`CargoFeatures=ReactorBackend`.

---

## 3. Sourcing Cascade 🗺️

The resolver is
`Substrate/Compositional/Source/Environment/Resolve/Resolve_Files.rs`;
`Maintain Script Environment` and `Maintain Build` call it through
`Codegen::Product::Environment`
(`Element/Maintain/Codegen/Source/Product/Environment/Fn.rs`).
Each file is merged in order, so later files override earlier ones for the same
key.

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
      substitutions, and the [Cocoon][Cocoon] 🦋 `BundlePlan.ts` define file.
    - Runtime: Read by [`Mountain`][Mountain] ⛰️ (`LandFixTier::Resolve` /
      `std::env::var`), [`Cocoon`][Cocoon] 🦋 (`process.env` and the compiled
      defines), [`Wind`][Wind] 🍃 (`import.meta.env` /
      `globalThis.__LandTiers`), and [`Sky`][Sky] 🌌 (`ResolveDefines` /
      generated product identity).

---

## 4. Variables by Domain ⚙️

### 4.1 Core ⚙️

| Variable                       | Default                   | Production Override                | Domain | Description                                                                                                                                                                                                                                              | Read By                                                                              |
| ------------------------------ | ------------------------- | ---------------------------------- | ------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------ |
| `ProductVersion`               | `1.118.0`                 | `1.118.0` (same)                   | Core   | Product version string; must satisfy every built-in extension's `engines.vscode` range                                                                                                                                                                   | `Maintain Codegen Product`/`Build`, [`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋 |
| `ProductCommit`                | `dev`                     | `release` (or git SHA at tag time) | Core   | Set by the release pipeline; `.env.Land.Production` ships `release`                                                                                                                                                                                      | `Maintain Codegen Product`/`Build`, [`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋 |
| `ProductQuality`               | `development`             | `stable`                           | Core   | Flips [`Wind`][Wind] 🍃's `productService` into release-channel mode; gates inline NLS source-map probe                                                                                                                                                  | `Maintain Codegen Product`/`Build`, [`Wind`][Wind]                                   |
| `ProductNameShort`             | `FIDDEE`                  | (same)                             | Core   | Short product name                                                                                                                                                                                                                                       | Generated product identity; [`Cocoon`][Cocoon] 🦋                                    |
| `ProductNameLong`              | `FIDDEE`                  | (same)                             | Core   | Long/full product name                                                                                                                                                                                                                                   | Generated product identity; [`Cocoon`][Cocoon] 🦋                                    |
| `ProductApplicationName`       | `fiddee`                  | (same)                             | Core   | Application executable name                                                                                                                                                                                                                              | Generated product identity                                                           |
| `ProductDataFolderName`        | `.fiddee`                 | (same)                             | Core   | User data folder name (e.g., `~/.fiddee`)                                                                                                                                                                                                                | [`Mountain`][Mountain] ⛰️ runtime (`LandFixTier`)                                    |
| `ProductURLProtocol`           | `fiddee`                  | (same)                             | Core   | Custom URL protocol scheme (`fiddee://...`)                                                                                                                                                                                                              | [`Mountain`][Mountain] ⛰️ runtime, [`Cocoon`][Cocoon] 🦋 (`InitData`)                |
| `ProductServerApplicationName` | `fiddee-server`           | (same)                             | Core   | Server application name                                                                                                                                                                                                                                  | Generated product identity                                                           |
| `ProductEmbedderIdentifier`    | `fiddee-desktop`          | (same)                             | Core   | Embedder identifier for `Tauri`                                                                                                                                                                                                                          | Generated product identity                                                           |
| `ProductFlavor`                | `IWTNMMMMMM`              | Per-flavor overlay                 | Core   | 10-char build flavor code appended to identifiers (e.g. `fiddee-IWTNMMMMMM`). Each flavor gets isolated data/config. Set `ProductFlavorLong=true` for human-readable names (`fiddee-F8`).                                                                | `Maintain Codegen Product`, `Sky product.json`, flavors                              |
| `ProductFlavorLong`            | `false`                   | (same)                             | Core   | When `true`, uses short human-readable flavor names (`F8`, `FR`, `FN`, `FC`) instead of 10-char encoding                                                                                                                                                 | `Maintain Codegen Product`                                                           |
| `NetworkMountainPort`          | `50051`                   | (same)                             | Core   | `gRPC` port for [`Mountain`][Mountain] ⛰️ RPC service                                                                                                                                                                                                    | [`Mountain`][Mountain] `option_env!`, [`Cocoon`][Cocoon] 🦋 (`MOUNTAIN_GRPC_PORT`)   |
| `NetworkCocoonPort`            | `50052`                   | (same)                             | Core   | `gRPC` port for [`Cocoon`][Cocoon] 🦋 RPC service                                                                                                                                                                                                        | [`Mountain`][Mountain] ⛰️ `option_env!`, [`Cocoon`][Cocoon] (`COCOON_GRPC_PORT`)     |
| `TierRemoteProcedureCall`      | `gRPC`                    | (same)                             | Core   | RPC transport: `gRPC` or `SharedMemory`                                                                                                                                                                                                                  | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierHTTPProxy`                | `HandRolled`              | (same)                             | Core   | HTTP proxy: `HandRolled` or `Hyper`                                                                                                                                                                                                                      | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierLogger`                   | `Standard`                | (same)                             | Core   | Logger backend: `Standard` or `Ring`                                                                                                                                                                                                                     | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierFileSystem`               | `Layer2`                  | (same)                             | Core   | File system implementation: `Layer2`, `Layer3`, or `Layer4`                                                                                                                                                                                              | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierFindFiles`                | `Layer3`                  | (same)                             | Core   | File search: `Layer3` or `Layer4`                                                                                                                                                                                                                        | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierGlob`                     | `JavaScript`              | (same)                             | Core   | Glob matching: `JavaScript` or `Native`                                                                                                                                                                                                                  | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierFileWatcher`              | `Layer4`                  | (same)                             | Core   | File watcher: `Layer4` (native notify) or `Stub` (drops all registrations)                                                                                                                                                                               | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierSchemeAssets`             | `FileSystem`              | `Embedded`                         | Core   | Asset scheme handler: `Embedded`, `Hybrid`, or `FileSystem`                                                                                                                                                                                              | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierConfiguration`            | [`Cache`][Cache] 📦       | (same)                             | Core   | Configuration service: [`Cache`][Cache] or `Eager`                                                                                                                                                                                                       | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierDiagnostics`              | `Full`                    | (same)                             | Core   | Diagnostics propagation: `Full` or `Delta`                                                                                                                                                                                                               | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierClipboard`                | `Layer3`                  | (same)                             | Core   | Clipboard: `Layer3`, `Layer4`, or `Layer5`                                                                                                                                                                                                               | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierOpenExternal`             | `Layer3`                  | (same)                             | Core   | Open external links: `Layer3` or `Layer4`                                                                                                                                                                                                                | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierDocumentMirror`           | `Full`                    | (same)                             | Core   | Document mirror mode: `Full` or `Lazy`                                                                                                                                                                                                                   | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierExtensionActivation`      | `Parallel8`               | (same)                             | Core   | Extension activation concurrency: `Sequential`, `Parallel4`, `Parallel8`, or `Parallel16`                                                                                                                                                                | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierExtensionScan`            | `Sequential`              | (same)                             | Core   | Extension scan: `Sequential` or `Parallel`                                                                                                                                                                                                               | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierModuleCache`              | `Simple`                  | (same)                             | Core   | Module caching: `Simple`, `Off`, or `Shared`                                                                                                                                                                                                             | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierTelemetry`                | `Synchronous`             | (same)                             | Core   | Telemetry transport: `Synchronous`, `Batched`, or `Off`                                                                                                                                                                                                  | [`Mountain`][Mountain] ⛰️, [`Wind`][Wind] 🍃, [`Cocoon`][Cocoon] 🦋                  |
| `TierIPC`                      | [`Mountain`][Mountain] ⛰️ | (same)                             | Core   | IPC routing tier: [`Mountain`][Mountain] (all calls to native backend), `NodeDeferred` ([`Mountain`][Mountain] first, [`Cocoon`][Cocoon] 🦋 fallback on miss), `Node` (all calls to [`Cocoon`][Cocoon] `Node.js`). Runtime switch - no rebuild required. | [`Wind`][Wind] 🍃 `TauriMainProcessService`, [`Mountain`][Mountain] runtime          |
| `MistDNS`                      | `Disabled`                | (same)                             | Core   | [`Mist`][Mist] 🌫️ DNS server switch: `Disabled` (default) or `Enabled` (opt-in, test/dev)                                                                                                                                                                | [`Mist`][Mist] (`Function::Enabled`)                                                 |
| `TierCommandEventBroadcast`    | `Off`                     | (same)                             | Core   | Opt-in dual-emit on the `gRPC` `Command.Execute` arm; `On` lets `onDidExecuteCommand` subscribers see extension-host-originated commands                                                                                                                 | [`Mountain`][Mountain] ⛰️ runtime                                                    |
| `Disable`                      | `false`                   | `false`                            | Core   | Master kill switch; skips [`Rest`][Rest] ⛱️ payloads/downstream transforms and `SkyBridge`                                                                                                                                                               | `Rest Server`, [`Sky`][Sky] 🌌                                                       |
| `DisableUIFixes`               | `false`                   | (same)                             | Core   | Skips only the UI/rendering payloads; wire payloads remain active                                                                                                                                                                                        | `Rest Server`, [`Sky`][Sky] 🌌                                                       |
| `AgentClaude`                  | _(on)_                    | (same)                             | Core   | `0`/`false`/`off`/`no` skips `~/.claude/agents` creation; absent = on                                                                                                                                                                                    | `Common::Agent::Directory`                                                           |
| `AgentCopilot`                 | _(on)_                    | (same)                             | Core   | `0`/`false`/`off`/`no` skips `~/.copilot/agents` creation; absent = on                                                                                                                                                                                   | `Common::Agent::Directory`                                                           |
| `AgentMCP`                     | _(on)_                    | (same)                             | Core   | `0`/`false`/`off`/`no` switches off the `.mcp.json` row; absent = on                                                                                                                                                                                     | `Common::Agent::Directory`                                                           |

### 4.2 Node ⚙️

| Variable  | Default   | Production Override | Domain | Description                                                                                                                                         | Read By                                  |
| --------- | --------- | ------------------- | ------ | --------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------- |
| `Pick`    | _(empty)_ | (empty)             | Node   | Absolute path to a `Node.js` binary override. If set and the file exists, it is used unconditionally. Example: `/opt/homebrew/opt/node@24/bin/node` | [`Mountain`][Mountain] ⛰️ `NodeResolver` |
| `Require` | `20`      | (same)              | Node   | Minimum `Node.js` major version required by [`Cocoon`][Cocoon] 🦋. [`Cocoon`][Cocoon] needs >= 20 for `AbortSignal` and `structuredClone`.          | [`Mountain`][Mountain] ⛰️ version check  |

### 4.3 Extensions ⚙️

| Variable  | Default   | Production Override                                                                          | Domain     | Description                                                                                                                                      | Read By                                                               |
| --------- | --------- | -------------------------------------------------------------------------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------- |
| `Ship`    | _(empty)_ | Auto-resolves to `Tauri` bundle's `Resources` directory                                      | Extensions | Built-in extension source directory. In dev, resolves to `Element/Sky/Target/Static/Application/extensions`.                                     | [`Mountain`][Mountain] ⛰️ runtime, forwarded to [`Cocoon`][Cocoon] 🦋 |
| `Lodge`   | _(empty)_ | Auto-resolves to `$HOME/.fiddee/extensions` (Unix) / `%APPDATA%\FIDDEE\extensions` (Windows) | Extensions | User extension install root. VS Code equivalent: `~/.vscode/extensions`                                                                          | [`Mountain`][Mountain] ⛰️ runtime, forwarded to [`Cocoon`][Cocoon] 🦋 |
| `Extend`  | _(empty)_ | (empty)                                                                                      | Extensions | Additional extension paths. Colon-separated on macOS/Linux, semicolon-separated on Windows. Matches `--extensions-dir`.                          | [`Mountain`][Mountain] ⛰️ runtime, forwarded to [`Cocoon`][Cocoon] 🦋 |
| `Probe`   | _(empty)_ | (empty)                                                                                      | Extensions | Development extensions root. Matches `--extensionDevelopmentPath`. Extensions here always load regardless of enablement state.                   | [`Mountain`][Mountain] ⛰️ runtime, forwarded to [`Cocoon`][Cocoon] 🦋 |
| `Skip`    | `false`   | (same)                                                                                       | Extensions | Skip built-in extensions (`--disable-extensions`). When `true`, only user and dev extensions load.                                               | [`Mountain`][Mountain] ⛰️ -> [`Cocoon`][Cocoon] 🦋                    |
| `Mute`    | `false`   | (same)                                                                                       | Extensions | Mute all extensions (built-in, user, dev). For kernel-only debugging with no extension host.                                                     | [`Mountain`][Mountain] ⛰️ -> [`Cocoon`][Cocoon] 🦋                    |
| `Wire`    | `true`    | `false`                                                                                      | Extensions | Auto-install built-in extensions' runtime dependencies (`npm install --production` at copy time). Off in prod because built-ins are pre-bundled. | [`Cocoon`][Cocoon] 🦋                                                 |
| `Install` | `true`    | `true`                                                                                       | Extensions | Auto-install runtime dependencies for user-installed extensions (same as `Wire`, applied to user tree).                                          | [`Cocoon`][Cocoon] 🦋                                                 |

### 4.4 Telemetry 📈

Telemetry is `OTLP`-only and development opt-in. The keys live in
`.env.Land.Telemetry` (template `.env.Land.Telemetry.Sample`); the production
overlay is `.env.Land.Production.Telemetry`. Release builds compile telemetry
out: Rust paths are gated on `cfg!(debug_assertions)`, and TypeScript paths on
`import.meta.env.DEV` / `NODE_ENV !== "production"`.

| Variable  | Default (`.env.Land.Telemetry.Sample`) | Production Override | Domain    | Description                                                                                                | Read By                                                                                                                                           |
| --------- | -------------------------------------- | ------------------- | --------- | ---------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Pipe`    | `http://127.0.0.1:4318`                | (same)              | Telemetry | `OTLP` HTTP collector endpoint                                                                             | [`Mountain`][Mountain] ⛰️ telemetry constants, [`Cocoon`][Cocoon] 🦋 OTLP bridge, [`Wind`][Wind] 🍃/[`Sky`][Sky] 🌌/[`Worker`][Worker] 🍩 bridges |
| `Emit`    | `false`                                | `false`             | Telemetry | `OTLP` exporter toggle; `false`/`0`/`off` drops spans                                                      | [`Mountain`][Mountain] ⛰️ `EmitOTLPSpan`, [`Cocoon`][Cocoon] 🦋, [`Wind`][Wind] 🍃/[`Sky`][Sky] 🌌/[`Worker`][Worker] 🍩                          |
| `Capture` | `false`                                | `false`             | Telemetry | Master telemetry kill switch; `false`/`0`/`off` stops `OTLP` everywhere regardless of `Emit`               | [`Mountain`][Mountain] ⛰️ `EmitOTLPSpan`, [`Cocoon`][Cocoon] 🦋, [`Wind`][Wind] 🍃/[`Sky`][Sky] 🌌/[`Worker`][Worker] 🍩                          |
| `Trace`   | _(empty)_                              | (empty)             | Telemetry | Span / element filter (comma-separated tags or `all`); empty lets `Diagnostics` pick                       | [`Mountain`][Mountain] ⛰️ runtime, [`Sky`][Sky] 🌌                                                                                                |
| `Record`  | `0`                                    | `0`                 | Telemetry | Persist [`Mountain`][Mountain] ⛰️'s dev log to `<app-data>/logs/<timestamp>/Mountain.dev.log`; `1` enables | [`Mountain`][Mountain] runtime                                                                                                                    |

The provider fallback in
`Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs` is
`Emit=true`, `Capture=true`, `Trace=all` when a key is absent; the shipped
`.env.Land.Telemetry.Sample` sets `Emit=false` and `Capture=false`, so telemetry
is off until a developer opts in.

### 4.5 Diagnostics 🔬

| Variable          | Default (`.env.Land.Diagnostics.Sample`) | Production Override | Domain      | Description                                                                                                                                                                                                              | Read By                                                                                |
| ----------------- | ---------------------------------------- | ------------------- | ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------- |
| `Inspect`         | _(unset)_                                | `(empty)`           | Diagnostics | Auto-open [`Mountain`][Mountain] ⛰️'s `WKWebView` `DevTools` at boot. macOS steals first-responder focus. Commonly set to `1` to enable.                                                                                 | [`Mountain`][Mountain] runtime                                                         |
| `Smoke`           | _(unset)_                                | `(empty)`           | Diagnostics | Run boot-time smoke harness against [`Wind`][Wind] 🍃's `CommandCatalog`. Three gates OR'd: build-time `Smoke=1`, URL `?Smoke=1`, or `localStorage.setItem("Smoke","1")`.                                                | [`Mountain`][Mountain] ⛰️ runtime, [`Wind`][Wind]                                      |
| `Trace`           | _(unset)_                                | `(empty)`           | Diagnostics | Dev-log tag selection. Comma-separated or `all`. [Common][Common] 🧑🏻‍🏭 tags: `lifecycle`, `ipc`, `extensions`, `cocoon`, `grpc`, `scheme-assets`, `filewatcher`, `terminal`, `task`, `telemetry`. Unset = tag-free output. | [`Mountain`][Mountain] ⛰️ runtime                                                      |
| `Record`          | `0`                                      | `0`                 | Diagnostics | Persist [`Mountain`][Mountain] ⛰️ dev log to disk at `<app-data>/logs/<timestamp>/Mountain.dev.log`. Set to `1` to enable.                                                                                               | [`Mountain`][Mountain] runtime                                                         |
| `Disable`         | `false`                                  | `false`             | Diagnostics | Master kill switch. Skips [`Rest`][Rest] ⛱️ payloads/downstream transforms and `SkyBridge` installation. Also controllable via `localStorage.setItem("Disable","1")`.                                                    | `Rest Server`, [`Sky`][Sky] 🌌                                                         |
| `DisableUIFixes`  | `false`                                  | `false`             | Diagnostics | When set to `true`, skips only UI/rendering/CSS/animation payloads. All wire payloads, `IPC`, extensions, rewrites, and overlays remain active. Narrower than `Disable=true`.                                            | `Rest Server`, [`Sky`][Sky] 🌌                                                         |
| `DebugServer`     | _(unset)_                                | `none`              | Diagnostics | Start [`Mountain`][Mountain] ⛰️'s `HTTP` debug server. `1` = [`Mountain`][Mountain] only on `127.0.0.1:9933`. `both` = [`Mountain`][Mountain] `:9933` + [`Cocoon`][Cocoon] 🦋 `:9934`.                                   | [`Mountain`][Mountain] runtime                                                         |
| `DebugServerPort` | `9933`                                   | _(unset)_           | Diagnostics | Port for [`Mountain`][Mountain] ⛰️'s `HTTP` debug server (default `9933`).                                                                                                                                               | [`Mountain`][Mountain] runtime                                                         |
| `HotReload`       | `true`                                   | `false`             | Diagnostics | Enable hot reload in dev mode. Set to `true` to activate. Used by `Maintain Run` and the live watch.                                                                                                                     | `Maintain Run`, `Rest Watch`                                                           |
| `Watch`           | `true`                                   | `false`             | Diagnostics | Enable file watching in dev mode. Set to `true` to activate file-change-triggered rebuilds.                                                                                                                              | `Maintain Run`, `Rest Watch`                                                           |
| `LiveReloadPort`  | `8129`                                   | `8129`              | Diagnostics | Port for the live-reload server started by `Maintain Run` / `Rest Watch` (default `8129`).                                                                                                                               | `Maintain Run`, `Rest Watch`                                                           |
| `LandDevURL`      | _(unset)_                                | _(unset)_           | Diagnostics | Explicit override for the live dev server URL; `build.devUrl` is the normal source.                                                                                                                                      | [`Mountain`][Mountain] ⛰️ `Element/Mountain/Configuration/Source/Route/URL/Dev_URL.rs` |

`Record` is also declared in `.env.Land.Telemetry` with `0`; because
`.env.Land.Diagnostics` is merged after `.env.Land.Telemetry`, a `Record=1` in
the Diagnostics file wins for the dev-log sink.

### 4.6 Bundled 📦

| Variable | Default   | Production Override                   | Domain  | Description                                                                                                                                                                                                                                                                                                                                    | Read By                          |
| -------- | --------- | ------------------------------------- | ------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------- |
| `Pack`   | _(empty)_ | `electron browser sessions workbench` | Bundled | Space-separated list of workbench variants for bundled `Vite`/`Astro` tree. Valid: `electron`, `browser`, `sessions`, `workbench`. Empty = no bundled tree (dynamic-import path used). Profile-level overrides in `Maintain Build`: `debug-electron-bundled` sets `Pack` to `electron`, `debug-browser-bundled` sets `Pack` to `browser`, etc. | [`Sky`][Sky] 🌌, `Astro` builder |
| `Boot`   | `false`   | `true`                                | Bundled | When `true`, `index.astro` renders bundled `Layout` for active workbench. When `false`, dynamic-import path is used.                                                                                                                                                                                                                           | [`Sky`][Sky] 🌌, `Astro` build   |

### 4.7 Build-Shim 📦

These variables are not stored in `.env` files. They are exported by
`Maintain Build` (or the `.vscode/land-config.json` profiles it reads) and
consumed by the build pipeline.

| Variable        | Default                                                    | Production Override           | Domain     | Description                                                                                                                                                                                | Read By                            |
| --------------- | ---------------------------------------------------------- | ----------------------------- | ---------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------- |
| `Compiler`      | [`Rest`][Rest] ⛱️                                          | Varies                        | Build-Shim | Compiler label for the current build pipeline; `Maintain Build` defaults it to [`Rest`][Rest].                                                                                             | `Maintain Build`, Element scripts  |
| `Bundle`        | `true`                                                     | Varies                        | Build-Shim | Build-driver flag that triggers bundling; set by `Featureless_Defaults` for route-only profiles.                                                                                           | Build scripts                      |
| `Clean`         | `true`                                                     | Varies                        | Build-Shim | Build-driver flag that makes the tree a function of the current build.                                                                                                                     | Build scripts                      |
| `Compile`       | `true` (production) / `false` (debug)                      | Varies                        | Build-Shim | Build-driver flag that enables the compile step.                                                                                                                                           | Build scripts                      |
| `Debug`         | `true` (debug profiles) / `false` (release)                | Varies                        | Build-Shim | Build flag from the `.vscode/land-config.json` profiles.                                                                                                                                   | Build scripts                      |
| `Dependency`    | `Microsoft/VSCode`                                         | `Microsoft/VSCode`            | Build-Shim | Dependency source (org/repo format).                                                                                                                                                       | Build scripts                      |
| `Level`         | `silent` (debug profiles)                                  | Varies                        | Build-Shim | Build output log level.                                                                                                                                                                    | Build scripts                      |
| `Browser`       | `true` for browser profiles                                | `true` for browser profiles   | Build-Shim | `"true"` when building a browser profile.                                                                                                                                                  | Build scripts                      |
| `Mountain`      | `true` for mountain profiles                               | `true` for mountain profiles  | Build-Shim | `"true"` when building a `Mountain` profile.                                                                                                                                               | Build scripts                      |
| `Electron`      | `true` for electron profiles                               | `true` for electron profiles  | Build-Shim | `"true"` when building an `Electron` profile.                                                                                                                                              | Build scripts                      |
| `NODE_ENV`      | `development` (debug) / `production` (production)          | `production`                  | Build-Shim | Selects development or production overlays and defines.                                                                                                                                    | Build scripts, Node.js             |
| `NODE_VERSION`  | `22`                                                       | `22`                          | Build-Shim | `Node.js` major staged from `Element/SideCar/<target-triple>/NODE/<version>/` into `Element/Mountain/Binary/node-<target-triple>`.                                                         | `Maintain Build` (`Stage_Sidecar`) |
| `NODE_OPTIONS`  | `--max-old-space-size=16384` (debug) / `8192` (production) | `--max-old-space-size=8192`   | Build-Shim | V8 heap-size option from the `.vscode/land-config.json` profiles.                                                                                                                          | Node.js                            |
| `RUST_LOG`      | `debug` (debug profiles) / `info` (production)             | `warn` (release, web-browser) | Build-Shim | `Rust` log level from the `.vscode/land-config.json` profiles.                                                                                                                             | `Rust` binaries                    |
| `BundleLevel`   | `debug`                                                    | `release`                     | Build-Shim | Passed to `Maintain Script Sign` to select the `Tauri` build output directory (`Target/debug/` or `Target/release/`). Set to `debug` for debug builds, `release` for production builds.    | `Maintain Script Sign`             |
| `CopyToDesktop` | _(unset)_                                                  | _(unset)_                     | Build-Shim | When set to any non-empty value, copies the signed `.app` bundle to `~/Desktop` after signing. Convenience shortcut for quick launch from `Finder`.                                        | `Maintain Script Sign`             |
| `MountainDir`   | `Element/Mountain`                                         | (same)                        | Build-Shim | Override the [`Mountain`][Mountain] ⛰️ element root directory. Default is `Element/Mountain`. Used by `Maintain Script Sign` to locate `Entitlements.plist` and the `Tauri` bundle output. | `Maintain Script Sign`             |

### 4.8 Additional verified variables 🧩

The following variables are consumed elsewhere in the codebase. Each is listed
with its verified source so every variable referenced by other documents is
defined here.

| Variable                             | Verified Source                                                                                    | Purpose                                                                                                                                          | Default                     |
| ------------------------------------ | -------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------- |
| `MOUNTAIN_GRPC_PORT`                 | `Element/Cocoon/Source/Protocol/Relay/Function/Address/RelayAddress.ts`                            | `gRPC` port used by [`Cocoon`][Cocoon] 🦋 to reach [`Mountain`][Mountain] ⛰️                                                                     | `50051`                     |
| `COCOON_GRPC_PORT`                   | `Element/Cocoon/Source/Protocol/Server/Function/Stream/PortNumber.ts`                              | `gRPC` port used by [`Cocoon`][Cocoon] 🦋 for its own service                                                                                    | `50052`                     |
| `DebugServerPortMountain`            | `Element/Mountain/Configuration/Source/Binary/Host/Debug/WebKitServer.rs`                          | Port for the [`Mountain`][Mountain] ⛰️ `HTTP` debug server                                                                                       | `9933`                      |
| `DebugServerPort`                    | `Element/Mountain/Configuration/Source/Binary/Host/Debug/WebKitServer.rs`                          | Alternate name for the [`Mountain`][Mountain] ⛰️ `HTTP` debug server port                                                                        | `9933`                      |
| `DebugServerPortCocoon`              | `Element/Mountain/Configuration/Source/Binary/Host/Debug/WebKitServer.rs`                          | Port for the [`Cocoon`][Cocoon] 🦋 `HTTP` debug server                                                                                           | `9934`                      |
| `LandDevURL`                         | `Element/Mountain/Configuration/Source/Route/URL/Dev_URL.rs`                                       | Explicit override for the live dev server URL                                                                                                    | _(unset)_                   |
| `HotReload`                          | `Maintain Run` / `Rest Watch`                                                                      | Enable hot reload in dev mode                                                                                                                    | `true` (Sample)             |
| `Watch`                              | `Maintain Run` / `Rest Watch`                                                                      | Enable file-change-triggered rebuilds                                                                                                            | `true` (Sample)             |
| `LiveReloadPort`                     | `Maintain Run` / `Rest Watch`                                                                      | Live-reload server port                                                                                                                          | `8129`                      |
| `Pipe`                               | `.env.Land.Telemetry` / `Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs`        | `OTLP` collector endpoint                                                                                                                        | `http://127.0.0.1:4318`     |
| `Emit`                               | `.env.Land.Telemetry` / `Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs`        | `OTLP` exporter toggle                                                                                                                           | `false` (shipped)           |
| `Capture`                            | `.env.Land.Telemetry` / `Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs`        | Master telemetry kill switch                                                                                                                     | `false` (shipped)           |
| `LAND_WINDOWS_CERTIFICATE_PASSWORD`  | `Element/Maintain/Configuration/Source/Script/Release/Sign.rs`                                     | Certificate password passed to `signtool /p` for a `certificate` file (masked in printed command lines; not passed for a `thumbprint`-only flow) | _(unset)_                   |
| `LAND_UPDATER_BASE_URL`              | `Element/Maintain/Configuration/Source/Script/Release/Updater.rs`                                  | Base URL the updater manifest's download links point at                                                                                          | _(unset)_                   |
| `LAND_UPDATER_PUBLISH_DIR`           | `Element/Maintain/Configuration/Source/Script/Release/Updater.rs`                                  | Local directory to stage `latest.json`, artefacts and `.sig` files                                                                               | _(unset)_                   |
| `LAND_UPDATER_NOTES`                 | `Element/Maintain/Configuration/Source/Script/Release/Updater.rs`                                  | Release notes written into the updater manifest's `notes` field                                                                                  | _(unset)_                   |
| `LAND_UPDATE_PUBLIC_KEY`             | `Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/VerifySignature.rs` | Base64 Ed25519 public key [Air][Air] 🪁 uses to verify a signed update package (signed packages fail closed when unset)                          | _(unset)_                   |
| `TAURI_SIGNING_PRIVATE_KEY`          | `Element/Maintain/Configuration/Source/Script/Release/Updater.rs`                                  | Tauri updater signing key for artefacts without a `.sig`                                                                                         | _(unset)_                   |
| `TAURI_SIGNING_PRIVATE_KEY_PATH`     | `Element/Maintain/Configuration/Source/Script/Release/Updater.rs`                                  | Path to the Tauri updater signing key                                                                                                            | _(unset)_                   |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Tauri CLI (`pnpm tauri signer sign`)                                                               | Password for the Tauri updater signing key                                                                                                       | _(unset)_                   |
| `NODE_VERSION`                       | `Maintain Build` (`Featureless_Defaults`)                                                          | `Node.js` version staged for the sidecar                                                                                                         | `22`                        |
| `NODE_OPTIONS`                       | `Maintain Build` / `.vscode/land-config.json` profiles                                             | V8 heap-size option                                                                                                                              | `--max-old-space-size=8192` |
| `RUST_LOG`                           | `Maintain Build` / `.vscode/land-config.json` profiles                                             | `Rust` log level; `info` for `production`, `warn` for `release` and `web-browser`                                                                | `info` / `warn`             |

Shim variables from `.env.Land.Shim`:

| Variable        | Verified Source  | Purpose                                                                       |
| --------------- | ---------------- | ----------------------------------------------------------------------------- |
| `TierShim`      | `.env.Land.Shim` | Shim activation level: `None` (default), `Proxy`, `Replace`, `Own`, `Preempt` |
| `ProductFlavor` | `.env.Land.Shim` | Product flavor code for the shim overlay                                      |

The shim overlay also repeats the per-subsystem `Tier*` rows; the per-subsystem
table below lists their defaults.

The flavor files `.env.Land.Full`, `.env.Land.RustOnly`, and
`.env.Land.NodeFirst` also set `TierShim` and `ProductFlavor`.

Per-subsystem tier values from `.env.Land.Sample`:

| Variable                    | Verified Source    | Default                   | Purpose                             |
| --------------------------- | ------------------ | ------------------------- | ----------------------------------- |
| `TierRemoteProcedureCall`   | `.env.Land.Sample` | `gRPC`                    | RPC transport tier                  |
| `TierHTTPProxy`             | `.env.Land.Sample` | `HandRolled`              | HTTP proxy tier                     |
| `TierLogger`                | `.env.Land.Sample` | `Standard`                | Logger backend tier                 |
| `TierIPC`                   | `.env.Land.Sample` | [`Mountain`][Mountain] ⛰️ | IPC routing tier                    |
| `TierFileSystem`            | `.env.Land.Sample` | `Layer2`                  | File system tier                    |
| `TierFindFiles`             | `.env.Land.Sample` | `Layer3`                  | File search tier                    |
| `TierGlob`                  | `.env.Land.Sample` | `JavaScript`              | Glob matching tier                  |
| `TierFileWatcher`           | `.env.Land.Sample` | `Layer4`                  | File watcher tier                   |
| `TierSchemeAssets`          | `.env.Land.Sample` | `FileSystem`              | Asset scheme tier                   |
| `TierConfiguration`         | `.env.Land.Sample` | [`Cache`][Cache] 📦       | Configuration tier                  |
| `TierDiagnostics`           | `.env.Land.Sample` | `Full`                    | Diagnostics propagation tier        |
| `TierClipboard`             | `.env.Land.Sample` | `Layer3`                  | Clipboard tier                      |
| `TierOpenExternal`          | `.env.Land.Sample` | `Layer3`                  | Open external tier                  |
| `TierDocumentMirror`        | `.env.Land.Sample` | `Full`                    | Document mirror tier                |
| `TierExtensionActivation`   | `.env.Land.Sample` | `Parallel8`               | Extension activation tier           |
| `TierExtensionScan`         | `.env.Land.Sample` | `Sequential`              | Extension scan tier                 |
| `TierModuleCache`           | `.env.Land.Sample` | `Simple`                  | Module cache tier                   |
| `TierTelemetry`             | `.env.Land.Sample` | `Synchronous`             | Telemetry transport tier            |
| `TierTerminal`              | `.env.Land.Sample` | [`Mountain`][Mountain] ⛰️ | Terminal tier                       |
| `TierSCM`                   | `.env.Land.Sample` | [`Mountain`][Mountain] ⛰️ | `SCM` tier                          |
| `TierDebug`                 | `.env.Land.Sample` | [`Mountain`][Mountain] ⛰️ | Debug tier                          |
| `TierLanguageFeatures`      | `.env.Land.Sample` | [`Mountain`][Mountain] ⛰️ | Language features tier              |
| `TierSearch`                | `.env.Land.Sample` | [`Mountain`][Mountain] ⛰️ | Search tier                         |
| `TierOutputChannel`         | `.env.Land.Sample` | [`Mountain`][Mountain] ⛰️ | Output channel tier                 |
| `TierNativeHost`            | `.env.Land.Sample` | [`Mountain`][Mountain] ⛰️ | Native host tier                    |
| `TierTreeView`              | `.env.Land.Sample` | [`Mountain`][Mountain] ⛰️ | Tree view tier                      |
| `TierStorage`               | `.env.Land.Sample` | [`Mountain`][Mountain] ⛰️ | Storage tier                        |
| `TierModel`                 | `.env.Land.Sample` | [`Mountain`][Mountain] ⛰️ | Data structure subsystem tier       |
| `TierTasks`                 | `.env.Land.Sample` | `Node`                    | Tasks tier                          |
| `TierAuth`                  | `.env.Land.Sample` | `Node`                    | `Auth` tier                         |
| `TierEncryption`            | `.env.Land.Sample` | [`Mountain`][Mountain] ⛰️ | Encryption tier                     |
| `TierExtensionHost`         | `.env.Land.Sample` | `Process`                 | Extension host tier                 |
| `TierWebSocket`             | `.env.Land.Sample` | `Disabled`                | `WebSocket` tier                    |
| `TierCommandEventBroadcast` | `.env.Land.Sample` | `Off`                     | Command event broadcast tier        |
| `MistDNS`                   | `.env.Land.Sample` | `Disabled`                | [`Mist`][Mist] 🌫️ DNS server switch |

Node and telemetry keys verified in their domain files:

| Variable  | Verified Source                     | Purpose                                      | Default                 |
| --------- | ----------------------------------- | -------------------------------------------- | ----------------------- |
| `Pick`    | `.env.Land.Node.Sample` (commented) | Absolute path to a `Node.js` binary override | _(empty)_               |
| `Pipe`    | `.env.Land.Telemetry.Sample`        | `OTLP` collector endpoint                    | `http://127.0.0.1:4318` |
| `Emit`    | `.env.Land.Telemetry.Sample`        | `OTLP` exporter toggle                       | `false`                 |
| `Capture` | `.env.Land.Telemetry.Sample`        | Master telemetry kill switch                 | `false`                 |
| `Trace`   | `.env.Land.Telemetry.Sample`        | Span / element filter                        | _(empty)_               |
| `Record`  | `.env.Land.Telemetry.Sample`        | Persist [`Mountain`][Mountain] ⛰️ dev log    | `0`                     |

`MOUNTAIN_GRPC_PORT` and `COCOON_GRPC_PORT` are read directly by
[`Cocoon`][Cocoon] 🦋 and are distinct from the build-time `NetworkMountainPort`
and `NetworkCocoonPort` values listed in section 4.1.

### 4.9 [Cocoon][Cocoon] 🦋 runtime variables

These are process-environment values [`Cocoon`][Cocoon] 🦋 reads at runtime or
build time (not `.env` build keys). [`Mountain`][Mountain] ⛰️ writes
`LAND_INIT_DATA_FILE` into the spawned sidecar's environment; the rest are read
directly by `Element/Cocoon/Source/`. The default hosting path is single-process
(`CocoonInProcess`, no child spawn); the `Child`, [`Worker`][Worker] 🍩 and
`Stdio` hosting/transport variants remain available.

| Variable                    | Verified Source                                                                                                                                                 | Purpose                                                                                                                                           | Default                                 |
| --------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------- |
| `LAND_INIT_DATA_FILE`       | `Element/Cocoon/Source/Protocol/InitData.ts`; `Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Launch/LaunchAndManageCocoonSideCar.rs` | Path to the `CocoonInitData.json` [Mountain][Mountain] ⛰️ writes (workspace folders, extensions, configuration); overrides synthesized `InitData` | _(unset: synthesize)_                   |
| `LAND_VSCODE_OUT`           | `Element/Cocoon/Source/Protocol/Rest.ts`                                                                                                                        | Root of the compiled `VS Code` tree containing `extensionHostProcess.js`                                                                          | [Rest][Rest] ⛱️ output candidate        |
| `LAND_EXTENSION_DIRS`       | `Element/Cocoon/Source/Protocol/InitData.ts`                                                                                                                    | Comma-separated extension roots to scan                                                                                                           | [Rest][Rest] ⛱️ `extensions/` directory |
| `LAND_STORAGE_HOME`         | `Element/Cocoon/Source/Protocol/InitData.ts`                                                                                                                    | Storage root for `globalStorage` / `workspaceStorage`                                                                                             | temp directory                          |
| `LAND_LOGS_DIR`             | `Element/Cocoon/Source/Protocol/InitData.ts`                                                                                                                    | Log directory for the extension host                                                                                                              | temp directory                          |
| `LAND_ACTIVATE_EVENT`       | `Element/Cocoon/Source/Protocol/Drive.ts`                                                                                                                       | Activation event passed to `$activateByEvent`                                                                                                     | `*`                                     |
| `LAND_DRIVE_DELAY_MS`       | `Element/Cocoon/Source/Protocol/Drive.ts`                                                                                                                       | Optional settle delay before `Drive` activates the extension host (readiness is the `Initialized` handshake)                                      | `0`                                     |
| `LAND_EXTENSION_DELTA_FILE` | `Element/Cocoon/Source/Protocol/Drive.ts`                                                                                                                       | JSON snapshot applied as a `$deltaExtensions` delta after activation                                                                              | _(unset)_                               |
| `LAND_MOUNTAIN_GRPC`        | `Element/Cocoon/Source/Protocol/Relay.ts`                                                                                                                       | Full `host:port` (or URL) of [Mountain][Mountain] ⛰️'s [Vine][Vine] 🌿 gRPC server for `Relay` calls                                              | _(unset: use host/port below)_          |
| `MOUNTAIN_GRPC_HOST`        | `Element/Cocoon/Source/Protocol/Relay.ts`                                                                                                                       | Host of [Mountain][Mountain] ⛰️'s [Vine][Vine] 🌿 gRPC server                                                                                     | `127.0.0.1`                             |
| `MOUNTAIN_GRPC_PORT`        | `Element/Cocoon/Source/Protocol/Relay.ts`                                                                                                                       | Port of [Mountain][Mountain] ⛰️'s [Vine][Vine] 🌿 gRPC server                                                                                     | `50051`                                 |
| `COCOON_GRPC_PORT`          | `Element/Cocoon/Source/Protocol/Server.ts`                                                                                                                      | Port of [Cocoon][Cocoon] 🦋's own [Vine][Vine] 🌿 gRPC server                                                                                     | `50052`                                 |
| `VINE_AUTH_TOKEN`           | `Element/Cocoon/Source/Protocol/Relay.ts`, `Element/Cocoon/Source/Protocol/Server.ts`                                                                           | Shared token sent as `x-vine-auth-token` metadata / checked on [Cocoon][Cocoon] 🦋's server                                                       | _(required by policy)_                  |
| `MOUNTAIN_ENABLE_TLS`       | `Element/Cocoon/Source/Configuration/Route.ts`                                                                                                                  | Enable TLS for `Relay` when the route policy requires it                                                                                          | disabled                                |
| `MOUNTAIN_TLS_CA`           | `Element/Cocoon/Source/Protocol/Relay.ts`                                                                                                                       | CA certificate path for `Relay` TLS                                                                                                               | _(unset)_                               |
| `LAND_SHIM_EXIT_AFTER_MS`   | `Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts`                                                                                                 | Auto-exit timer for smoke runs                                                                                                                    | _(unset)_                               |
| `LAND_EXTHOST_TRANSPORT`    | `Element/Cocoon/Source/Configuration/Variants.ts`                                                                                                               | Explicit extension-host transport: `Pipe`, `Bridge`, `InheritedSocket`, `MessagePort`, or `Stdio`                                                 | route transport                         |
| `LAND_EXTHOST_CHILD`        | `Element/Cocoon/Source/Configuration/Variants.ts`                                                                                                               | `1` selects the opt-in `CocoonChild` hosting variant; unset keeps the default single-process path                                                 | _(unset)_                               |
| `LAND_COCOON_VARIANT`       | `Element/Cocoon/Source/Configuration/Variants.ts`                                                                                                               | Content variant for the build: `Main`, `Child`, `Bridge`, `Hooks`, or `All`                                                                       | `Main`                                  |
| `LAND_COCOON_BUILD`         | `Element/Cocoon/Source/Configuration/Variants.ts`                                                                                                               | Build mode: `Source`, `Bundle`, or `Both`                                                                                                         | `Both`                                  |
| `VSCODE_EXTHOST_IPC_HOOK`   | `Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts`                                                                                                 | IPC hook the vanilla extension host connects back to                                                                                              | _(unset)_                               |
| `VSCODE_PARENT_PID`         | `Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts`                                                                                                 | Parent pid exposed to the extension host                                                                                                          | current pid                             |
| `Mend`                      | `Element/Cocoon/Source/Utility/Land/Fix/Log.ts`                                                                                                                 | Log format: `off`, `short`, `long`, or a tag allowlist                                                                                            | `short`                                 |
| `Trace`                     | `Element/Cocoon/Source/Services/Dev/Log/Function/CocoonDevLog.ts`                                                                                               | Dev-log tag filter                                                                                                                                | _(empty)_                               |

`Element/Cocoon/README.md` § Runtime Environment lists the same
[Cocoon][Cocoon] 🦋 values with their defaults.

---

## 5. Tier-Gating Feature Mapping 🏗️

Tier values from `.env.Land*` are runtime `Tier*` environment constants.
`Element/Maintain/Codegen/Source/Output/Tier/CargoFeatures.rs` is
empty: no `Tier*` value activates a `Cargo` feature in a consumer crate. The
compile-time defaults are emitted by
`Substrate/Compositional/Source/Environment/Emit/Emit_Tier_Defaults.rs`;
[`Mountain`][Mountain] ⛰️ reads them through `LandFixTier::Resolve` (the runtime
environment wins over the baked value), [`Wind`][Wind] 🍃 reads
`Element/Wind/Source/Utility/Tier.ts`, and [`Cocoon`][Cocoon] 🦋 receives
`CocoonTierDefine`/`__LAND_DEFINES__` in its build.

| Variable                    | Default                   | Values                                                    |
| --------------------------- | ------------------------- | --------------------------------------------------------- |
| `TierRemoteProcedureCall`   | `gRPC`                    | `gRPC`, `SharedMemory`                                    |
| `TierHTTPProxy`             | `HandRolled`              | `HandRolled`, `Hyper`                                     |
| `TierLogger`                | `Standard`                | `Standard`, `Ring`                                        |
| `TierFileSystem`            | `Layer2`                  | `Layer2`, `Layer3`, `Layer4`                              |
| `TierFindFiles`             | `Layer3`                  | `Layer3`, `Layer4`                                        |
| `TierGlob`                  | `JavaScript`              | `JavaScript`, `Native`                                    |
| `TierFileWatcher`           | `Layer4`                  | `Stub`, `Layer4`                                          |
| `TierSchemeAssets`          | `Embedded`                | `Embedded`, `FileSystem`, `Hybrid`                        |
| `TierConfiguration`         | [`Cache`][Cache] 📦       | [`Cache`][Cache], `Eager`                                 |
| `TierDiagnostics`           | `Full`                    | `Full`, `Delta`                                           |
| `TierClipboard`             | `Layer3`                  | `Layer3`, `Layer4`, `Layer5`                              |
| `TierOpenExternal`          | `Layer3`                  | `Layer3`, `Layer4`                                        |
| `TierDocumentMirror`        | `Full`                    | `Full`, `Lazy`                                            |
| `TierExtensionActivation`   | `Parallel8`               | `Sequential`, `Parallel4`, `Parallel8`, `Parallel16`      |
| `TierExtensionScan`         | `Sequential`              | `Sequential`, `Parallel`                                  |
| `TierModuleCache`           | `Simple`                  | `Off`, `Simple`, `Shared`                                 |
| `TierTelemetry`             | `Synchronous`             | `Synchronous`, `Batched`, `Off`                           |
| `TierIPC`                   | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `NodeDeferred`, `Node`            |
| `TierTerminal`              | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                            |
| `TierSCM`                   | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                            |
| `TierDebug`                 | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                            |
| `TierLanguageFeatures`      | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                            |
| `TierSearch`                | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                            |
| `TierOutputChannel`         | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                            |
| `TierNativeHost`            | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                            |
| `TierTreeView`              | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                            |
| `TierStorage`               | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                            |
| `TierModel`                 | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                            |
| `TierTasks`                 | `Node`                    | [`Mountain`][Mountain] ⛰️, `Node`, `WebSocket`            |
| `TierAuth`                  | `Node`                    | [`Mountain`][Mountain] ⛰️, `Node`, `WebSocket`            |
| `TierEncryption`            | [`Mountain`][Mountain] ⛰️ | [`Mountain`][Mountain], `Node`                            |
| `TierExtensionHost`         | `Process`                 | `Process`, `Disabled`                                     |
| `TierWebSocket`             | `Disabled`                | `Disabled`, [`Mountain`][Mountain] ⛰️, [`Mist`][Mist] 🌫️ |
| `TierCommandEventBroadcast` | `Off`                     | `Off`, `On`                                               |
| `MistDNS`                   | `Disabled`                | `Disabled`, `Enabled`                                     |

### Notes 📋

- The capability table lives in
  `Element/Maintain/Codegen/Source/Output/Tier/Table/Capabilities.rs`.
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

### A. [Common][Common] 🧑🏻‍🏭 Trace Tags 🏷️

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

- [Building](Building.md) - build entry points and profile usage
- [BuildPipeline](BuildPipeline.md) - build pipeline stages
- [BuildMatrix](BuildMatrix.md) - build profile matrix
- [Shim](Shim.md) - shim layer and `TierShim` behavior
- [Workflow](Workflow.md) - system workflow overview
- [Environment Variables (Filesystem Footprint)](FilesystemFootprint/EnvironmentVariables.md) -
  environment variables in the filesystem footprint

---

_Last updated: December 2026_

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
