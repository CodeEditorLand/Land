# Building Land

Step-by-step instructions for building the [`Land`][Land] 🏞️ code editor from
source. [`Land`][Land] 🏞️ is a 17-Element repository: [`Air`][Air] 🪁,
[`Cache`][Cache] 📦, [`Cocoon`][Cocoon] 🦋, [`Common`][Common] 🧑🏻‍🏭,
[`Echo`][Echo] 📣, [`Exchange`][Exchange] 🔁, [`Grove`][Grove] 🌳,
[`Maintain`][Maintain] 💪🏻, [`Mist`][Mist] 🌫️, [`Mountain`][Mountain] ⛰️,
[`Rest`][Rest] ⛱️, [`SideCar`][SideCar] 🚃, [`Sky`][Sky] 🌌, [`Vine`][Vine] 🌿,
[`Water`][Water] 💧, [`Wind`][Wind] 🍃, and [`Worker`][Worker] 🍩.
[`Water`][Water] 💧 is a retired research archive excluded from the root Cargo
workspace; the remaining 16 active Elements build. [`Rest`][Rest] ⛱️ owns the
compiled VS Code tree; [`Cocoon`][Cocoon] 🦋 is the default single-process
`Node.js` host of the vanilla VS Code `extensionHostProcess.js`;
[`Grove`][Grove] 🌳 is the `Rust`/`WASM` extension host;
[`Maintain`][Maintain] 💪🏻 owns the `Rust` CLI that builds, updates, formats and
maintains the tree and the `Codegen Protocol`, `Codegen Surface`,
`Codegen LanguageFeatureSurface`, `Codegen Reverse` and
`Codegen MainThreadProtocol` generators. Telemetry is `OTLP`-only and
development opt-in; [`Vine`][Vine] 🌿 gRPC is loopback + token + optional TLS.
Builds are single-Variant through `Maintain Build --Variant <name>` or
`--Profile <name>`.

> The generated [`Build Manual`][BuildManualDoc] is the authoritative per-build
> reference. It is rendered from the live route, flavor and icon tables and
> covers all 96 generated build profiles (48 base route profiles plus 48
> `-reactor` variations), 10 shell variants and every flavor icon. Each of the
> 96 profiles has one GitHub release channel; see
> [ReleaseChannels.md][ReleaseChannelsDoc].

This document covers:

- The build flow
- Prerequisites
- Environment configuration
- Element-specific build notes

---

## Table of Contents 📑

