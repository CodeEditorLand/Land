# Build Pipeline

> [!IMPORTANT] **Current architecture (supersedes the details below).** Where
> this document and the source disagree, the source wins.
>
> - **17 Elements**: `Air`, `Cache`, `Cocoon`, `Common`, `Echo`, `Exchange`,
>   `Grove`, `Maintain`, `Mist`, `Mountain`, `Rest`, `SideCar`, `Sky`, `Vine`,
>   `Water`, `Wind`, `Worker`. There is no `Output` Element - `Rest` owns the
>   compiled VS Code tree.
> - **Cocoon**: single-process `Node.js` host of the vanilla VS Code
>   `extensionHostProcess.js` from `Rest` (`RPCProtocol` / `MainContext` /
>   `ExtHostContext`). No Effect-TS `vscode` shim and no child-process spawn
>   (`LAND_EXTHOST_CHILD` is gone).
> - **Grove**: `Rust`/`WASM` extension host (`Wasmtime` sandbox) providing the
>   `extension-host` capability; not a store.
> - **Wind**: `Electron`→`Tauri` compatibility layer; dropped its generated
>   `SurfaceTable.ts` / `Module.ts` tree (`Sky` resolves its workbench surface
>   locally).
> - **Sky**: 10 shells, one shared `CSP.ts`, `SkyBridge` with 186 `sky://`
>   channels (excluded from CI for now).
> - **Water**: emits Mountain's `Configuration/Generated/Water/` tree and the
>   Vine and Cocoon `Configuration/Generated` trees; `SurfaceTree::Elements()`
>   is empty at HEAD.
> - **Maintain**: `Rust` CLI verbs; no `.sh` scripts except each Element's
>   `prepublishOnly.sh`.
> - **Telemetry**: `OTLP`-only, dev opt-in. `PostHog` is decommissioned - any
>   `PostHog*` variables or mentions below are historical and inert.
> - **Vine** gRPC: loopback + token + optional TLS. **Builds**: single-Variant,
>   `Maintain Build --Variant <name>`.

The complete build pipeline for the **Land** code editor, from environment
variable resolution through binary artifact production. The pipeline is a
multi-stage, multi-language process that coordinates `Rust`, `TypeScript`, and
static asset compilation across 15+ component workspaces.

> [!NOTE]
>
> **The code is the authority; this document is a description of it.** Four
> sections below described the pre-`Rest` pipeline and were corrected on
> 2026-12-14 against the source: stage 1 no longer needs `npm`, `PreBake` no
> longer writes the extension manifest, `Output` no longer bundles through
> `ESBuild`, and `Rest` is no longer an optional path. Where this document and
> `Element/Rest/Source` disagree, the source is right and this file is a bug.

---

## Table of Contents 📖

