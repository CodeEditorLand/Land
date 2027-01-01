# Build Pipeline

The complete build pipeline for the [**Land**][Land] 🏞️ code editor, from
environment variable resolution through binary artifact production. The pipeline
is a multi-stage, multi-language process that coordinates `Rust`, `TypeScript`,
and static asset compilation across the 17 Elements.

[`Land`][Land] 🏞️ is a 17-Element repository: [`Air`][Air] 🪁,
[`Cache`][Cache] 📦, [`Cocoon`][Cocoon] 🦋, [`Common`][Common] 🧑🏻‍🏭,
[`Echo`][Echo] 📣, [`Exchange`][Exchange] 🔁, [`Grove`][Grove] 🌳,
[`Maintain`][Maintain] 💪🏻, [`Mist`][Mist] 🌫️, [`Mountain`][Mountain] ⛰️,
[`Rest`][Rest] ⛱️, [`SideCar`][SideCar] 🚃, [`Sky`][Sky] 🌌, [`Vine`][Vine] 🌿,
[`Water`][Water] 💧, [`Wind`][Wind] 🍃, and [`Worker`][Worker] 🍩. There is no
`Output` Element: [`Rest`][Rest] ⛱️ owns the compiled VS Code tree.
[`Cocoon`][Cocoon] 🦋 is the default single-process `Node.js` host of the
vanilla VS Code `extensionHostProcess.js`; [`Grove`][Grove] 🌳 is the
`Rust`/`WASM` extension host; [`Water`][Water] 💧 is a retired research archive
excluded from the root Cargo workspace; [`Wind`][Wind] 🍃 is the
`Electron`→`Tauri` compatibility layer; [`Maintain`][Maintain] 💪🏻 owns
generation: `Codegen Protocol`, `Codegen Surface` and
`Codegen LanguageFeatureSurface` emit
`Element/Mountain/Configuration/Generated/Surface/` and
`Element/Vine/Configuration/Generated/`; `Codegen Reverse` and
`Codegen MainThreadProtocol` emit `Element/Cocoon/Source/Protocol/Generated/`.
Telemetry is `OTLP`-only and development opt-in. [`Vine`][Vine] 🌿 gRPC is
loopback + token + optional TLS. Builds are single-Variant:
`Maintain Build --Variant <name>` or `Maintain Build --Profile <name>`.

> [!NOTE]
>
> **The code is the authority; this document is a description of it.** Where
> this document and the source disagree, the source is right and this file is a
> bug.

---

## Table of Contents 📖