1. [Prerequisites](#prerequisites)
2. [Build Overview](#build-overview)
3. [VS Code Source](#vs-code-source)
4. [Building the Application](#building-the-application)
5. [Environment Variables](#environment-variables)
6. [Build Artifacts](#build-artifacts)
7. [Running the Application](#running-the-application)
8. [Element-Specific Build Instructions](#element-specific-build-instructions)
9. [Troubleshooting](#troubleshooting)
10. [Rebuilding & Clean](#rebuilding--clean)
11. [Signing, Notarization & Updater Distribution](#signing-notarization--updater-distribution)
12. [CI/CD & Automation](#cicd--automation)
13. [Related Documentation](#related-documentation)

---

## Prerequisites ⚙️

Before building, ensure you have the following installed:

- `Rust` (the workspace pins a nightly toolchain in `rust-toolchain.toml`; the
  workspace `rust-version` is `1.85`) - [rustup.rs](https://rustup.rs/)
- `Node.js` (v24; the repository root pins `24.22.3` in `.nvmrc` and the
  vendored Editor submodule pins `24.23.0`) - [nodejs.org](https://nodejs.org/)
- `pnpm` (the root `packageManager` pins `pnpm@12.30.1`) - `npm install -g pnpm`
- `Git` (with `LFS` support) - `git lfs install`
- `Protocol Buffer` compiler (optional, only if modifying `.proto` files)

Use `nvm` to install and select the required `Node.js` version:

```sh
nvm install 24
nvm use 24
```

> [!NOTE]
>
> `Node.js` 24 is required to compile the `TypeScript` Elements
> ([`Cocoon`][Cocoon] 🦋, [`Wind`][Wind] 🍃, [`Sky`][Sky] 🌌,
> [`Worker`][Worker] 🍩) and to run the `VS Code` submodule's own tooling. The
> pinned version is tracked in `Dependency/Microsoft/Dependency/Editor/.nvmrc`;
> the repository root pins `24.22.3` in `.nvmrc`.

### Shell Environment ⚙️

The `Dependency/Microsoft/Dependency/Editor` submodule's `npm install` fetches
large platform-specific binaries for its test infrastructure:

- `Electron` (~200 MB) - needed only for running integration tests
- `Playwright` `Chromium` (~300 MB) - needed only for running integration tests

Neither binary is needed for compiling, and the [`Land`][Land] 🏞️ build does not
run `npm install` in the Editor submodule. Without the flags below, that
separate `npm install` stalls indefinitely on the download.

Add to your shell profile (`~/.zshrc`, `~/.bashrc`, or equivalent) and reload:

```sh
# Skip large binary downloads - only needed for e2e tests, not compilation
export ELECTRON_SKIP_BINARY_DOWNLOAD=1
export PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1
```

```sh
source ~/.zshrc # or restart your terminal
```

---

## Build Overview 📋

The [`Land`][Land] 🏞️ build is one `Maintain Build` invocation. Do NOT pull
submodules recursively:

- Each submodule is managed independently on its own branch

`Maintain Build` resolves the requested route, variant, profile and flavor,
then:

1. Compiles [`Wind`][Wind] 🍃 with `Rest Compile` and `tsc` so its IPC tables
   are current.
2. Runs `Rest Server`, which compiles the vendored VS Code `src` tree with `OXC`
   into `Element/Rest/Target/Microsoft/VSCode`.
3. Compiles [`Cocoon`][Cocoon] 🦋 (`Rest Compile` + `Rest Bundle`) when the
   route spawns the extension host.
4. Builds [`Sky`][Sky] 🌌 pages (`Maintain Pages`) and materializes the
   frontend.
5. Builds [`Mountain`][Mountain] ⛰️ (Rust) and packages the `Tauri` application.

```mermaid
graph TB
    DEV["Developer"] --> BS["Maintain Build<br/>--Variant <name> / --Profile <name>"]
    BS --> WIND["Compile Wind<br/>Rest Compile + tsc"]
    WIND --> REST["Rest Server<br/>OXC compile of Dependency/Microsoft/Dependency/Editor/src"]
    REST --> TREE["Element/Rest/Target/Microsoft/VSCode<br/>out/ + extensions/ + manifest"]
    TREE --> COCOON["Compile Cocoon<br/>Rest Compile + Rest Bundle"]
    TREE --> SKY["Build Sky pages<br/>Maintain Pages (Astro)"]
    TREE --> MOUNTAIN["Build Mountain<br/>Rust + Tauri"]
    COCOON --> APP["Land application<br/>Mountain + Wind/Sky + Cocoon"]
    SKY --> APP
    MOUNTAIN --> APP
    APP --> SIGN["Maintain Script Sign / Notarize / Updater<br/>run per host"]
```

---

## VS Code Source 📦

The `VS Code` source is vendored as a `Git` submodule in
`Dependency/Microsoft/Dependency/Editor`. [`Land`][Land] 🏞️ reads it as
**source**: `Rest Server` compiles `Dependency/Microsoft/Dependency/Editor/src`
with `OXC` in one process and places the result at
`Element/Rest/Target/Microsoft/VSCode` (`out/vs/**`, `extensions/`,
`extensions.manifest.json`, `product.json`, `package.json`, runtime
`node_modules`, `node_modules.asar`, `serve.js`). No `npm install`, no
`npm run compile`, and no pre-compiled `out/` are required.

The submodule must be present and pinned:

```sh
cd Dependency/Microsoft/Dependency/Editor

# Reset to the expected upstream commit and clean all built files
git fetch --all
git reset --hard Parent/main
git clean -dfx
```

> [!IMPORTANT]
>
> [`Cocoon`][Cocoon] 🦋 and [`Sky`][Sky] 🌌 consume the tree `Rest Server`
> places, and [`Rest`][Rest] ⛱️ owns that tree. Without it, the application
> cannot locate `vs/workbench/api/node/extensionHostProcess.js` or the workbench
> assets.

> [!NOTE]
>
> The `Dependency/Microsoft/Dependency/Editor` submodule uses `npm`, not `pnpm`.
> Do not substitute `pnpm install` there. The submodule's `package-lock.json`
> and `.npmrc` are `npm`-native.

---

## Building the Application 🚀

Return to the repository root and invoke `Maintain Build`:

```sh
cd Land # back to repository root

# Build the default Mountain shell variant
Maintain Build --Variant Mountain

# Build a named profile (for example the Electron route profile)
Maintain Build --Profile debug-electron-bundled

# Production build
Maintain Build --Profile production
```

### Build Arguments 📦

`Maintain Build` accepts the following arguments. Every long flag also has a
lowercase alias; the PascalCase spelling is canonical.

| Flag                   | Effect                                                                                                                                                                                                                                                                                             |
| ---------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `--Variant <name>`     | Build one shell variant by name (`Browser`, `BrowserProxy`, `Electron`, `Mountain`, `Node`, `Bundled/Browser`, `Bundled/Electron`, `Bundled/Sessions`, `Bundled/Workbench`, `Mountain/WebviewHost`), or a flavor expression (`RustOnly`, `NodeFirst`, `Full`, `Bundled`, `Reactor`, joined by `+`) |
| `--Flavor <name>`      | Select flavor overlays (`RustOnly`, `NodeFirst`, `Full`, `Bundled`, `Reactor`), joined by `+`; mutually exclusive tier overlays are refused                                                                                                                                                        |
| `--Profile <name>`     | Select a build profile; 48 base route profiles and their 48 `-reactor` variations map onto 25 route presets (23 named + 2 extra: Legacy, Offline)                                                                                                                                                  |
| `--Workbench <name>`   | Override the workbench type                                                                                                                                                                                                                                                                        |
| `--NodeVersion <ver>`  | Override the `Node.js` version (`NODE_VERSION`)                                                                                                                                                                                                                                                    |
| `--Environment <name>` | Override the `Node.js` environment                                                                                                                                                                                                                                                                 |
| `--Dependency <name>`  | Override the dependency source                                                                                                                                                                                                                                                                     |
| `--Env KEY=VALUE`      | Override an environment variable; repeatable                                                                                                                                                                                                                                                       |
| `--Config <path>`      | Configuration file (default `.vscode/land-config.json`)                                                                                                                                                                                                                                            |
| `--DryRun`             | Print the resolved configuration and build nothing                                                                                                                                                                                                                                                 |
| `--Verbose`            | Print every resolved value                                                                                                                                                                                                                                                                         |
| `--MergeEnv`           | Merge the shell environment with the profile environment (default `true`)                                                                                                                                                                                                                          |
| `--`                   | Pass the remaining arguments to the build command                                                                                                                                                                                                                                                  |

Short forms: `-p`/`--Profile`, `-c`/`--Config`, `-w`/`--Workbench`,
`-n`/`--NodeVersion`, `-e`/`--Environment`, `-d`/`--Dependency`,
`-v`/`--Verbose`. `Maintain Build --help` prints the profile and flag list.

### Build Profiles 📦

`Maintain Build --Profile <name>` selects one of the route profiles owned by
`Element/Common/Configuration/Source/Domain/Route/Routes.rs`
(`Common::Domain::Route::Routes`: `Const`, `Named_Rows`, `Extra_Presets`,
`Axes`, `PolicyKind`, `Find`/`Find_Named`/`Policy_Of`/`Shape_Of`/`Preset_Shape`/
`All_Presets`/`Rows`/`Representative_Of`/`Validate`) and `Profiles.rs`
(`Common::Domain::Route::Profiles::Const`, 48 rows);
`Element/Vine/Configuration/Source/Route/Table/Routes.rs` is a derived const-fn
view, not a hand table. Each profile names a preset; the preset fixes the
`Shell`, `Workbench`, `ExtensionHost`, `Transport` and `Compile` dimensions.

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

> The table above lists all 48 base profiles; every one has a `-reactor`
> variation, giving the 96 generated profiles. The generated
> [`Build Manual`][BuildManualDoc] lists every profile, preset and configured
> extra from the canonical `Routes`/`Profiles` owners, and
> [ReleaseChannels.md][ReleaseChannelsDoc] describes the release-channel rules.

`debug-electron-bundled`, `debug-headless`, `production-embedded` and the other
route profiles are profiles that resolve to a route preset; they are not the
same thing as `--Variant`, which selects one shell variant. `--Variant` and
`--Flavor` resolve the shell variant and its flavor overlays; `--Profile`
resolves the route and build environment.

Every authored route profile generates two separate builds: the unchanged base
profile and a `-reactor` variation. The variation has its own config, build and
check aliases, and pairing; it prepends `ReactorBackend`, publishes
`CargoFeatures=ReactorBackend,...` and `IconVariant=reactor` in `[env]`, and
selects the special `reactor` icon. Base profiles keep their original icons and
feature lists. `Maintain Build --Profile <name>-reactor` selects the same
variation. `Reactor` remains an orthogonal flavor overlay for explicit
composition with `RustOnly`, `NodeFirst`, `Full`, `Bundled`, `Default`,
`Embedded` and `Minimal`. `LAND_REACTOR_BUILD=1` is still a separate
cache/timing switch. See the generated
[`Reactor and Proactor cores`][ReactorManualDoc] manual page.

### GitHub Release Channels

Every generated profile has one durable GitHub release: **96** releases, one for
each of the 48 base profiles and its 48 `-reactor` variations. The release tag
is the exact profile name, for example `debug-electron-bundled-reactor`, and the
title is `Land - <profile>`. Each release is published with zero assets, and
built binaries and application assets are attached later to that same release.
Release names are not date-based or version-based, and a new build does not
create a new release. `--Variant`, `--Flavor`, route presets and generated
`cargo land-<profile>` aliases select a build but are not release channels. See
[ReleaseChannels.md][ReleaseChannelsDoc].

### Production and Release-Mode Profiles ⚙️

The profiles with release-mode build settings are `production`, `release`, and
`web-browser` (plus the `production-*` and `release-*` route profiles). Those
names describe build settings, not a separate release-channel tier: every
generated profile, including the debug/development and `bundler-preparation`
profiles, has its own GitHub release channel. Their `RUST_LOG` values come from
the matching profiles in `.vscode/land-config.json`:

| Profile       | `RUST_LOG` |
| ------------- | ---------- |
| `production`  | `info`     |
| `release`     | `warn`     |
| `web-browser` | `warn`     |

`Maintain Build` merges the profile environment in layer order: template, shell
(when `--MergeEnv` is true), profile, CLI overrides. For a route-only profile
with no feature set, it applies the shared defaults
(`Element/Maintain/Configuration/Source/Build/Driver/CLI/Environment/Featureless_Defaults.rs`):

- `NODE_ENV=production` for `production*`/`release*` profiles, else
  `development`
- `NODE_VERSION=22`
- `Bundle=true`
- `Clean=true`
- `Compile=true` for production, `false` for debug

`production` in `.vscode/land-config.json` also sets `Bundle=true`,
`Clean=true`, `Compile=true`, `Debug=false`, `Dependency=Microsoft/VSCode`,
`Mountain=true`, `NODE_ENV=production`,
`NODE_OPTIONS=--max-old-space-size=8192`, `NODE_VERSION=22` and `RUST_LOG=info`.
The build command comes from `build_commands` in `.vscode/land-config.json` (for
example `pnpm tauri build`) or the profile kind's fallback; `Maintain Build`
invokes it through the [`Maintain`][Maintain] 💪🏻 passthrough verb
(`-- <command>`). Production overlays (`.env.Land.Production` and
`.env.Land.Production.*`) are read when `NODE_ENV=production` or the profile
name contains `release`.

---

## Environment Variables ⚙️

[`Land`][Land] 🏞️ uses a multi-file `.env.Land*` system to control build and
runtime behavior. The checked-in defaults are the `.Sample` files; local
overrides are gitignored copies such as `.env.Land` and `.env.Land.Telemetry`.
Copy `.env.Land.Sample` to `.env.Land` to customize your local environment.

The resolver reads, in order:

1. `.env.Land`, falling back to `.env.Land.Sample`.
2. `.env.Land.Production` when the run is a production build.
3. For each domain in order - `.Node`, `.Extensions`, `.Telemetry`,
   `.Diagnostics`, `.Bundled`, `.Shim` - the domain file (falling back to its
   `.Sample` file), then its `.env.Land.Production.<Domain>` sibling when the
   run is a production build.
4. Caller variables for `Tier*`, `Product*`, `Network*`, and the keys in
   `Common::Environment::Keys::Caller`.

The parser is strict: a malformed line or a `$`/backtick outside single quotes
is refused with `file:line`; there is no shell expansion.

For a complete reference, see
[`EnvironmentVariables.md`][EnvironmentVariablesDoc].

Common variables:

| Variable                  | Default                   | Description                                                               |
| ------------------------- | ------------------------- | ------------------------------------------------------------------------- |
| `ProductVersion`          | `1.118.0`                 | [`Land`][Land] 🏞️ version and feature tier gate                           |
| `Bundle`                  | `true`                    | Build-driver flag that triggers bundling                                  |
| `NetworkMountainPort`     | `50051`                   | `gRPC` port for [`Mountain`][Mountain] ⛰️ backend                         |
| `NetworkCocoonPort`       | `50052`                   | `gRPC` port for [`Cocoon`][Cocoon] 🦋 extension host                      |
| `TierFileSystem`          | `Layer2`                  | Filesystem implementation tier                                            |
| `TierFileWatcher`         | `Layer4`                  | File watching implementation tier                                         |
| `TierRemoteProcedureCall` | `gRPC`                    | `IPC` transport mechanism                                                 |
| `TierIPC`                 | [`Mountain`][Mountain] ⛰️ | `IPC` routing: [`Mountain`][Mountain] / `NodeDeferred` / `Node`           |
| `Pipe`                    | `http://127.0.0.1:4318`   | `OTLP` collector endpoint (`.env.Land.Telemetry`)                         |
| `Emit`                    | `false` (shipped)         | `OTLP` exporter toggle (`.env.Land.Telemetry`)                            |
| `Capture`                 | `false` (shipped)         | Master telemetry kill switch (`.env.Land.Telemetry`)                      |
| `Trace`                   | _(empty)_ (shipped)       | Span filter (`.env.Land.Telemetry`)                                       |
| `Record`                  | `0`                       | Persist [`Mountain`][Mountain] ⛰️ dev log to disk (`.env.Land.Telemetry`) |

---

## Build Artifacts 📦

After a successful build, artifacts are placed in:

```text
Land/
+-- Element/
|   +-- Mountain/Target/...              # Native Tauri app bundle
|   +-- Air/Target/...                   # Background daemon binary
|   +-- Rest/Target/Microsoft/VSCode/... # Compiled VS Code tree
|   +-- Cocoon/Target/...                # Built extension host (Bootstrap bundle + source tree)
|   +-- Sky/Target/...                   # UI static assets
|   +-- Wind/Target/...                  # Compiled Wind modules
|   `-- Worker/Target/...                # Compiled service worker
```

Paths under `Target/` are build artifacts, not checked-in files.

---

## Running the Application 🚀

```sh
# From the repository root (after a debug build)
cd Land
./Element/Mountain/Target/debug/Mountain

# The .app bundle (for Finder launch or codesign verification)
open Element/Mountain/Target/debug/bundle/macos/Mountain.app
```

Launch the built binary directly from the Build Artifacts paths shown above.
`Maintain Build` has no run flag; `Maintain Run --Profile <name>` starts the
development server.

```sh
./Element/Mountain/Target/debug/Mountain
```

> [!NOTE]
>
> All debug profiles write to `Target/debug/`. The profile name affects what
> environment variables are set and which [`Sky`][Sky] 🌌 assets are produced -
> not the target directory name.

`Maintain Build` produces the platform bundles. Signing, notarization and the
updater manifest are separate `Maintain Script` operations; they are not run
automatically by `Maintain Build` (see
[Signing, Notarization & Updater Distribution](#signing-notarization--updater-distribution)).

---

## Element-Specific Build Instructions 🗺️

Each `Element` may have additional build details. Refer to the specific
`README.md` for element-specific workflows:

| Element                   | Build Instructions                                                                      |
| ------------------------- | --------------------------------------------------------------------------------------- |
| [`Air`][Air] 🪁           | [`Element/Air/README.md`][AirReadmeDoc] - Background daemon build & daemon lifecycle    |
| [`Cocoon`][Cocoon] 🦋     | [`Element/Cocoon/README.md`][CocoonReadmeDoc] - Extension host details                  |
| [`Grove`][Grove] 🌳       | [`Element/Grove/README.md`][GroveReadmeDoc] - Native `Rust`/`WASM` extension host build |
| [`Maintain`][Maintain] 💪🏻 | [`Element/Maintain/README.md`][MaintainReadmeDoc] - CLI verbs and build orchestration   |
| [`Mist`][Mist] 🌫️         | [`Element/Mist/README.md`][MistReadmeDoc] - `DNS` server build & testing                |
| [`Rest`][Rest] ⛱️         | [`Element/Rest/README.md`][RestReadmeDoc] - `CLI` compiler usage                        |
| [`SideCar`][SideCar] 🚃   | [`Element/SideCar/README.md`][SideCarReadmeDoc] - Download tool for runtime binaries    |
| [`Sky`][Sky] 🌌           | [`Element/Sky/README.md`][SkyReadmeDoc] - `Astro` UI development                        |
| [`Wind`][Wind] 🍃         | [`Element/Wind/README.md`][WindReadmeDoc] - `Electron`→`Tauri` compatibility layer      |

---

## Troubleshooting 🔬

### `npm install` stalls or never completes 🔬

The `Dependency/Microsoft/Dependency/Editor` submodule includes packages that
download large platform-specific binaries during installation:

- `electron` (~200 MB) - a devDependency of the `Copilot` extension, only needed
  for running `Electron` integration tests
- `@playwright/browser-chromium` (~300 MB) - only needed for running
  browser-based e2e tests

Neither binary is needed for compilation. Without the skip flags, `npm install`
will stall indefinitely downloading them on every fresh install.

Fix: add these to your shell profile and reload:

```sh
export ELECTRON_SKIP_BINARY_DOWNLOAD=1
export PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1
```

### `Playwright` lockfile blocks install 🔬

If `npm install` fails with:

```text
Error: An active lockfile is found at: ~/Library/Caches/ms-playwright/__dirlock
```

A previous install was interrupted and left a stale lockfile. Remove it:

```sh
rm -rf ~/Library/Caches/ms-playwright/__dirlock
```

Then re-run `npm install`.

### `npm warn Unknown project config` messages 🔬

`npm install` prints several harmless warnings:

```text
npm warn Unknown project config "target"
npm warn Unknown project config "disturl"
npm warn Unknown project config "runtime"
npm warn Unknown project config "build_from_source"
```

These come from upstream `VS Code`'s `.npmrc`, which uses keys that `npm` 11+
considers non-standard. The keys are still read correctly by the build tooling
(`node-gyp`, native module compilers) that actually uses them. No action needed.

### Compilation errors in `Dependency/Microsoft/Dependency/Editor` 🔬

If the `VS Code` compilation fails, ensure the submodule is clean and pinned and
that the `TypeScript` Elements run on `Node.js` 24:

```sh
cd Dependency/Microsoft/Dependency/Editor
git fetch --all
git reset --hard Parent/main
git clean -dfx
```

Then rebuild from the repository root with `Maintain Build --Variant Mountain`
(or the profile you need).

### [`Rest`][Rest] ⛱️ binary not found 🔬

The Element build scripts resolve [`Rest`][Rest] ⛱️ from `RestBinary`, then
[`Rest`][Rest] ⛱️ on `PATH`, then the workspace `Target/debug` and
`Target/release` binaries. The [`Rest`][Rest] ⛱️ package's own
`Element/Rest/Configuration/Source/prepublishOnly.sh` also accepts
`REST_BINARY_PATH`. Point it at the compiled binary when needed:

```sh
export REST_BINARY_PATH=/path/to/Rest
```

### Missing environment variables 🔬

The build reads `.env.Land` from the repository root, falling back to
`.env.Land.Sample`. If variables appear missing, verify the file exists and is
formatted correctly. The parser refuses a malformed line or a `$`/backtick
outside single quotes with `file:line`. See
[`EnvironmentVariables.md`][EnvironmentVariablesDoc] for syntax.

### Port conflicts 🔬

If `NetworkMountainPort` or `NetworkCocoonPort` are already in use (from a
previous run), kill the orphaned processes or change the port numbers in
`.env.Land`. [`Cocoon`][Cocoon] 🦋 reads `MOUNTAIN_GRPC_PORT` and
`COCOON_GRPC_PORT` at runtime, with defaults `50051` and `50052`.

### App crashes immediately on macOS (Permission denied / code signing) 🔬

`Tauri`'s ad-hoc signature does not embed the entitlements from
`Element/Mountain/Entitlements.plist`. Without the correct entitlements,
[`Cocoon`][Cocoon] 🦋's `V8` `JIT` crashes, extension helpers fail to spawn, and
file pickers silently do nothing.

Re-sign the `.app` after any `tauri build`:

```sh
BundleLevel=debug Element/Maintain/Target/release/Maintain Script Sign
```

The verb runs `xattr -cr` to strip quarantine bits, then re-signs with
`codesign --force --deep --sign -` using the entitlements file. `Maintain Build`
does not call it automatically. It reads `BundleLevel` (`debug` or `release`),
`CopyToDesktop`, and `MountainDir` (default `Element/Mountain`).

---

## Rebuilding & Clean 📦

To perform a clean rebuild:

```sh
# Wipe generated artefacts and output caches
Maintain Script Clean

# Clean Rust artifacts
cargo clean -p Mountain

# Remove the compiled VS Code tree and Sky pages
rm -rf Element/Rest/Target/Microsoft/VSCode Element/Sky/Target

# Rebuild
Maintain Build --Variant Mountain
```

---

## Signing, Notarization & Updater Distribution 🔐

`Maintain Build` produces the platform bundles. `Maintain Script` exposes the
distribution steps as separate verbs, so each runs on the host that owns its
signing material. The settings live under `binary` in
`.vscode/land-config.json`.

| Verb                       | Host    | Configuration                                                                                       | What it runs                                                                                                                                                                                  |
| -------------------------- | ------- | --------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Maintain Script Sign`     | macOS   | `binary.sign.macos` (`identity`, `entitlements`, `hardened_runtime`, `gatekeeper_assess`)           | `xattr -cr`, `codesign --force --deep --sign <identity> --entitlements`, `codesign --verify --deep --strict`; optional `spctl --assess`                                                       |
| `Maintain Script Sign`     | Windows | `binary.sign.windows` (`certificate`, `thumbprint`, `timestamp_server`, `tsa_can_only_access_urls`) | `signtool sign /fd SHA256` per `.exe`/`.msi` with `/f <certificate>` (certificate file) or `/sha1 <thumbprint>` (certificate store; both flags when both are set), then `signtool verify /pa` |
| `Maintain Script Sign`     | Linux   | `binary.sign.linux` (`gpg_key`, `gpg_passphrase_env`)                                               | `gpg --batch --yes --armor --detach-sign --local-user <key>` into `<package>.asc`, then `gpg --verify`                                                                                        |
| `Maintain Script Notarize` | macOS   | `binary.notarize.macos` (`apple_id`, `team_id`, `password_env`, or `key_path`, `key_id`, `issuer`)  | `ditto` zip, `xcrun notarytool submit ... --wait` with Apple-ID or App Store Connect API-key credentials, `xcrun stapler staple`, `xcrun stapler validate`, `spctl --assess`                  |
| `Maintain Script Updater`  | any     | `binary.updater` (`enabled`, `endpoints`, `pubkey`)                                                 | `pnpm tauri signer sign --app-version <version>` for artefacts without a `.sig`, verifies each `.sig` structurally against `pubkey`, then writes `bundle/updater/latest.json`                 |

Environment:

- `BundleLevel` selects `debug` or `release` (default `debug`); `MountainDir`
  overrides `Element/Mountain`.
- `LAND_WINDOWS_CERTIFICATE_PASSWORD` supplies the certificate password for
  `signtool /p` when `binary.sign.windows.certificate` is set; the value is
  masked in printed command lines and is not passed for a certificate-store
  `thumbprint`-only flow.
- `binary.sign.linux.gpg_passphrase_env` names the variable that carries the GPG
  passphrase; `Script Sign` refuses when it is unset.
- `binary.notarize.macos.password_env` names the variable that carries the Apple
  ID password; `Script Notarize` refuses when it is unset.
- `binary.notarize.macos.key_path` names the App Store Connect `.p8` file
  (resolved against the [`Mountain`][Mountain] ⛰️ directory when relative);
  `key_path`, `key_id` and `issuer` must all be set together and the Apple-ID
  fields are then ignored. `Script Notarize` refuses a partial API-key block or
  an absent key file.
- `TAURI_SIGNING_PRIVATE_KEY` or `TAURI_SIGNING_PRIVATE_KEY_PATH` (and the
  optional `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`) is required when an updater
  artefact has no `.sig`; `Script Updater` refuses rather than writing a
  manifest with an unsigned entry.
- `LAND_UPDATER_BASE_URL` is the base URL the manifest's download links point
  at; the script refuses when it is unset.
- `LAND_UPDATER_PUBLISH_DIR` stages `latest.json`, every artefact and every
  `.sig` into a local directory; when unset the manifest stays in
  `bundle/updater/`. Remote upload (`GitHub Releases`, `S3`, a `CDN`) is not
  performed by [`Maintain`][Maintain] 💪🏻. The repository checks in no
  release-upload workflow or upload command; attaching the staged files to the
  profile's existing GitHub release is a separate step (see
  [ReleaseChannels.md][ReleaseChannelsDoc]).
- `LAND_UPDATER_NOTES` becomes the manifest's `notes` field (optional).

Verification: the `package` and `verify` hooks of the export pipeline verify
pre-existing distribution artefacts when the matching block is non-empty. A
macOS signature or ticket is verified on macOS (`codesign --verify`,
`xcrun stapler validate`), a Windows installer on Windows
(`signtool verify /pa`), a Linux package on Linux (`gpg --verify`), and the
updater manifest's structure (version, one non-empty `url` and `signature` per
platform) wherever the bundle is. A setting that names another host is refused
with the host named; an empty placeholder (`identity: ""`, `certificate: ""`,
`gpg_key: ""`, `thumbprint: ""`, `apple_id: ""`, `team_id: ""`, `key_path: ""`,
`key_id: ""`, `issuer: ""`, `pubkey: ""`) means "not configured". A configured
`thumbprint` makes the Windows signing block active for the same
`signtool verify /pa` check; a configured `key_path`/`key_id`/`issuer` makes the
notarization block active for the same `xcrun stapler validate` check. Updater
signatures are verified structurally by `Script Updater` (minisign box and
key-id match against `pubkey`) before the manifest or publish directory is
written; the Ed25519 signature itself is verified by `Tauri` at install time
with `pubkey`.

Release order on macOS: `Maintain Build` -> `Maintain Script Sign` ->
`Maintain Script Notarize` -> `Maintain Script Updater`. On Windows and Linux:
`Maintain Build` -> `Maintain Script Sign` -> `Maintain Script Updater`. The
updater step reads the product version from `Element/Mountain/tauri.conf.json`.

### Release Artifact Workflow 📦

1. `Maintain Build` produces the platform bundles under
   `Element/Mountain/Target/<BundleLevel>/bundle/`.
2. `Maintain Script Sign` signs the platform packages on their owning host
   (`codesign`, `signtool` or `gpg`).
3. On macOS, `Maintain Script Notarize` submits and staples the app.
4. `Maintain Script Updater` reads `binary.updater` from
   `.vscode/land-config.json` (`enabled: true`, non-empty `pubkey`), signs each
   host artefact that has no `.sig` through
   `pnpm tauri signer sign --app-version <version>`, verifies every `.sig` is a
   minisign signature box whose key id matches `pubkey` before it is placed in
   the manifest or publish directory, and writes `bundle/updater/latest.json`
   (`version`, `notes`, `pub_date`, one `platforms.<target>` entry with `url` +
   `signature`).
5. Set `LAND_UPDATER_BASE_URL` (required) so manifest download links resolve;
   optionally set `LAND_UPDATER_NOTES`. Set `LAND_UPDATER_PUBLISH_DIR` to stage
   `latest.json`, every artefact and every `.sig` locally. Attaching those files
   to the release channel for the built profile is a separate step;
   [`Maintain`][Maintain] 💪🏻 performs no network upload, and the repository
   checks in no release-upload workflow. See
   [ReleaseChannels.md][ReleaseChannelsDoc].
6. The in-app updater ([`Air`][Air] 🪁) reads the manifest, verifies the published
   SHA-256 when present, verifies the Ed25519 package signature against
   `LAND_UPDATE_PUBLIC_KEY` (a signed package fails closed when that key is
   unset), and always verifies the platform code signature through
   `Common::Domain::PlatformSignature` (Windows Authenticode, macOS
   Gatekeeper/pkgutil, or on Linux a detached `.asc`/`.sig`; a package with no
   platform signature is refused).

Updater cryptographic limits: `Maintain Script Updater` does not generate keys
(`pnpm tauri signer generate` does) and does not verify signatures
cryptographically; it refuses an unsigned artefact without a signing key, an
empty `.sig`, a `.sig` that does not decode to a minisign signature box, and a
`.sig` whose key id does not match `pubkey`, then copies the signature text into
the manifest. It does not perform the Ed25519 verification of the artefact
bytes; Tauri verifies the signature at install time with `pubkey`. The script
emits a manifest for the host target of the running build only, and
`binary.updater.endpoints` names the in-app updater's query endpoints, not an
upload backend.

---

## CI/CD & Automation ⚙️

The repository's `.github/workflows/` holds `Auto.yml` (a scheduled auto-commit
job), `GitHub.yml` (issue and pull-request assignment) and `Dependabot.yml`. It
does not define a build or release workflow. Builds run through
`Maintain Build --Variant <name>` or `Maintain Build --Profile <name>`.

The checked-in workflows do not publish releases or upload release assets.
Releases are durable channels: 96 GitHub releases, one for each generated
profile, tagged with the exact profile name and titled `Land - <profile>`. They
are published with zero assets, and built binaries and application assets are
attached later to the same release; release names are not date-based or
version-based, and a new build does not create a new release. See
[ReleaseChannels.md][ReleaseChannelsDoc].

Production overlays are activated when `NODE_ENV=production` or the `Profile`
contains `release`; the overlay files are `.env.Land.Production` and its
per-domain counterparts (`.env.Land.Production.Node`,
`.env.Land.Production.Extensions`, `.env.Land.Production.Telemetry`,
`.env.Land.Production.Diagnostics`, `.env.Land.Production.Bundled`,
`.env.Land.Production.Shim`), shipped as `.Sample` templates. There is no
`.env.Land.CI` file.

---

## Related Documentation 📖

- [`Workflow/`][WorkflowDirDoc] - Detailed component interaction workflows
- [`BuildMatrix.md`][BuildMatrixDoc] - Full build variant matrix
- [`BuildPipeline.md`][BuildPipelineDoc] - Build stages, env propagation and
  artifact layout
- [`ReleaseChannels.md`][ReleaseChannelsDoc] - GitHub release channels, tags,
  titles and asset attachment
- [`EnvironmentVariables.md`][EnvironmentVariablesDoc] - Complete env var
  reference
- [`Shim.md`][ShimDoc] - Build-shim boot sequence and hook layers
- [`Polyfills.md`][PolyfillsDoc] - Preload shims and transform pipeline
- [`VSCode-API-Coverage-Matrix.md`][VSCodeAPICoverageMatrixDoc] - API
  implementation split
- [`Land/README.md`][LandReadmeDoc] - Project overview and quick start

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
[AirReadmeDoc]: https://github.com/CodeEditorLand/Air/blob/Current/README.md
[BuildManualDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/Manual/README.md
[BuildMatrixDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildMatrix.md
[BuildPipelineDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[CocoonReadmeDoc]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/README.md
[EnvironmentVariablesDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EnvironmentVariables.md
[GroveReadmeDoc]: https://github.com/CodeEditorLand/Grove/blob/Current/README.md
[LandReadmeDoc]: https://github.com/CodeEditorLand/Land/blob/Current/README.md
[MaintainReadmeDoc]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/README.md
[MistReadmeDoc]: https://github.com/CodeEditorLand/Mist/blob/Current/README.md
[PolyfillsDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Polyfills.md
[ReactorManualDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/Manual/Reactor.md
[ReleaseChannelsDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ReleaseChannels.md
[RestReadmeDoc]: https://github.com/CodeEditorLand/Rest/blob/Current/README.md
[ShimDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Shim.md
[SideCarReadmeDoc]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/README.md
[SkyReadmeDoc]: https://github.com/CodeEditorLand/Sky/blob/Current/README.md
[VSCodeAPICoverageMatrixDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/VSCode-API-Coverage-Matrix.md
[WindReadmeDoc]: https://github.com/CodeEditorLand/Wind/blob/Current/README.md
[WorkflowDirDoc]:
	https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Workflow