1. [Pipeline Overview](#pipeline-overview)
2. [Environment Variable System](#environment-variable-system)
3. [Build Entry Point](#build-entry-point)
4. [Profile System](#profile-system)
5. [Env Propagation to Each Element](#env-propagation-to-each-element)
6. [Rust Build Process](#rust-build-process)
7. [TypeScript Build Process](#typescript-build-process)
8. [Artifact Layout](#artifact-layout)
9. [Rest Transform Pipeline](#rest-transform-pipeline)
10. [Worker Build Process](#worker-build-process)
11. [SideCar Binary Management](#sidecar-binary-management)
12. [Related Documentation](#related-documentation)

---

## Pipeline Overview 📋

The **Land** build has six stages:

1. **VS Code platform compile** - `Rest server` compiles the vendored TypeScript
   from source with `OXC`. No `npm`, no pre-compiled `out/`.
2. **TypeScript build** - `pnpm prepublishOnly` for `Wind`, `Cocoon`, `Output`,
   `Sky`, `Worker`
3. **Extension manifest** - derived by `Rest::Extensions` inside the same verb
   as the compile, from the tree that verb just placed. `beforeBundleCommand` is
   empty; nothing else writes this file.
4. **Rust build** - `cargo build -p Mountain`
5. **Tauri bundle** - `pnpm tauri build`
6. **Re-sign** - `Maintain Script Sign` strips quarantine bits and re-applies
   entitlements; `Maintain Script Notarize` then submits the bundle and staples
   the ticket, and `Maintain Script Updater` signs the updater artefacts and
   writes the manifest (see
   [`Building.md`](Building.md#signing-notarization--updater-distribution))

```mermaid
sequenceDiagram
    participant Env as .env.Land files
    participant BS as Maintain Build
    participant S1 as Stage 1: VS Code
    participant S2T as Stage 2: TypeScript
    participant S3 as Stage 3: Manifest
    participant S4R as Stage 4: Rust
    participant S5 as Stage 5: Tauri bundle
    participant S6 as Stage 6: Re-sign
    participant App as Land Application

    Env->>BS: Export `.env.Land*` files across the domain hierarchy
    BS->>S1: Invoke Rest server (source -> tree)
    BS->>S2T: Invoke pnpm prepublishOnly (ESBuild / Vite / Astro)
    BS->>S4R: Invoke cargo build -p Mountain
    S4R->>S5: pnpm tauri build
    S1->>S3: Rest::Extensions derives the manifest
    S3-->>S4R: extensions.manifest.json bundled as a resource
    S5->>S6: BundleLevel=debug Element/Maintain/Target/release/Maintain Script Sign
    S1-->>S4R: Compiled platform code
    S1-->>S2T: Compiled platform code
    S4R->>App: Native backend (Mountain, Echo, Mist, etc.)
    S2T->>App: Frontend bundles (Sky, Wind, Cocoon)
    S6->>App: Correctly-entitled .app bundle
```

### Stage 1: VS Code Platform Compilation 📦

The VS Code source is vendored as a `Git` submodule at
`Dependency/Microsoft/Dependency/Editor`. Stage 1 produces the compiled
JavaScript platform code that `Cocoon` and `Sky` consume:

> [!IMPORTANT]
>
> The vendored editor is read as **source**. `Rest` compiles
> `Dependency/Microsoft/Dependency/Editor/src` with `OXC` in one process, so
> there is no `npm install`, no `npm run compile`, and no dependency on a
> pre-compiled `out/`. Node 24 is needed only by the `TypeScript` elements in
> stage 2, not by the platform compile.

```sh
# The submodule must be present and pinned; it is not built here.
cd Dependency/Microsoft/Dependency/Editor
git fetch --all
git reset --hard Parent/main
git clean -dfx
```

`Rest server` walks that `src` tree, compiles the TypeScript, carries the
non-TypeScript half from the same `src`, and places the result at
`Element/Rest/Target/Microsoft/VSCode`. `Cocoon` and `Sky` consume that tree.

The old `compile-extensions-build` step produced `out-<platform>` directories of
compiled extension JavaScript. That is now `Rest::Extensions::Compile`, which
compiles an extension's `src` from the placed tree.

### Stage 2: Land Application Assembly 📦

Stage 2 compiles the native `Rust` backend and bundles the `TypeScript` frontend
into a runnable `Tauri` application:

```sh
cd Land
export Trace=all Record=1 Disable=false
Maintain Build --Profile debug-electron-bundled
```

The build script invokes, in sequence:

1. **TypeScript build** (`pnpm prepublishOnly`) - `Output`, `Cocoon`, `Worker`,
   `Wind`, `Sky`
    - `Output`'s script is a one-line `Rest server` driver: the compile, carry,
      strip, generate, manifest and placement all happen inside that verb
    - `Cocoon` compilation via `ESBuild` for the extension host
    - `Worker` compilation via `ESBuild` for the service worker
    - `Wind` + `Sky` compilation via `Vite`/`Astro` for the UI layer
2. **Rust workspace compilation** via `cargo build -p Mountain`
3. **Tauri bundling** for the final `.app` bundle
4. **Re-sign** (`Maintain Script Sign`):
    - Strips macOS quarantine bits with `xattr -cr`
    - Re-signs with `codesign --force --deep --sign -`
    - Applies `Entitlements.plist` (hardened runtime + JIT + file-picker TCC)
    - Reads `BundleLevel`, `CopyToDesktop`, and `MountainDir`
    - On Windows signs the installer with `signtool`; on Linux detach-signs the
      package with `gpg` (see
      [`Building.md`](Building.md#signing-notarization--updater-distribution))
    - Invoked automatically by `Maintain Build`:
        ```sh
        BundleLevel=debug Element/Maintain/Target/release/Maintain Script Sign
        ```
5. **Notarize and update** (release builds):
    - `Maintain Script Notarize` runs `xcrun notarytool submit --wait` and
      `xcrun stapler staple` on macOS using `binary.notarize.macos`
    - `Maintain Script Updater` signs artefacts with `pnpm tauri signer sign`
      and writes `bundle/updater/latest.json` using `binary.updater`
    - Set `LAND_UPDATER_BASE_URL` for the manifest links and
      `LAND_UPDATER_PUBLISH_DIR` to stage a publish directory; remote upload is
      the release pipeline's step

---

## Environment Variable System ⚙️

**Land** uses a multi-file `.env` system with 17 checked-in profile/overlay
files plus matching `.Sample` defaults across the domain hierarchy:

### File Discovery ⚙️

The build script resolves env files in this priority order:

1. `$Land_Env_File` (if explicitly exported)
2. `.env.Land` (local gitignored overrides)
3. `../.env.Land` (one level up)
4. `.env.Land.Sample` (checked-in defaults)
5. `../.env.Land.Sample`

The resolved file is sourced via `set -a; . "$EnvFile"; set +a`, exporting every
key-value pair into the shell environment so every child tool inherits the same
variable set. The `Land_Env_File` variable is read by
`Maintain Script Environment`.

### File Hierarchy by Domain ⚙️

| Domain      | Suffix         | Dev File                | Sample File                    | Production File                    |
| ----------- | -------------- | ----------------------- | ------------------------------ | ---------------------------------- |
| Core        | (none)         | `.env.Land`             | `.env.Land.Sample`             | `.env.Land.Production`             |
| Node        | `.Node`        | `.env.Land.Node`        | `.env.Land.Node.Sample`        | `.env.Land.Production.Node`        |
| Extensions  | `.Extensions`  | `.env.Land.Extensions`  | `.env.Land.Extensions.Sample`  | `.env.Land.Production.Extensions`  |
| PostHog     | `.PostHog`     | `.env.Land.PostHog`     | `.env.Land.PostHog.Sample`     | `.env.Land.Production.PostHog`     |
| Diagnostics | `.Diagnostics` | `.env.Land.Diagnostics` | `.env.Land.Diagnostics.Sample` | `.env.Land.Production.Diagnostics` |
| Bundled     | `.Bundled`     | `.env.Land.Bundled`     | `.env.Land.Bundled.Sample`     | `.env.Land.Production.Bundled`     |

There is no `.env.Land.Production.Sample`; production configuration uses
`.env.Land.Production` and its per-domain counterparts. Production overlays
activate when `NODE_ENV=production` or when the active `Profile` contains
`release`.

> [!NOTE] `PostHog` is decommissioned and its `.env.Land.PostHog*` files are no
> longer shipped; the row is kept as historical naming only. Telemetry is
> `OTLP`-only and dev opt-in.

### Profile-to-File Mapping ⚙️

Each build profile loads a specific combination of env files:

| Profile                   | Files Loaded                                                | Purpose                         |
| ------------------------- | ----------------------------------------------------------- | ------------------------------- |
| Development               | `.env.Land`                                                 | Default local development       |
| Development + Bundled     | `.env.Land` + `.env.Land.Bundled`                           | Dev with pre-compiled workbench |
| Development + Extensions  | `.env.Land` + `.env.Land.Extensions`                        | Dev with extension installation |
| Development + Node        | `.env.Land` + `.env.Land.Node`                              | Dev with specific Node version  |
| Development + PostHog     | `.env.Land` + `.env.Land.PostHog`                           | Dev with telemetry enabled      |
| Development + Diagnostics | `.env.Land` + `.env.Land.Diagnostics`                       | Dev with debug tracing          |
| Production                | `.env.Land.Production`                                      | Release build                   |
| Production + Bundled      | `.env.Land.Production` + `.env.Land.Production.Bundled`     | Release with bundled workbench  |
| Production + Extensions   | `.env.Land.Production` + `.env.Land.Production.Extensions`  | Production with extension skip  |
| Production + Node         | `.env.Land.Production` + `.env.Land.Production.Node`        | Production with specific Node   |
| Production + PostHog      | `.env.Land.Production` + `.env.Land.Production.PostHog`     | Production with telemetry       |
| Production + Diagnostics  | `.env.Land.Production` + `.env.Land.Production.Diagnostics` | Production with trace/record    |

---

## Profile System 📋

### Available Build Profiles 📦

| Profile String            | Workbench          | Feature Coverage                       | Output Type              |
| ------------------------- | ------------------ | -------------------------------------- | ------------------------ |
| `debug`                   | `Browser`          | 70-80%                                 | Dev binary               |
| `debug-mountain`          | `Mountain`         | 80-90%                                 | Dev binary (recommended) |
| `debug-electron`          | `Electron`         | 95%+                                   | Dev binary               |
| `debug-electron-rest`     | `Electron` + `OXC` | 95%+ + fastest TS                      | Dev binary               |
| `debug-electron-minimal`  | `Electron`         | No built-in extensions                 | Dev binary               |
| `debug-mountain-only`     | `Mountain`         | No `Cocoon` subprocess                 | Dev binary               |
| `debug-cocoon-headless`   | None               | `Mountain` + `Cocoon`, `Wind` disabled | Dev binary               |
| `debug-kernel`            | None               | Pure `Mountain`, no built-ins          | Dev binary               |
| `debug-electron-compiled` | `Electron`         | Single-binary embedded resources       | Dev binary               |
| `debug-mountain-compiled` | `Mountain`         | Single-binary embedded resources       | Dev binary               |
| `debug-electron-bundled`  | `Electron`         | `Vite`/`Astro` compiled workbench      | Dev binary               |
| `debug-browser-bundled`   | `Browser`          | `Vite`/`Astro` compiled workbench      | Dev binary               |
| `debug-sessions-bundled`  | `Sessions`         | `Vite`/`Astro` compiled workbench      | Dev binary               |
| `debug-workbench-bundled` | `Workbench`        | `Vite`/`Astro` compiled workbench      | Dev binary               |
| `debug-bundled-all`       | All four           | Single Rollup pass                     | Dev binary               |
| `production`              | `Electron`         | Optimized release                      | Prod binary              |
| `release`                 | `Electron`         | Release without bundled assets         | Prod binary              |
| `web-browser`             | `Browser`          | Web browser release                    | Prod binary              |

The canonical route record (`Mountain/Configuration/Source/Route.rs`, mirrored
by Vine `Route::PROFILES` and Cocoon `ProfilePresets`) defines **37 build
profiles** (35 Vine profiles plus Mountain's `oxc-bundle` and `swc-bundle`)
mapped onto **18 canonical Mountain route presets** (`PRESETS`). The table above
lists the commonly used subset; `Maintain Build --help` prints the full list.
`web-browser` is the browser deployment without Tauri; `release-*` variants
cover embedded, IPC and minimal release shapes.

### Program Launch Options 💻

The build script supports additional runtime flags:

| Flag               | Effect                                                   |
| ------------------ | -------------------------------------------------------- |
| `--flavor <name>`  | Select launch flavor: `RustOnly`, `NodeFirst`, or `Full` |
| `--profile <name>` | Select build profile (default: `debug`)                  |
| `--help`           | Show profile documentation                               |

Short forms: `-p` for `--profile`, `-f` for `--flavor`, `-h` for `--help`.

---

## Env Propagation to Each Element 📡

Each Element reads the resolved environment variables through its own build
system path:

```mermaid
graph LR
    A[.env.Land files] --> B[Maintain Build]
    B --> C[Rust build.rs]
    B --> D[ESBuild define]
    B --> E[Vite define map]
    C --> F[Mountain env! / cfg features]
    D --> G[Cocoon __LandTier_ globals]
    E --> H[Wind import.meta.env]
    F --> I{Tier Banner Agreement}
    G --> I
    H --> I
    I --> J[Runtime tier validation]
```

### Rust Elements (Mountain, Common, Echo, Exchange, Mist, Rest, SideCar, Air, Grove, Vine) 📊

```mermaid
graph TB
    BS[Maintain Build] -->|exports Tier* and Product* env vars| BR[Cargo / build.rs]
    BR --> PG[PropagateTierGating]
    PG --> E1[cargo:rustc-env emission]
    PG --> E2[cargo:rustc-cfg emission]
    PG --> E3[cargo:rerun-if-changed emission]
    E1 --> M[Mountain main.rs]
    E2 --> M
    E3 --> M
    M --> C1[env! compile-time constant]
    M --> C2[cfg conditional compilation]
```

`PropagateTierGating()` emissions and `Mountain/src/main.rs` reads:

| Mechanism                | Exact form                                 | Purpose                 |
| ------------------------ | ------------------------------------------ | ----------------------- |
| `cargo:rustc-env`        | `Tier<Capability>=<Value>`                 | Compile-time env var    |
| `cargo:rustc-cfg`        | `feature="Tier<Capability><Value>"`        | `cfg` gates             |
| `cargo:rerun-if-changed` | `<envfile>`                                | Invalidation            |
| `env!()`                 | `env!("TierFileSystem")`                   | Compile-time constant   |
| `#[cfg(...)]`            | `#[cfg(feature = "TierFileSystemLayer4")]` | Conditional compilation |

### TypeScript Elements (Cocoon) 📊

```mermaid
graph TB
    BS[Maintain Build] -->|serialises Tier* vars into CocoonEsbuildDefine JSON blob| TC[Cocoon TargetConfig.ts]
    TC -->|merges blob into esbuild define map| EB[ESBuild bundle]
    EB -->|__LandTier_FileSystem__ substituted at bundle time| CM[Cocoon CocoonMain.ts]
    CM --> U1[populates globalThis.__LandTiers]
    CM --> U2[falls through to process.env]
    CM --> U3[falls through to hard-coded defaults]
    U1 --> T[Cocoon Tier.ts]
    U2 --> T
    U3 --> T
    T --> S[read by all Cocoon services]
```

Resolved identifiers in `Cocoon`:

| Step                | Identifier                     | Source                     |
| ------------------- | ------------------------------ | -------------------------- |
| Bundle substitution | `__LandTier_FileSystem__`      | `CocoonEsbuildDefine` blob |
| Runtime global      | `globalThis.__LandTiers`       | Substituted identifiers    |
| Fallback 1          | `process.env.Tier<Capability>` | Shell environment          |
| Fallback 2          | Hard-coded defaults            | Built-in values            |

### TypeScript Elements (Sky/Wind) 📊

```mermaid
graph TB
    BS[Maintain Build] -->|exports Tier* and Product* env vars| AC[Sky astro.config.ts]
    AC -->|forwards every Tier* env var to Vite define map| VB[Vite bundle]
    VB -->|import.meta.env.TierFileSystem substituted at build time| WT[Wind Tier.ts]
    WT --> R1[reads import.meta.env]
    WT --> R2[falls through to globalThis.__LandTiers]
    WT --> R3[falls through to hard-coded defaults]
    WT --> R4[emits console.info boot banner]
```

Resolved identifiers in `Wind`:

| Read       | Identifier                         |
| ---------- | ---------------------------------- |
| Primary    | `import.meta.env.Tier<Capability>` |
| Fallback 1 | `globalThis.__LandTiers`           |
| Fallback 2 | Hard-coded defaults                |
| Banner     | `console.info()`                   |

### Cross-Element Agreement 🌐

All three runtime banners must report identical tier values:

| Element    | Banner Mechanism         |
| ---------- | ------------------------ |
| `Mountain` | `Rust` `env!()` banner   |
| `Cocoon`   | `LandFixLog.Info` banner |
| `Wind`     | `console.info` banner    |

A mismatch indicates one build tool read a different env file.

---

## Rust Build Process 🔧

### Workspace Structure 🏗️

The `Rust` elements form a workspace at `Land/Cargo.toml`:

```toml
[workspace]
members = [
	"Element/Common",
	"Element/Echo",
	"Element/Exchange",
	"Element/Maintain",
	"Element/Mountain",
	"Element/Air",
	"Element/Cache",
	"Element/Grove",
	"Element/Mist",
	"Element/Rest",
	"Element/SideCar",
	"Element/Vine",
]
```

### build.rs Tier Propagation 📊

Every `Rust` Element with tier-gated features has a `build.rs` that:

1. Calls `PropagateTierGating()` which scans the resolved env file
2. Emits `cargo:rustc-env=` for every row (defaults + overrides)
3. For non-default values, emits
   `cargo:rustc-cfg=feature="Tier<Capability><Value>"`
4. Calls `IsDeclaredTierFeature()` to validate against `Cargo.toml [features]`
5. Calls `IsDefaultTierValue()` to identify no-op default values
6. Emits `cargo:warning=` for any unrecognized `(Key, Value)` pair

### Feature Gates ⚙️

Non-default tier values activate `Cargo` features:

```toml
[features]
default = []
TierFileSystemLayer4 = []
TierGlobNative = []
```

When `.env.Land` contains `TierFileSystem=Layer4`, the build script passes
`--features TierFileSystemLayer4` to `cargo`. Default values do not activate
features, keeping the baseline compilation lean.

---

## TypeScript Build Process 📦

The `package.json` scripts coordinate the `TypeScript` build:

| Script           | Command                                                |
| ---------------- | ------------------------------------------------------ |
| `Format`         | `Element/Maintain/Target/release/Maintain Format`      |
| `Run`            | `turbo run Run --framework-inference=false`            |
| `prepublishOnly` | `turbo run prepublishOnly --framework-inference=false` |

### ESBuild Compilation (Cocoon, Worker) 📦

`Cocoon` and `Worker` compile through `ESBuild` with:

1. **Env-injected defines** via `CocoonEsbuildDefine` JSON blob
2. **Target configuration** via `TargetConfig.ts` (resolves platform, arch,
   profile)
3. **Output to** `Element/<Name>/Target/` or `Element/<Name>/Compiled/`

### Vite/Astro Compilation (Sky, Wind) 📦

`Sky` and `Wind` compile through `Vite` with `Astro`:

1. **Vite define map** receives every `Tier*` env var as `import.meta.env.Tier*`
2. **Astro pages** are rendered to static HTML + JS bundles
3. **SkyBridge** (~2,039 lines) is compiled as the runtime event bridge
4. **Output to** `Element/Sky/Target/`

---

## Artifact Layout 📁

After a successful build, artifacts are placed in per-Element target
directories:

```mermaid
graph TB
    Root[Land/] --> Element[Element/]
    Element --> Mountain[Mountain/Target/]
    Element --> Cocoon[Cocoon/Compiled/]
    Element --> Rest[Rest/Target/Microsoft/VSCode/]
    Element --> Sky[Sky/Target/]
    Element --> Wind[Wind/Target/]
    Mountain --> Level[debug or release/]
    Level --> Bin[Mountain]
    Level --> App[Mountain.app]
    Level --> Manifest[extensions.manifest.json]
    Sky --> Static[Static/]
    Static --> Bundled[Bundled/]
    Static --> Application[Application/]
```

Complete artifact path map:

| Element    | Artifact path                                              | Contents                         |
| ---------- | ---------------------------------------------------------- | -------------------------------- |
| `Mountain` | `Element/Mountain/Target/<level>/Mountain`                 | Native binary                    |
| `Mountain` | `Element/Mountain/Target/<level>/Mountain.app`             | `.app` bundle                    |
| `Mountain` | `Element/Mountain/Target/<level>/extensions.manifest.json` | Pre-baked extension list         |
| `Air`      | `Element/Air/Target/`                                      | `Air` build output               |
| `Cocoon`   | `Element/Cocoon/Compiled/cocoon-bootstrap.js`              | Extension host bundle            |
| `Cocoon`   | `Element/Cocoon/Compiled/bundles/`                         | Extension bundles                |
| `Rest`     | `Element/Rest/Target/Microsoft/VSCode/`                    | Compiled VS Code tree            |
| `Sky`      | `Element/Sky/Target/Static/Bundled/Electron/`              | Bundled workbench for `Electron` |
| `Sky`      | `Element/Sky/Target/Static/Bundled/Browser/`               | Bundled workbench for `Browser`  |
| `Sky`      | `Element/Sky/Target/Static/Application/`                   | Workbench assets                 |
| `Wind`     | `Element/Wind/Target/Function/Install/`                    | Install function                 |

Notable artifacts:

| Path                                                       | Description                                                 |
| ---------------------------------------------------------- | ----------------------------------------------------------- |
| `Element/Mountain/Target/<level>/Mountain`                 | Native binary                                               |
| `Element/Mountain/Target/<level>/bundle/macos/*.app`       | Signed `.app` bundle                                        |
| `Element/Mountain/Target/<level>/extensions.manifest.json` | Pre-baked extension list (~50 ms load vs 1200 ms live scan) |
| `Element/Sky/Target/Static/Application/`                   | VS Code workbench assets                                    |
| `Element/Sky/Target/Static/Bundled/Electron/`              | Vite-bundled workbench (bundled profiles only)              |
| `Element/Cocoon/Compiled/cocoon-bootstrap.js`              | Extension host bundle                                       |

---

## Rest Transform Pipeline 🔧

`Rest` is the only path. `Output`'s `Source/prepublishOnly.sh` is a driver:

```sh
export Product="${Product:-Server}"
exec "$RestBinary" server
```

### The one path (`Rest`/`OXC`)

1. **Input:** `Dependency/Microsoft/Dependency/Editor/src` - **source**, not a
   pre-compiled `out/`
2. **Processing:** `Rest` compiles with `OXC` and applies the product's
   transforms as Rust mutations (`Inject`, `Patch`, `Replace`, `Rewrite`,
   `Strip`, `Expose`), selected per `Product`
3. **Output:** `Element/Rest/Target/Microsoft/VSCode` - `out/`, `extensions/`,
   `extensions.manifest.json`, `product.json`, `package.json`,
   `resources/server`, `codicon.ttf`, `serve.js`

There is no `--compiler` flag and no second compiler. The `ESBuild` path this
section used to describe - module remapping, `require()` interceptors, source
maps, polyfill injection, `InjectShimHook` - was removed with the pipeline that
ran it; the shim hook is now `Rest`'s `Expose`.

---

## Worker Build Process 🗂️

The `Worker` element compiles independently through `ESBuild` with no runtime
dependencies:

1. **Input:** `Element/Worker/Source/`
2. **ESBuild** produces:
    - Service worker script (caching strategy, offline handler)
    - CSS module interceptor (intercepts `import 'styles.css'` in JS and loads
      as `<link>`)
3. **Output:** `Element/Worker/Target/`
4. **Consumed by:** `Sky` at build time (bundled into UI as
   `<script type="module">`)

The `Worker` has zero runtime dependencies (`"dependencies": {}` in its
`package.json`). All functionality is implemented with standard `ServiceWorker`
and `Cache` APIs.

---

## SideCar Binary Management 📦

The `SideCar` element manages vendored `Node.js` runtime binaries:

1. **Binary resolution:** `Maintain Build` reads `NODE_VERSION` (exported by the
   release profile, pinned at `22`); the platform is derived from the target
   triple
2. **Download:** `SideCar`'s tool fetches the exact binary from official sources
3. **Caching:** Binaries cached by version + platform key in
   `SideCar/Cache.json`
4. **Git LFS:** Large binaries stored via `Git LFS` for version-controlled
   distribution
5. **Consumption:** `Mountain`'s build process copies the resolved binary into
   the app bundle

Target triples supported:

- `aarch64-apple-darwin` (Apple Silicon `macOS`)
- `x86_64-apple-darwin` (Intel `macOS`)
- `aarch64-unknown-linux-gnu` (ARM64 `Linux`)
- `x86_64-unknown-linux-gnu` (x86_64 `Linux`)
- `aarch64-pc-windows-msvc` (ARM64 `Windows`)
- `x86_64-pc-windows-msvc` (x86_64 `Windows`)

---

## Related Documentation 📋

- [Architecture](Architecture.md) - System architecture overview
- [EditorCore](EditorCore.md) - Editor workbench adaptation
- [Polyfills](Polyfills.md) - Compatibility shims
- [RustInfrastructure](RustInfrastructure.md) - `Rust` backend components
- [InterComponentProtocol](InterComponentProtocol.md) - `gRPC` protocol
  specification
- [Building](Building.md) - Build instructions and prerequisites
- [BuildMatrix](BuildMatrix.md) - Full build variant matrix
- [EnvironmentVariables](EnvironmentVariables.md) - Complete env var reference
- [Workflow/TierGatedImplementationSelection](Workflow/TierGatedImplementationSelection.md)

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)