1. [Pipeline Overview](#pipeline-overview)
2. [Environment Variable System](#environment-variable-system)
3. [Profile System](#profile-system)
4. [Env Propagation to Each Element](#env-propagation-to-each-element)
5. [Rust Build Process](#rust-build-process)
6. [TypeScript Build Process](#typescript-build-process)
7. [Artifact Layout](#artifact-layout)
8. [Rest Transform Pipeline](#rest-transform-pipeline)
9. [Worker Build Process](#worker-build-process)
10. [SideCar Binary Management](#sidecar-binary-management)
11. [Related Documentation](#related-documentation)

---

## Pipeline Overview 📋

The [**Land**][Land] 🏞️ build has six stages, all driven by `Maintain Build`:

1. **VS Code platform compile** - `Rest Server` compiles the vendored
   `TypeScript` from `Dependency/Microsoft/Dependency/Editor/src` with `OXC`. No
   `npm install`, no pre-compiled `out/`.
2. **TypeScript build** - [`Wind`][Wind] 🍃 (`Rest Compile` + `tsc`),
   [`Cocoon`][Cocoon] 🦋 (`Rest Compile` + `Rest Bundle`), [`Worker`][Worker] 🍩
   (`Rest Compile`), and [`Sky`][Sky] 🌌 (`Maintain Pages`, which runs `Astro` +
   `Vite`).
3. **Extension manifest** - derived by `Rest Server` from the extensions it
   placed in the tree. `Extension::Manifest` runs inside the same `Rest Server`
   verb as the compile.
4. **Rust build** - `cargo build -p Mountain`, invoked through the Tauri build.
5. **Tauri bundle** - `pnpm tauri build` (or the profile's configured build
   command).
6. **Distribution** - `Maintain Script Sign`, `Maintain Script Notarize` and
   `Maintain Script Updater` run on the host that owns the signing material.
   `Maintain Build` does not call them automatically (see
   [`Building.md`][BuildingSigningDoc]).

GitHub releases are not a build stage. Each generated profile has one durable
release channel: the release tag is the exact profile name and the title is
`Land - <profile>`. Releases are published with zero assets, and built binaries
and application assets are attached later to the same release; see
[`ReleaseChannels.md`][ReleaseChannelsDoc].

```mermaid
sequenceDiagram
    participant Env as .env.Land files
    participant BS as Maintain Build
    participant TS as TypeScript Elements
    participant S1 as Rest Server
    participant S4R as Rust / Tauri
    participant S6 as Script verbs
    participant App as Land Application

    Env->>BS: Resolve .env.Land* across the domain hierarchy
    BS->>TS: Compile Wind (Rest Compile + tsc)
    TS-->>BS: Wind/Target IPC tables
    BS->>S1: Invoke Rest Server (source -> tree)
    S1-->>BS: Element/Rest/Target/Microsoft/VSCode + extensions.manifest.json
    BS->>TS: Compile Cocoon (Rest Compile + Rest Bundle)
    BS->>TS: Maintain Pages (Astro build of Sky)
    BS->>S4R: Maintain Build child command (pnpm tauri build)
    S1-->>S4R: Compiled platform code
    TS-->>App: Frontend bundles (Sky, Wind, Cocoon)
    S4R->>App: Native backend (Mountain, Echo, Mist, ...)
    BS->>S6: Separate Script Sign / Notarize / Updater per host
    S6->>App: Correctly-entitled bundle and updater manifest
```

### Stage 1: VS Code Platform Compilation 📦

The VS Code source is vendored as a `Git` submodule at
`Dependency/Microsoft/Dependency/Editor`. Stage 1 produces the compiled
JavaScript platform code that [`Cocoon`][Cocoon] 🦋 and [`Sky`][Sky] 🌌 consume:

> [!IMPORTANT]
>
> The vendored editor is read as **source**. [`Rest`][Rest] ⛱️ compiles
> `Dependency/Microsoft/Dependency/Editor/src` with `OXC` in one process, so
> there is no `npm install`, no `npm run compile`, and no dependency on a
> pre-compiled `out/`. Node 24 is needed only by the `TypeScript` Elements in
> stage 2, not by the platform compile.

```sh
# The submodule must be present and pinned; it is not built here.
cd Dependency/Microsoft/Dependency/Editor
git fetch --all
git reset --hard Parent/main
git clean -dfx
```

`Rest Server` walks that `src` tree, compiles the TypeScript, carries the
non-TypeScript half from the same `src`, and places the result at
`Element/Rest/Target/Microsoft/VSCode`. [`Cocoon`][Cocoon] 🦋 and
[`Sky`][Sky] 🌌 consume that tree.

`Rest Server` runs the extension phases as part of the same verb:
`Extension::Packages` places the runtime packages the extensions import,
`Extension::Manifest` derives `extensions.manifest.json` from the extensions now
in the tree, and `Extension::Compile` compiles each extension's `src` from the
placed tree. There is no separate `compile-extensions-build` step.

### Stage 2: Land Application Assembly 📦

Stage 2 compiles the native `Rust` backend and bundles the `TypeScript` frontend
into a runnable `Tauri` application:

```sh
cd Land
Maintain Build --Profile debug-electron-bundled
```

The build driver invokes, in sequence:

1. **TypeScript build** (`pnpm prepublishOnly`) - [`Wind`][Wind] 🍃,
   [`Cocoon`][Cocoon] 🦋, [`Worker`][Worker] 🍩, [`Sky`][Sky] 🌌
    - [`Wind`][Wind] 🍃's `Element/Wind/Source/prepublishOnly.sh` runs
      `Rest Compile` for the configuration and source trees, then
      `tsc -p tsconfig.json`
    - [`Cocoon`][Cocoon] 🦋's `Element/Cocoon/Source/prepublishOnly.sh` runs
      `Rest Compile` and `Rest Bundle` for the extension host
    - [`Worker`][Worker] 🍩's `Element/Worker/Source/prepublishOnly.sh` runs
      `Rest Compile` for the service worker
    - [`Sky`][Sky] 🌌's `Element/Sky/Source/prepublishOnly.sh` runs
      `Maintain Pages --Variant <name>`, which builds the `Astro` pages
2. **Rust workspace compilation** via `cargo build -p Mountain`
3. **[`Sky`][Sky] 🌌 pages and embedded frontend** - `Maintain Build` runs the
   [`Sky`][Sky] 🌌 `prepublishOnly` task and materializes
   `Element/Mountain/Target/frontend` from `Element/Sky/Target` and the
   [`Rest`][Rest] ⛱️ tree before Tauri validates `frontendDist`
4. **Tauri bundling** for the final `.app` / `.msi` / `.deb` bundle
5. **Distribution** (separate `Maintain Script` operations):
    - `Maintain Script Sign`:
        - Strips macOS quarantine bits with `xattr -cr`
        - Re-signs with `codesign --force --deep --sign -`
        - Applies `Entitlements.plist` (hardened runtime + JIT + file-picker
          TCC)
        - Reads `BundleLevel`, `CopyToDesktop`, and `MountainDir`
        - On Windows signs the installer with `signtool`; on Linux detach-signs
          the package with `gpg` (see [`Building.md`][BuildingSigningDoc])
        - Invoked by hand after `Maintain Build`:
            ```sh
            BundleLevel=debug Element/Maintain/Target/release/Maintain Script Sign
            ```
    - `Maintain Script Notarize` runs `xcrun notarytool submit --wait` and
      `xcrun stapler staple` on macOS using `binary.notarize.macos`
    - `Maintain Script Updater` signs artefacts with `pnpm tauri signer sign`
      and writes `bundle/updater/latest.json` using `binary.updater`
    - Set `LAND_UPDATER_BASE_URL` for the manifest links and
      `LAND_UPDATER_PUBLISH_DIR` to stage a publish directory; remote upload is
      not performed by `Maintain`, and the repository checks in no
      release-upload workflow. Attach the staged files to the existing release
      channel for the built profile; see
      [`ReleaseChannels.md`][ReleaseChannelsDoc]
    - Each generated profile has one durable GitHub release, tagged with the
      exact profile name and titled `Land - <profile>`; built binaries and
      application assets are attached to that release later. Releases are
      published with zero assets and are not renamed per date or version

---

## Environment Variable System ⚙️

[**Land**][Land] 🏞️ uses a multi-file `.env` system. The checked-in files are
the `.Sample` defaults plus the four flavor overlays (`.env.Land.RustOnly`,
`.env.Land.NodeFirst`, `.env.Land.Full`, `.env.Land.Reactor`); local overrides
are gitignored copies (`.env.Land`, `.env.Land.Node`, `.env.Land.Telemetry`,
...).

### File Discovery ⚙️

The resolver
(`Substrate/Compositional/Source/Environment/Resolve/Resolve_Files.rs`) merges
files in this order:

1. `.env.Land`, falling back to `.env.Land.Sample` when the local file is absent
2. `.env.Land.Production` when the run is a production build
3. For each domain in order - `.Node`, `.Extensions`, `.Telemetry`,
   `.Diagnostics`, `.Bundled`, `.Shim`:
    - `.env.Land<Domain>`, falling back to `.env.Land<Domain>.Sample`
    - `.env.Land.Production<Domain>` when the run is a production build
4. Accepted caller variables: `Tier*`, `Product*`, `Network*`, and the keys in
   `Common::Environment::Keys::Caller`

A production build is one where `NODE_ENV=production` or `Profile` contains
`release` (or `Release`). The parser is strict: a malformed line or a
`$`/backtick outside single quotes is refused with `file:line`. Files are not
shell-sourced, so there is no expansion.

### File Hierarchy by Domain ⚙️

| Domain      | Suffix         | Dev File                                                                           | Sample File                    | Production File                    |
| ----------- | -------------- | ---------------------------------------------------------------------------------- | ------------------------------ | ---------------------------------- |
| Core        | (none)         | `.env.Land`                                                                        | `.env.Land.Sample`             | `.env.Land.Production`             |
| Node        | `.Node`        | `.env.Land.Node`                                                                   | `.env.Land.Node.Sample`        | `.env.Land.Production.Node`        |
| Extensions  | `.Extensions`  | `.env.Land.Extensions`                                                             | `.env.Land.Extensions.Sample`  | `.env.Land.Production.Extensions`  |
| Telemetry   | `.Telemetry`   | `.env.Land.Telemetry`                                                              | `.env.Land.Telemetry.Sample`   | `.env.Land.Production.Telemetry`   |
| Diagnostics | `.Diagnostics` | `.env.Land.Diagnostics`                                                            | `.env.Land.Diagnostics.Sample` | `.env.Land.Production.Diagnostics` |
| Bundled     | `.Bundled`     | `.env.Land.Bundled`                                                                | `.env.Land.Bundled.Sample`     | `.env.Land.Production.Bundled`     |
| Shim        | `.Shim`        | `.env.Land.Shim`                                                                   | `.env.Land.Shim.Sample`        | `.env.Land.Production.Shim`        |
| Flavors     | (flavor name)  | `.env.Land.RustOnly`, `.env.Land.NodeFirst`, `.env.Land.Full`, `.env.Land.Reactor` | -                              | -                                  |

Production files have no `.Sample` fallback: copy the matching
`.env.Land.Production*.Sample` template to the production name to activate the
overlay. The dev domain files fall back to their `.Sample` counterparts.

### Profile-to-File Mapping ⚙️

Every build loads the Core file and all six domain overlays. A production or
release profile additionally loads the production root and each domain's
production sibling. Flavor overlays are selected by `--Variant` / `--Flavor`:

| Selection                                                                 | Files loaded                                                                                                                                                                        |
| ------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Any profile                                                               | `.env.Land` (or `.Sample`), `.env.Land.Node`, `.env.Land.Extensions`, `.env.Land.Telemetry`, `.env.Land.Diagnostics`, `.env.Land.Bundled`, `.env.Land.Shim` (each or its `.Sample`) |
| Production / release profile or `NODE_ENV=production`                     | Adds `.env.Land.Production` and the `.env.Land.Production.<Domain>` siblings                                                                                                        |
| `--Flavor RustOnly` / `NodeFirst` / `Full`                                | Adds `.env.Land.RustOnly`, `.env.Land.NodeFirst`, or `.env.Land.Full`                                                                                                               |
| `--Flavor Bundled` or a `Bundled/*` shell variant                         | Adds `.env.Land.Bundled`                                                                                                                                                            |
| `--Flavor Reactor`                                                        | Adds `.env.Land.Reactor` (`CargoFeatures=ReactorBackend`) for explicit flavor composition; generated profiles already adopt it and resolve the `reactor` icon                       |
| Generated `-reactor` profiles / `Maintain Build --Profile <name>-reactor` | Separate variation of every base profile; `[env]` carries `CargoFeatures=ReactorBackend,...` and `IconVariant=reactor`, and aliases prepend `ReactorBackend` in `--features`        |
| `--Variant <shell>`                                                       | Resolves the shell's workbench entry and tier set; `RustOnly`/`NodeFirst`/`Full`/`Bundled`/`Reactor` may be passed as a flavor expression                                           |

---

## Profile System 📋

### Available Build Profiles 📦

Route profiles and presets have one canonical owner:
`Element/Common/Configuration/Source/Domain/Route/Routes.rs`
(`Common::Domain::Route::Routes`: `Const` descriptors, `Named_Rows`,
`Extra_Presets`, `Axes`, `PolicyKind`, `Find`/`Find_Named`/`Policy_Of`/
`Shape_Of`/`Preset_Shape`/`All_Presets`/`Rows`/`Representative_Of`/`Validate`)
and `Profiles.rs` (`Common::Domain::Route::Profiles::Const`, 48 rows).
`Element/Vine/Configuration/Source/Route/Table/Routes.rs` is a derived const-fn
view (no hand table), and the generated Build Manual lists every profile and
preset count. The preset fixes the route dimensions:

| Preset                | Shell      | Workbench       | ExtensionHost | Transport         | Compile                      |
| --------------------- | ---------- | --------------- | ------------- | ----------------- | ---------------------------- |
| `Bundled`             | `Tauri`    | `Bundled`       | `CocoonNode`  | `TauriIPC`        | `Static,ExtensionHost`       |
| `BundledVinegRPCWeb`  | `Tauri`    | `Bundled`       | `CocoonNode`  | `VinegRPCWeb`     | `Static,ExtensionHost`       |
| `Electron`            | `Electron` | `Desktop`       | `ServerNode`  | `ElectronIPC`     | `Desktop`                    |
| `Embedded`            | `Tauri`    | `Embedded`      | `CocoonNode`  | `TauriIPC`        | `Static,ExtensionHost`       |
| [`Grove`][Grove] 🌳   | `Tauri`    | `Static`        | `GroveWASM`   | `TauriIPC`        | `Static,ExtensionHost`       |
| `GroveWeb`            | `Browser`  | `Bundled`       | `GroveWASM`   | `WebSocketDirect` | `Static,ExtensionHost`       |
| `Headless`            | `Node`     | `None`          | `CocoonNode`  | `WebSocketDirect` | `ExtensionHost`              |
| `HeadlessWorker`      | `Node`     | `None`          | `WebWorker`   | `WebSocketDirect` | `Static,ExtensionHostWorker` |
| `IPC`                 | `Tauri`    | `Bundled`       | `CocoonNode`  | `TauriChannel`    | `IPC`                        |
| `Minimal`             | `Tauri`    | `Embedded`      | `None`        | `TauriIPC`        | `Static`                     |
| `Remote`              | `Tauri`    | `RemoteWeb`     | `ServerNode`  | `ServerWS`        | `Static`                     |
| `Server`              | `Tauri`    | `Server`        | `ServerNode`  | `ServerWS`        | `Server`                     |
| `ServerBrowser`       | `Browser`  | `Server`        | `ServerNode`  | `ServerWS`        | `Server`                     |
| `ServerNode`          | `Node`     | `Server`        | `ServerNode`  | `ServerWS`        | `Server`                     |
| `Sidecar`             | `Tauri`    | `Static`        | `CocoonNode`  | `TauriIPC`        | `Static,ExtensionHost`       |
| [`Sky`][Sky] 🌌       | `Tauri`    | [`Sky`][Sky]    | `CocoonNode`  | `TauriIPC`        | `Static,ExtensionHost`       |
| `SkyVinegRPCWeb`      | `Tauri`    | [`Sky`][Sky] 🌌 | `CocoonNode`  | `VinegRPCWeb`     | `Static,ExtensionHost`       |
| `Static`              | `Tauri`    | `Static`        | `None`        | `TauriIPC`        | `Static`                     |
| `VinegRPC`            | `Tauri`    | `Static`        | `CocoonNode`  | `VinegRPC`        | `Static,ExtensionHost`       |
| `VinegRPCWeb`         | `Tauri`    | `Static`        | `CocoonNode`  | `VinegRPCWeb`     | `Static,ExtensionHost`       |
| [`Worker`][Worker] 🍩 | `Tauri`    | `Static`        | `WebWorker`   | `TauriIPC`        | `Static,ExtensionHostWorker` |
| `WorkerBrowser`       | `Browser`  | `Bundled`       | `WebWorker`   | `WebSocketDirect` | `Static,ExtensionHostWorker` |
| `WorkerVinegRPCWeb`   | `Tauri`    | `Static`        | `WebWorker`   | `VinegRPCWeb`     | `Static,ExtensionHostWorker` |

The profiles mapped onto these presets are:

| Profile                   | Preset                |
| ------------------------- | --------------------- |
| `bundler-preparation`     | `Bundled`             |
| `debug`                   | `Sidecar`             |
| `debug-bundled`           | `Bundled`             |
| `debug-bundled-all`       | `Bundled`             |
| `debug-browser-bundled`   | `WorkerBrowser`       |
| `debug-electron`          | `Electron`            |
| `debug-electron-bundled`  | `Electron`            |
| `debug-embedded`          | `Embedded`            |
| `debug-grove`             | `Grove`               |
| `debug-grove-web`         | `GroveWeb`            |
| `debug-headless`          | `Headless`            |
| `debug-ipc`               | `IPC`                 |
| `debug-minimal`           | `Minimal`             |
| `debug-mountain`          | `Sidecar`             |
| `debug-remote`            | `Remote`              |
| `debug-server`            | `Server`              |
| `debug-server-node`       | `ServerNode`          |
| `debug-sessions-bundled`  | `Bundled`             |
| `debug-sidecar`           | `Sidecar`             |
| `debug-sky`               | [`Sky`][Sky] 🌌       |
| `debug-static`            | `Static`              |
| `debug-vine-grpc`         | `VinegRPC`            |
| `debug-vine-grpc-web`     | `VinegRPCWeb`         |
| `debug-workbench-bundled` | `Bundled`             |
| `debug-worker`            | [`Worker`][Worker] 🍩 |
| `oxc-bundle`              | `Bundled`             |
| `production`              | `Sidecar`             |
| `production-bundled`      | `Bundled`             |
| `production-embedded`     | `Embedded`            |
| `production-grove`        | `Grove`               |
| `production-grove-web`    | `GroveWeb`            |
| `production-headless`     | `Headless`            |
| `production-ipc`          | `IPC`                 |
| `production-minimal`      | `Minimal`             |
| `production-remote`       | `Remote`              |
| `production-server`       | `Server`              |
| `production-server-node`  | `ServerNode`          |
| `production-sidecar`      | `Sidecar`             |
| `production-sky`          | [`Sky`][Sky] 🌌       |
| `production-worker`       | [`Worker`][Worker] 🍩 |
| `release`                 | `Sidecar`             |
| `release-embedded`        | `Embedded`            |
| `release-ipc`             | `IPC`                 |
| `release-minimal`         | `Minimal`             |
| `release-server`          | `Server`              |
| `release-sidecar`         | `Sidecar`             |
| `swc-bundle`              | `Bundled`             |
| `web-browser`             | `ServerBrowser`       |

The table lists all 48 base profiles; each also has a `-reactor` variation, for
96 generated profiles. Every generated profile has one GitHub release channel
with the exact profile name as its tag; see
[`ReleaseChannels.md`][ReleaseChannelsDoc].

`Maintain Build --help` and `Maintain Build --Profile <name> --DryRun` print the
resolved profile and route. `debug-electron-bundled`, `debug-headless`,
`production-embedded` and the other route profiles resolve to a preset; they are
not shell variants.

### Program Launch Options 💻

The build command supports these arguments:

| Flag                   | Effect                                                                                                                                  |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| `--Variant <name>`     | Build one shell variant by name, or a flavor expression (`RustOnly`, `NodeFirst`, `Full`, `Bundled`, `Reactor`, joined by `+`)          |
| `--Flavor <name>`      | Select flavor overlays (`RustOnly`, `NodeFirst`, `Full`, `Bundled`, `Reactor`), joined by `+`                                           |
| `--Profile <name>`     | Select a build profile; 48 route profiles plus 48 `-reactor` variations map onto 25 route presets (23 named + 2 extra: Legacy, Offline) |
| `--Workbench <name>`   | Override the workbench type                                                                                                             |
| `--NodeVersion <ver>`  | Override the `Node.js` version                                                                                                          |
| `--Environment <name>` | Override the `Node.js` environment                                                                                                      |
| `--Dependency <name>`  | Override the dependency source                                                                                                          |
| `--Env KEY=VALUE`      | Override an environment variable; repeatable                                                                                            |
| `--Config <path>`      | Configuration file (default `.vscode/land-config.json`)                                                                                 |
| `--DryRun`             | Print the resolved configuration and build nothing                                                                                      |
| `--Verbose`            | Print every resolved value                                                                                                              |
| `--MergeEnv`           | Merge the shell environment with the profile environment (default `true`)                                                               |
| `--help`               | Show profile and flag documentation                                                                                                     |

Short forms: `-p` for `--Profile`, `-c` for `--Config`, `-w` for `--Workbench`,
`-n` for `--NodeVersion`, `-e` for `--Environment`, `-d` for `--Dependency`,
`-v` for `--Verbose`. Every long flag also has a lowercase alias.

---

## Env Propagation to Each Element 📡

Each Element reads the resolved environment variables through its own build
system path:

```mermaid
graph LR
    A[".env.Land* files"] --> B["Maintain Build"]
    B --> C["Rust build.rs / runtime env"]
    B --> D["Rest Compile / Bundle"]
    B --> E["Sky Astro config"]
    C --> F["Mountain generated tier table + env!"]
    D --> G["Cocoon __LAND_DEFINES__ + CocoonTierDefine"]
    D --> H["Wind import.meta.env + __LAND_DEFINES__"]
    E --> I["Sky ResolveDefines"]
    F --> J["Runtime tier validation"]
    G --> J
    H --> J
    I --> J
```

### Rust Elements ([`Mountain`][Mountain] ⛰️, [`Common`][Common] 🧑🏻‍🏭, [`Echo`][Echo] 📣, [`Exchange`][Exchange] 🔁, [`Mist`][Mist] 🌫️, [`Rest`][Rest] ⛱️, [`SideCar`][SideCar] 🚃, [`Air`][Air] 🪁, [`Grove`][Grove] 🌳, [`Vine`][Vine] 🌿) 📊

```mermaid
graph TB
    BS[Maintain Build] -->|exports Tier* and Product* env vars| BR[Cargo / build.rs]
    BR --> PG[Compositional::Environment::Emit_Tier_Defaults]
    PG --> E1["cargo:rustc-env Tier* defaults"]
    PG --> E2["cargo:rerun-if-changed"]
    E1 --> M[Mountain generated LandFixTier table]
    E2 --> M
    M --> C1["env! compile-time constant"]
    M --> C2["runtime std::env::var override"]
```

`Compositional::Environment::Emit_Tier_Defaults` bakes the `.env.Land*` `Tier*`
defaults into `cargo:rustc-env`. [`Mountain`][Mountain] ⛰️ reads them through
the generated `Element/Mountain/Configuration/Generated/Rest/Environment.rs`
table (`LandFixTier::Resolve`), with the runtime environment winning over the
baked value. `CodegenTier::Output::Tier::CargoFeatures` is empty: no `Tier*`
value activates a `Cargo` feature.

| Mechanism                    | Exact form                           | Purpose                 |
| ---------------------------- | ------------------------------------ | ----------------------- |
| `cargo:rustc-env`            | `Tier<Capability>=<Value>`           | Compile-time env var    |
| `cargo:rustc-env`            | `LAND_BUILD_ROUTE=<preset>`          | Build route             |
| `cargo:rustc-env`            | `LAND_SERVER_ENTRY=<path>`           | Bundled server entry    |
| `cargo:rustc-env`            | `MOUNTAIN_TAURI_CONFIG_HASH=<hash>`  | Tauri config change key |
| `cargo:rerun-if-env-changed` | `LandPreset`                         | Route invalidation      |
| `env!()`                     | `env!("TierFileSystem", "Mountain")` | Compile-time constant   |
| `std::env::var`              | `std::env::var("TierIPC")`           | Runtime override        |

### TypeScript Elements ([`Cocoon`][Cocoon] 🦋) 📊

```mermaid
graph TB
    BS[Maintain Build] -->|serialises Tier* vars into CocoonTierDefine JSON blob| TC[Cocoon Element/Cocoon/Source/Configuration/BundlePlan.ts]
    BS -->|__LAND_DEFINES__| TC
    TC -->|writes DefineFile| EB[Rest Compile / Rest Bundle]
    EB -->|__LAND_DEFINES__ substituted at build time| CM[Cocoon Main.ts]
    CM --> U2[falls through to process.env]
    CM --> U3[falls through to hard-coded defaults]
    U2 --> T
    U3 --> T
```

Resolved identifiers in [`Cocoon`][Cocoon] 🦋:

| Step                | Identifier                                                                    | Source                                                                                                     |
| ------------------- | ----------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| Bundle substitution | `__LAND_DEFINES__`                                                            | `Common::Build::Define::Table`                                                                             |
| Bundle substitution | `CocoonTierDefine`                                                            | `Maintain Script Environment` / build                                                                      |
| Bundle substitution | `__LandTier_<Capability>__`, `__LandProduct_<Key>__`, `__LandNetwork_<Key>__` | `CocoonTierDefine` blob (`Element/Maintain/Configuration/Source/Script/Build/Environment/Render/Token.rs`) |
| Bundle substitution | `__LAND_COCOON_VARIANT__` etc.                                                | `Element/Cocoon/Source/Configuration/BundlePlan.ts`                                                        |
| Runtime             | `process.env.*`                                                               | Process environment (non-baked keys)                                                                       |

### TypeScript Elements (Sky/Wind) 📊

```mermaid
graph TB
    BS[Maintain Build] -->|exports Tier* and Product* env vars| AC[Sky astro.config.ts]
    BS -->|__LAND_DEFINES__| AC
    AC -->|ResolveDefines forwards provider defines to Vite| VB[Astro / Vite bundle]
    VB -->|import.meta.env.* substituted at build time| WT[Wind Element/Wind/Source/Utility/Tier.ts]
    WT --> R1[reads import.meta.env]
    WT --> R2[falls through to globalThis.__LandTiers]
    WT --> R3[falls through to hard-coded defaults]
    WT --> R4[emits console.info boot banner]
```

Resolved identifiers in [`Wind`][Wind] 🍃:

| Read       | Identifier                         |
| ---------- | ---------------------------------- |
| Primary    | `import.meta.env.Tier<Capability>` |
| Fallback 1 | `globalThis.__LandTiers`           |
| Fallback 2 | Hard-coded defaults                |
| Banner     | `console.info()`                   |

### Cross-Element Agreement 🌐

[`Mountain`][Mountain] ⛰️ logs one `[LandFix:Tier] <Key>=<Value>` line per key
at boot (`LandFixTier::LogResolvedTiers`), and [`Wind`][Wind] 🍃 logs its
resolved tier set with `console.info` in `Element/Wind/Source/Utility/Tier.ts`.
A mismatch between those banners indicates one build tool read a different env
file. [`Cocoon`][Cocoon] 🦋 consumes the build-time defines (`CocoonTierDefine`
/ `__LAND_DEFINES__`) rather than emitting a separate tier banner.

| Element                   | Banner Mechanism            |
| ------------------------- | --------------------------- |
| [`Mountain`][Mountain] ⛰️ | `Rust` `LandFixTier` banner |
| [`Wind`][Wind] 🍃         | `console.info` banner       |

---

## Rust Build Process 🔧

### Workspace Structure 🏗️

The `Rust` elements form a workspace at `Cargo.toml`:

```toml
[workspace]
members = [
	"Substrate/Composite",
	"Substrate/Compositional",
	"Substrate/Store",
	# ... other Substrate crates ...
	"Element/Air",
	"Element/Cache",
	"Element/Common",
	"Element/Echo",
	"Element/Exchange",
	"Element/Grove",
	"Element/Maintain",
	"Element/Mist",
	"Element/Mountain",
	"Element/Rest",
	"Element/SideCar",
	"Element/Vine",
]
```

The full member list, including every `Substrate/*` crate and
[`Maintain`][Maintain] 💪🏻's subcrates, is in `Cargo.toml`. The retired
`Element/Water` archive was deleted.

### Build Script Responsibilities 📊

[`Mountain`][Mountain] ⛰️'s build script
(`Element/Mountain/Configuration/Build.rs`) runs the
[`Maintain`][Maintain] 💪🏻-owned [`Mountain`][Mountain] ⛰️ build composition and
then `tauri_build::build()` unless this is a doc build or a Tauri dev run. It:

1. Compiles every `.ts`/`.cts` under `Element/Mountain/Configuration/Source`
   with the `OXC` pipeline into `OUT_DIR` so the crate can `include_str!` the
   emitted JavaScript.
2. Emits `cargo:rustc-env=LAND_BUILD_ROUTE=<preset>` from `LandPreset` (default
   `Sidecar`).
3. Emits `cargo:rustc-env=LAND_SERVER_ENTRY=<path>` from the host record.
4. Emits `cargo:rustc-env=MOUNTAIN_TAURI_CONFIG_HASH=<hash>` so Cargo recompiles
   when the authored `tauri.conf.json` changes. The build script never rewrites
   it: `Maintain.Codegen.Identity` owns its `version` splice from the product
   version, and Rest's fact snapshot digests it as an input.
5. Watches `Element/Mountain/Configuration/Source/VSCodeAPI`,
   `Element/Mountain/Configuration/Source/ExtHostRPC`,
   `Element/Mountain/Configuration/Source/VSCode` and
   `Element/Mountain/Configuration/Generated/Surface/Surfaces.rs`.

[`Vine`][Vine] 🌿's build script (`Element/Vine/Configuration/Build.rs`)
compiles `Element/Vine/Proto/Vine.proto` with `tonic_prost_build` into `OUT_DIR`
and, under `CARGO_FEATURE_PROTOCOL_GENERATED`, compiles
`Element/Vine/Configuration/Generated/Protocol.proto` and derives the
`ExtHostRPC` dispatch. It does not bake port numbers into the stubs.

### Feature Gates ⚙️

Non-default tier values do not activate `Cargo` features. `Tier*` values are
runtime `Tier*` environment constants, with compile-time defaults baked by
`Compositional::Environment::Emit_Tier_Defaults`. The one generated tier mirror
is `Element/Wind/Source/Utility/Tier.ts`, rendered from the capability table in
`Element/Maintain/CodegenTier/Source/Output/Tier/Table/Capabilities.rs`.

---

## TypeScript Build Process 📦

The `package.json` scripts coordinate the `TypeScript` build:

| Script           | Command                                                                       |
| ---------------- | ----------------------------------------------------------------------------- |
| `Format`         | `cargo run -p Maintain -- Format`                                             |
| `Run`            | `turbo run Run --framework-inference=false`                                   |
| `prepublishOnly` | `turbo run prepublishOnly --framework-inference=false`                        |
| `Test`           | `turbo run test --framework-inference=false --filter=@codeeditorland/*`       |
| `TypeCheck`      | `turbo run type-check --framework-inference=false --filter=@codeeditorland/*` |
| `Update`         | `cargo run -p Maintain -- Update`                                             |
| `Watch`          | `cargo run -q -p Maintain -- Watch`                                           |

### [`Rest`][Rest] ⛱️ Compile / Bundle ([`Cocoon`][Cocoon] 🦋, [`Wind`][Wind] 🍃, [`Worker`][Worker] 🍩) 📦

[`Cocoon`][Cocoon] 🦋, [`Wind`][Wind] 🍃 and [`Worker`][Worker] 🍩 compile
through [`Rest`][Rest] ⛱️:

1. **Env-injected defines** via `__LAND_DEFINES__` and, for
   [`Cocoon`][Cocoon] 🦋, `CocoonTierDefine`
2. **Target configuration** via
   `Element/Cocoon/Source/Configuration/BundlePlan.ts` (resolves the variant,
   entry and output paths)
3. **Output to** `Element/<Name>/Target/`

[`Cocoon`][Cocoon] 🦋's `Element/Cocoon/Source/prepublishOnly.sh` accepts
`LAND_COCOON_VARIANT` (`Main` default; `Child`, `Bridge`, `Hooks`, `All`) and
`LAND_COCOON_BUILD` (`Source`, `Bundle`, `Both`). It runs `Rest Compile` for the
configuration and source trees, then `Rest Bundle` for the self-contained
Bootstrap entry:

- `Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js` - full sidecar
  bundle
- `Element/Cocoon/Target/**` - unminified per-file dev tree
- `Element/Cocoon/Target/Bridge/MainContext.js` - generated bridge handlers
- `Element/Cocoon/Target/Hooks/Telemetry.js` - optional telemetry hooks

[`Cocoon`][Cocoon] 🦋 builds with
`Element/Cocoon/Source/Configuration/{Route,Variants,BundlePlan}.ts` (compiled
to `Configuration/BundlePlan.js` and sibling `*.js`), `Rest Compile` (OXC) and
`Rest Bundle` (Rolldown). `Element/Cocoon/Source/Run.sh` is the development
loop, `Element/Cocoon/Source/prepublishOnly.sh` the build entry point, and
`Element/Cocoon/Source/Smoke.mjs` the smoke check. The default hosting path is
single-process (`CocoonInProcess`, no child spawn); the `Child`,
[`Worker`][Worker] 🍩 and `Stdio` hosting/transport variants remain available,
with `LAND_EXTHOST_CHILD=1` selecting the opt-in `CocoonChild` hosting variant.

[`Wind`][Wind] 🍃's `Element/Wind/Source/prepublishOnly.sh` first requires
`Element/Wind/Source/Service/Generated/IPCStat.ts` (produced by
`Maintain Codegen Contract`), then runs `Rest Compile` for
`Element/Wind/Source/Configuration` and `Element/Wind/Source`, then
`tsc -p tsconfig.json` for declarations.

[`Worker`][Worker] 🍩's `Element/Worker/Source/prepublishOnly.sh` runs
`Rest Compile` for `Element/Worker/Source/**`.

### Astro/Vite Compilation ([`Sky`][Sky] 🌌) 📦

[`Sky`][Sky] 🌌 builds through `Maintain Pages --Variant <name>`:

1. **Route resolution** - `Route_Env` maps `--Variant` to `LandRoute` and the
   canonical `Variant`; unknown values are refused before any build work.
2. **Rest/Tree gate** - with a Knowledge store present, `Rest/Tree` readiness is
   polled; without a store, `Element/Rest/Target/Microsoft/VSCode/out/vs` must
   exist.
3. **Astro build** - `astro build` runs into a staging directory
   `Element/Sky/Target.next.<pid>` and is swapped into `Element/Sky/Target` on
   success.
4. **Output** -
   `Element/Sky/Target/Static/Bundled/<Variant>/workbench-[hash].js` for bundled
   workbenches, and `Element/Sky/Target/Static/Application` materialized from
   the [`Rest`][Rest] ⛱️ tree at package time.

`Element/Sky/astro.config.ts` uses `ResolveDefines` from
`Element/Wind/Source/Configuration/Defines.ts`; `Pack` selects bundled workbench
inputs, and `LAND_REST_BUNDLE_MANIFEST` switches [`Sky`][Sky] 🌌 into manifest
mode.

---

## Artifact Layout 📁

After a successful build, artifacts are placed in per-Element target
directories:

```mermaid
graph TB
    Root[Land/] --> Element[Element/]
    Element --> Mountain[Mountain/Target/]
    Element --> Cocoon[Cocoon/Target/]
    Element --> Rest[Rest/Target/Microsoft/VSCode/]
    Element --> Sky[Sky/Target/]
    Element --> Wind[Wind/Target/]
    Element --> Worker[Worker/Target/]
    Mountain --> Level[debug or release/]
    Level --> Bin[Mountain]
    Level --> App[Mountain.app]
    Level --> Manifest[extensions.manifest.json]
    Sky --> Static[Static/]
    Static --> Bundled[Bundled/]
    Static --> Application[Application/]
    Cocoon --> Bootstrap[Bootstrap/Implementation/Cocoon/Main.js]
```

Complete artifact path map:

| Element                   | Artifact path                                                   | Contents                                                                                                                                                   |
| ------------------------- | --------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`Mountain`][Mountain] ⛰️ | `Element/Mountain/Target/<level>/Mountain`                      | Native binary                                                                                                                                              |
| [`Mountain`][Mountain] ⛰️ | `Element/Mountain/Target/<level>/bundle/macos/*.app`            | `.app` bundle                                                                                                                                              |
| [`Mountain`][Mountain] ⛰️ | `Element/Mountain/Target/<level>/extensions.manifest.json`      | Extension manifest placed from the [`Rest`][Rest] ⛱️ tree                                                                                                    |
| [`Air`][Air] 🪁           | `Element/Air/Target/`                                           | [`Air`][Air] build output                                                                                                                                  |
| [`Cocoon`][Cocoon] 🦋     | `Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js` | Extension host bundle                                                                                                                                      |
| [`Cocoon`][Cocoon] 🦋     | `Element/Cocoon/Target/**`                                      | Unminified per-file dev tree                                                                                                                               |
| [`Rest`][Rest] ⛱️         | `Element/Rest/Target/Microsoft/VSCode/`                         | Compiled VS Code tree (`out/`, `extensions/`, `extensions.manifest.json`, `product.json`, `package.json`, `node_modules`, `node_modules.asar`, `serve.js`) |
| [`Sky`][Sky] 🌌           | `Element/Sky/Target/Static/Bundled/<Variant>/`                  | Bundled workbench for `Electron`, `Browser`, `Sessions`, `Workbench`                                                                                       |
| [`Sky`][Sky] 🌌           | `Element/Sky/Target/Static/Application/`                        | Workbench assets                                                                                                                                           |
| [`Wind`][Wind] 🍃         | `Element/Wind/Target/`                                          | Compiled [`Wind`][Wind] modules                                                                                                                            |
| [`Worker`][Worker] 🍩     | `Element/Worker/Target/`                                        | Compiled service worker                                                                                                                                    |

Notable artifacts:

| Path                                                            | Description                                           |
| --------------------------------------------------------------- | ----------------------------------------------------- |
| `Element/Mountain/Target/<level>/Mountain`                      | Native binary                                         |
| `Element/Mountain/Target/<level>/bundle/macos/*.app`            | Signed `.app` bundle                                  |
| `Element/Mountain/Target/<level>/extensions.manifest.json`      | Extension manifest derived from the placed extensions |
| `Element/Sky/Target/Static/Application/`                        | VS Code workbench assets                              |
| `Element/Sky/Target/Static/Bundled/<Variant>/`                  | Vite-bundled workbench (bundled profiles only)        |
| `Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js` | Extension host bundle                                 |
| `Element/Rest/Target/Microsoft/VSCode/out/vs`                   | Compiled VS Code platform code                        |
| `Element/Rest/Target/Microsoft/VSCode/extensions.manifest.json` | Extension manifest placed by `Rest Server`            |

---

## [`Rest`][Rest] ⛱️ Transform Pipeline 🔧

[`Rest`][Rest] ⛱️ is the one compiler and output-transform engine.
`Maintain Build` invokes `Rest Server` through the [`Rest`][Rest] ⛱️ producer; the
Element `prepublishOnly.sh` scripts invoke `Rest Compile` and `Rest Bundle` for
the smaller TypeScript Elements.

### The one path ([`Rest`][Rest] ⛱️/`OXC`)

1. **Input:** `Dependency/Microsoft/Dependency/Editor/src` - **source**, not a
   pre-compiled `out/`
2. **Compile:** [`Rest`][Rest] ⛱️ compiles with `OXC` into the staging tree's
   `out/` and emits type declarations with `tsrs`
3. **Dependencies:** `Server::Dependency` reads the bare packages referenced by
   the compiled tree from the Editor's `package.json` and the AST, filters by
   the product's sides and `Lean`, omits `vsda`, and places the runtime packages
   into `node_modules`
4. **Carry:** non-TypeScript assets are carried from `src` to `out/`
5. **Polyfills:** shell polyfill bundles are derived from
   `Element/Rest/Configuration/Source/Rewrite/Polyfill/*.ts` and
   `Element/Wind/Target/IPC`
6. **Transforms:** `Product` fold rules, `Substitute::Install` providers,
   `Apply::Configured`, stylesheet payloads, `Expose::Accessor`, and the
   `Rewrite::Pass::{Builtin,Search,Telemetry,ExtHostShim,Asset}` passes; source
   maps and map comments for rewritten modules are dropped
7. **Generate and place:** `Generated`, `Artifact::Server`,
   `Extension::Packages`, `Extension::Manifest`, `Extension::Compile`
8. **Swap:** `Staging::Swap` replaces `Element/Rest/Target/Microsoft/VSCode`
   with the staged tree

The output at `Element/Rest/Target/Microsoft/VSCode` contains `out/`,
`extensions/`, `extensions.manifest.json`, `product.json`, `package.json`,
`resources/server`, `codicon.ttf`, `node_modules`, `node_modules.asar` and
`serve.js`.

There is no `--compiler` flag and no second compiler. `Disable` and
`DisableUIFixes` gate the transform passes: `Disable=true` skips the payloads
and downstream transforms (a vanilla tree), while `DisableUIFixes=true` skips
only the CSS/rendering/compositor transforms and keeps the wire payloads.

---

## Worker Build Process 🗂️

The [`Worker`][Worker] 🍩 element compiles through `Rest Compile` with no
runtime dependencies:

1. **Input:** `Element/Worker/Source/`
2. **[`Rest`][Rest] ⛱️ Compile** produces:
    - Service worker script (caching strategy, offline handler)
    - CSS module interceptor (intercepts `import 'styles.css'` in JS and loads
      as `<link>`)
3. **Output:** `Element/Worker/Target/`
4. **Consumed by:** [`Sky`][Sky] 🌌 at build time (bundled into the UI)

The [`Worker`][Worker] 🍩 has zero runtime dependencies (`"dependencies": {}` in
its `package.json`). All functionality is implemented with standard
`ServiceWorker` and [`Cache`][Cache] 📦 APIs.

---

## [`SideCar`][SideCar] 🚃 Binary Management 📦

The [`SideCar`][SideCar] 🚃 element manages vendored `Node.js` runtime binaries:

1. **Binary resolution:** `Maintain Build` reads `NODE_VERSION` (default `22`
   from `Featureless_Defaults`; `.vscode/land-config.json` profiles pin `22`);
   the platform is derived from the target triple
2. **Download:** [`SideCar`][SideCar] 🚃's `Download` tool (`SideCar Vendor`)
   fetches the exact binary from official sources
3. **Caching:** Binaries are cached by target triple + major key in
   `Element/SideCar/Cache.json`, which records the resolved patch version
4. **Vendoring:** Distributions are stored under
   `Element/SideCar/<target-triple>/NODE/<major>/`
5. **Staging:** `Maintain Build`'s `Stage_Sidecar` copies the selected binary to
   `Element/Mountain/Binary/node-<target-triple>` for Tauri's
   `bundle.externalBin`

Target triples supported:

- `aarch64-apple-darwin` (Apple Silicon `macOS`)
- `x86_64-apple-darwin` (Intel `macOS`)
- `aarch64-unknown-linux-gnu` (ARM64 `Linux`)
- `x86_64-unknown-linux-gnu` (x86_64 `Linux`)
- `x86_64-pc-windows-msvc` (x86_64 `Windows`)

---

## Related Documentation 📋

- [Architecture][ArchitectureDoc] - System architecture overview
- [EditorCore][EditorCoreDoc] - Editor workbench adaptation
- [Polyfills][PolyfillsDoc] - Compatibility shims
- [RustInfrastructure][RustInfrastructureDoc] - `Rust` backend components
- [InterComponentProtocol][InterComponentProtocolDoc] - `gRPC` protocol
  specification
- [Building][BuildingDoc] - Build instructions and prerequisites
- [BuildMatrix][BuildMatrixDoc] - Full build variant matrix
- [ReleaseChannels][ReleaseChannelsDoc] - GitHub release channels, tags and
  asset attachment
- [EnvironmentVariables][EnvironmentVariablesDoc] - Complete env var reference
- [Workflow/TierGatedImplementationSelection][TierGatedImplementationSelectionDoc]

---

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
[ArchitectureDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Architecture.md
[BuildMatrixDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildMatrix.md
[BuildingDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
[BuildingSigningDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md#signing-notarization--updater-distribution
[EditorCoreDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EditorCore.md
[EnvironmentVariablesDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EnvironmentVariables.md
[InterComponentProtocolDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md
[PolyfillsDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Polyfills.md
[ReleaseChannelsDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ReleaseChannels.md
[RustInfrastructureDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[TierGatedImplementationSelectionDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/TierGatedImplementationSelection.md
