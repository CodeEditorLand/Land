<table>
	<tr>
		<td align="left" valign="middle">
			<h3 align="left">
				Environment Variables&#x2001;🎛️
			</h3>
		</td>
		<td align="left" valign="middle">
			<h3 align="left">
				+
			</h3>
		</td>
		<td align="left" valign="middle">
			<h3 align="left">
				<a href="https://editor.land" target="_blank">
					Land
				</a>
				&#x2001;🏞️
			</h3>
		</td>
	</tr>
</table>

---

# **Environment Variables** 🎛️

Every env var that shapes a filesystem path, controls log volume, or affects the
bundle identifier, grouped by role. This cross-references the canonical
[`EnvironmentVariables.md`][EnvironmentVariables] registry and lives here in
filesystem-footprint terms.

[Back to Filesystem Footprint index][FilesystemFootprint]

---

## Table of Contents 📑

1. [Naming Convention](#naming-convention)
2. [Path-Shaping Overrides](#path-shaping-overrides)
3. [Extension-Host Storage and Init Data](#extension-host-storage-and-init-data)
4. [Log Control](#log-control)
5. [OTLP Telemetry](#otlp-telemetry)
6. [Sky Workbench Gates](#sky-workbench-gates)
7. [Tier-Gating Build Env](#tier-gating-build-env)
8. [Bundle-Identifier-Shaping Build Env](#bundle-identifier-shaping-build-env)
9. [Environment Snapshot at Boot](#environment-snapshot-at-boot)
10. [Related Documentation](#related-documentation)

---

## Naming Convention 📐

Per [`EnvironmentVariables.md`][EnvironmentVariables]:

- **Single-word PascalCase verbs**, such as `Lodge`, `Extend`, `Record`,
  `Trace`, `Browser`, and `Electron`.
- **No `LAND_` prefix** for the core knobs. Names describe what the variable
  does, not where it comes from.
- **Process-wiring exceptions** keep a `LAND_` prefix: `LAND_INIT_DATA_FILE`,
  `LAND_STORAGE_HOME`, `LAND_LOGS_DIR`, `LAND_EXTHOST_SOCKET`,
  `LAND_EXTENSION_DIRS`, `LAND_SHELL_INTEGRATION`, and `LAND_ORIG_ZDOTDIR`.
- **External-daemon vars** from [`Air`][Air] 🪁 keep their conventional
  `AIR_LOG_*` SCREAMING_SNAKE_CASE prefix. The convention permits this because
  [`Air`][Air] 🪁 is an external tool.
- **Third-party / `Tauri` vars** - `NODE_ENV`, `TAURI_ENV_DEBUG`, `USER`,
  `USERNAME`, `HOME`, `USERPROFILE`, `ZDOTDIR`, and `XDG_*` - keep their
  standard names.

```mermaid
graph TB
    V[Env var] --> N{Land-owned knob?}
    N -->|single-word| P[No LAND_ prefix]
    N -->|process wiring| L[LAND_ prefixed]
    N -->|Air daemon| A[AIR_LOG_ SCREAMING_SNAKE_CASE]
    N -->|third-party| T[Standard upstream name]
    P --> R[Filesystem path shaping]
    L --> S[Init data, storage, socket]
    A --> G[Log volume]
    T --> O[OS-provided root]
```

---

## Path-Shaping Overrides 🏞️

These redirect where [`Land`][Land] 🏞️ reads or writes on disk.

| Variable                        | Effect                                                                                                             | Reader                                                                                                                                                                                                                                                                                                                     | Default                                      |
| ------------------------------- | ------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| `Lodge`                         | Override the user-extensions root, replacing `~/.fiddee/extensions/`.                                              | `Element/Mountain/Configuration/Source/Binary/Host/Extension/ScanPathConfigure.rs`, `Element/Mountain/Configuration/Source/ExtensionManagement/Scanner/Scan/Directory/IsUserExtensionScanPath.rs`, `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extension/UserExtensionDirectory.rs` | unset, falls back to `~/.fiddee/extensions/` |
| `Extend`                        | Append extra extension scan paths. POSIX uses `:` as separator; Windows uses `;`.                                  | `Element/Mountain/Configuration/Source/Binary/Host/Extension/ScanPathConfigure.rs`                                                                                                                                                                                                                                         | unset                                        |
| `Probe`                         | Add a development extensions path.                                                                                 | same reader                                                                                                                                                                                                                                                                                                                | unset                                        |
| `Ship`                          | Replace the built-in extension source directory.                                                                   | same reader                                                                                                                                                                                                                                                                                                                | executable-relative probe chain              |
| `Skip`                          | When `1` or `true`, skip all built-in extension scan paths; user, `Extend`, and `Probe` still run.                 | same reader                                                                                                                                                                                                                                                                                                                | unset                                        |
| `MOUNTAIN_DIR`                  | Override the [`Mountain`][Mountain] ⛰️ Element root for builds.                                                    | `Element/Maintain/BuildVariable/Source/Identity/DirEnvironmentVariable.rs`                                                                                                                                                                                                                                                 | `Element/Mountain`                           |
| `MOUNTAIN_BUNDLE_ID_PREFIX`     | Reverse-domain prefix of the generated bundle identifier.                                                          | `Element/Maintain/BuildVariable/Source/Identity/PrefixEnvironmentVariable.rs`                                                                                                                                                                                                                                              | `land.editor.binary`                         |
| `MOUNTAIN_ORIGINAL_BASE_NAME`   | Base product name segment in the generated identifier.                                                             | `Element/Maintain/BuildVariable/Source/Identity/NameEnvironmentVariable.rs`                                                                                                                                                                                                                                                | [`Mountain`][Mountain] ⛰️                    |
| `HOME` / `USERPROFILE`          | Fallback when `dirs::home_dir()` returns `None`. Last-resort home resolution.                                      | `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/FiddeeRoot.rs`, `Element/Mountain/Configuration/Source/IPC/DevLog/Path/AppDataPrefix/DetectAppDataPrefix.rs`                                                                                                                          | OS-provided                                  |
| `VSCODE_APP_ROOT`               | [`Mountain`][Mountain] ⛰️ reads this to surface as `vscode.env.appRoot`.                                           | `Element/Grove/Configuration/Source/API/VSCode/ExtensionSurface/Environment/Methods/Identity/AppRoot.rs`                                                                                                                                                                                                                   | set by [`Mountain`][Mountain] at boot        |
| `ZDOTDIR`                       | Overridden per zsh terminal launch with the temp dir from `Compute.rs`. Original preserved in `LAND_ORIG_ZDOTDIR`. | `Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/Computation/Compute.rs`                                                                                                                                                                                                                                | user-set                                     |
| `LAND_ORIG_ZDOTDIR`             | Preserves the user's original `ZDOTDIR` when [`Land`][Land] 🏞️ overrides it for shell integration.                 | `Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/ZSHrc.template`                                                                                                                                                                                                                                        | set by [`Land`][Land] at launch              |
| `VSCODE_SHELL_INTEGRATION`      | Set to `1` for an integrated terminal whose shell loads the integration scripts.                                   | `Element/Mountain/scripts/shell-integration/`                                                                                                                                                                                                                                                                              | set by [`Land`][Land] 🏞️ at launch           |
| `LAND_SHELL_INTEGRATION`        | When `0`, disables shell-integration injection entirely.                                                           | `Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/Computation/Compute.rs`                                                                                                                                                                                                                                | unset, enabled                               |
| `LAND_SHELL_INTEGRATION_ACTIVE` | Guard set by the shell-integration scripts to prevent recursive sourcing.                                          | `Element/Mountain/scripts/shell-integration/`                                                                                                                                                                                                                                                                              | `1` when active                              |
| `XDG_*` family                  | Linux-specific path roots respected by the `dirs` crate: `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, and `XDG_CACHE_HOME`. | `dirs` crate                                                                                                                                                                                                                                                                                                               | freedesktop.org defaults                     |
| `APPDATA` / `LOCALAPPDATA`      | Windows roots resolved by the `dirs` crate.                                                                        | `dirs` crate                                                                                                                                                                                                                                                                                                               | OS-provided                                  |
| `TMPDIR`                        | macOS / Linux temp-dir override. Resolved by `std::env::temp_dir()`.                                               | `Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/Computation/Compute.rs`, `Element/Mountain/Configuration/Source/IPC/DevLog/Sink/WriteToFile/ResolveLogDirectory.rs`, `Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts`                                                       | `/tmp/` on Linux, per-user temp on macOS     |

---

## Extension-Host Storage and Init Data 📦

[`Mountain`][Mountain] ⛰️ launches [`Cocoon`][Cocoon] 🦋 as a single-process
`Node.js` host and passes the extension-host storage and log roots through the
init data.

| Variable              | Effect                                                                                                                               | Reader                                                                                                                                                     | Default                                      |
| --------------------- | ------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| `LAND_INIT_DATA_FILE` | Path to the init-data JSON [`Mountain`][Mountain] ⛰️ supplies; when readable, [`Cocoon`][Cocoon] 🦋 uses it instead of synthesizing. | `Element/Cocoon/Source/Protocol/InitData/Function/Product/ReadInitDataFile.ts` and `.../BuildInitData.ts`                                                  | unset; [`Cocoon`][Cocoon] synthesizes        |
| `LAND_STORAGE_HOME`   | Fallback storage root for `globalStorage` and `workspaceStorage` when the init-data file is absent.                                  | `Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts`                                                                                | `<tmp>/land-exthost-storage`                 |
| `LAND_LOGS_DIR`       | Fallback log root when the init-data file is absent.                                                                                 | same producer                                                                                                                                              | `<tmp>/land-exthost-logs`                    |
| `LAND_EXTHOST_SOCKET` | Extension-host IPC endpoint: Unix socket under `temp_dir` or a Windows named pipe.                                                   | `Element/Cocoon/Source/Protocol/Socket.ts` and `Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs` | set by [`Mountain`][Mountain] ⛰️ per session |
| `LAND_EXTENSION_DIRS` | Comma-separated extension roots for the fallback init-data scanner.                                                                  | `Element/Cocoon/Source/Protocol/InitData.ts`                                                                                                               | unset; resolved from the app root            |

---

## Log Control 🪵

| Variable       | Effect                                                                                                                              | Reader                                                                                             | Default         |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- | --------------- |
| `Record`       | Gates whether `WriteToFile` writes the [`Mountain`][Mountain] ⛰️ dev log to disk. Values `1`, `true`, `yes`, and `on` mean enabled. | `Element/Mountain/Configuration/Source/IPC/DevLog/Sink/WriteToFile/FileSinkEnabled.rs`             | unset, off      |
| `Trace`        | Comma-separated tag filter for dev-log emission. Indirectly controls log volume and therefore log file size.                        | `Element/Common/Configuration/Source/Domain/Probe/Environment/Diagnostics/Trace/Variable_Trace.rs` | unset, tag-free |
| `AIR_LOG_FILE` | Daemon log file path. SCREAMING_SNAKE_CASE because [`Air`][Air] 🪁 is an external tool.                                             | `Element/Air/Configuration/Source/Binary/Support/Logging/ResolveLoggingSettings.rs`                | unset           |
| `AIR_LOG_DIR`  | Daemon log directory.                                                                                                               | same reader                                                                                        | unset           |
| `AIR_LOG_JSON` | Switch daemon log format to JSON.                                                                                                   | same reader                                                                                        | unset, text     |

### Recommended `Trace=` for filesystem-relevant traces 📐

```text
Trace=lifecycle,ipc,extensions,storage,storage-verbose,terminal,workspaces,workspaces-verbose,filewatcher
```

- Drops the `*-verbose` volume for tags not listed.
- Keeps the storage, workspace, and lifecycle events needed to diagnose
  filesystem issues.
- See section `Trace` of [`EnvironmentVariables.md`][EnvironmentVariables] for
  the full tag list.

---

## OTLP Telemetry 📈

Telemetry is OTLP-only and dev opt-in. The keys live in `.env.Land.Telemetry`
and `.env.Land.Production.Telemetry`. The checked-in overlay sets
`Pipe=http://127.0.0.1:4318`, `Emit=false`, `Capture=false`, `Trace=` (empty),
and `Record=0`, so nothing is exported until a developer opts in.

| Variable  | Effect                                                                                                                                  | Reader                                                                                                                                                                                                                    | Default                                      |
| --------- | --------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| `Pipe`    | OTLP HTTP collector endpoint; spans POST to `<Pipe>/v1/traces`.                                                                         | `Element/Common/Configuration/Source/Communication/Telemetry/Configuration/Load.rs`, `Element/Cocoon/Source/Telemetry/Configuration/Function/ReadConfiguration.ts`, `Element/Sky/Source/Workbench/Electron/OTelBridge.ts` | `http://127.0.0.1:4318`                      |
| `Emit`    | OTLP exporter toggle. `false` disables the exporter side only.                                                                          | same readers                                                                                                                                                                                                              | `false` in the overlay; code fallback `true` |
| `Capture` | Master telemetry kill switch. `false` stops OTLP everywhere.                                                                            | same readers, plus `Element/Sky/Source/Workbench/Electron/OTelBridge.ts`                                                                                                                                                  | `false` in the overlay; code fallback `true` |
| `Trace`   | Span / element filter. Comma-separated tag list, or `all`.                                                                              | `Element/Mountain/Configuration/Source/Diagnostics/Gate/TelemetryEnabled.rs`, `Element/Wind/Source/Configuration/Defines.ts`                                                                                              | empty in the overlay; code fallback `all`    |
| `Record`  | Gates [`Mountain`][Mountain] ⛰️'s on-disk dev log (the dev-log file sink); it is not an OTLP payload mirror. `1` enables the file sink. | `Element/Mountain/Configuration/Source/IPC/DevLog/Sink/WriteToFile/FileSinkEnabled.rs`                                                                                                                                    | `0`                                          |

Code fallback defaults, when a reader sees no environment value:

- The TypeScript telemetry readers default `Emit=true`, `Capture=true`, and
  `Trace=all`, with `Pipe` at the loopback collector.
- [`Cocoon`][Cocoon] 🦋 reads `Emit` and `Capture` with fallback `true`, then
  disables both when `NODE_ENV=production`.
- [`Wind`][Wind] 🍃's define table defaults `Capture` and `Emit` to `true`,
  `Trace` to `all`, and `Pipe` to the loopback collector.
- [`Sky`][Sky] 🌌's OTLP bridge only runs in development builds and requires
  both `Capture` and `Emit` to equal `"true"`.
- `Common::Communication::Telemetry::Configuration` reads `Capture` and `Emit`
  with fallback `false` in the Rust runtime.

Span timestamps are Unix-epoch nanoseconds.

---

## [`Sky`][Sky] 🌌 Workbench Gates

Build-time env via `import.meta.env`, baked into the bundle by `Vite`'s
`define`.

- A few of these are also persisted as localStorage keys with the same name.
- The env value is the **default**.
- The localStorage value overrides it.

| Variable  | Effect                                                                                                        | Reader                                                                                                                                                                                                                                                        |
| --------- | ------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Disable` | UI-fix toggle. Surfaces both as `import.meta.env.Disable` at build time and as a localStorage key at runtime. | `Element/Sky/Source/Workbench/Bundled/Electron/Entry.ts`, `Element/Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge.ts`, `Element/Sky/Source/Function/SmokeTest/Auto/Diagnose/Input.ts`, `Element/Sky/Source/Workbench/Bundled/Electron/Layout.astro` |
| `Smoke`   | Sticky smoke-test gate. Surfaces both as env and localStorage key.                                            | `Element/Sky/Source/Function/SmokeTest/Run/Command/Catalog/Smoke/Test.ts`                                                                                                                                                                                     |
| `Render`  | [`Sky`][Sky] 🌌 workbench render gate. `false` means bootstrap exits before rendering.                        | `Element/Sky/Source/Workbench/Electron/Bootstrap.ts`                                                                                                                                                                                                          |

---

## Tier-Gating Build Env 🎚️

Subset of the broader tier system that touches paths, logs, or storage routing.
See section Tier of [`EnvironmentVariables.md`][EnvironmentVariables] for the
full catalog.

| Variable                    | Path or log effect                                                                                                                                                                         | Default                |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------- |
| `TierIPC`                   | [`Mountain`][Mountain] ⛰️ / `NodeDeferred` / `Node` routes per-extension storage writes through different bridges.                                                                         | [`Mountain`][Mountain] |
| `TierStorage`               | [`Mountain`][Mountain] ⛰️ or `Node` selects where storage-provider writes are served.                                                                                                      | [`Mountain`][Mountain] |
| `TierCommandEventBroadcast` | `On` / `Off` controls whether extension-host-originated `executeCommand` calls dual-emit `$acceptCommandExecuted`. Off-default means less log noise and smaller `WKWebView` storage churn. | `Off`                  |
| `TierTelemetry`             | `Synchronous`, `Batched`, or `Off` selects the telemetry transport.                                                                                                                        | `Synchronous`          |

The generated defaults live in
`Element/Mountain/Configuration/Generated/Rest/Environment.rs`; the
command-broadcast branch lives in
`Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Commands.rs`.

---

## Bundle-Identifier-Shaping Build Env 🆔

These change the [`Maintain`][Maintain] 💪🏻 bundle identifier, the long
`land.editor.binary....mountain` string that is the leaf of every per-bundle
path. They are read at **build time only**, not at runtime.

| Variable                      | Affects bundle identifier?           | Reader                                                                         |
| ----------------------------- | ------------------------------------ | ------------------------------------------------------------------------------ |
| `Browser`                     | yes, adds `.browser.`                | `Element/Maintain/BuildVariable/Source/Flavour/BrowserEnvironmentVariable.rs`  |
| `Bundle`                      | yes, adds `.bundle.`                 | `Element/Maintain/BuildVariable/Source/Flavour/BundleEnvironmentVariable.rs`   |
| `Clean`                       | yes, adds `.clean.`                  | `Element/Maintain/BuildVariable/Source/Flavour/CleanEnvironmentVariable.rs`    |
| `Compile`                     | yes, adds `.compile.`                | `Element/Maintain/BuildVariable/Source/Flavour/CompileEnvironmentVariable.rs`  |
| `Debug`                       | yes, adds `.debug.`                  | `Element/Maintain/BuildVariable/Source/Flavour/DebugEnvironmentVariable.rs`    |
| `Electron`                    | yes, adds `.electron.profile.`       | `Element/Maintain/BuildVariable/Source/Flavour/ElectronEnvironmentVariable.rs` |
| [`Mountain`][Mountain] ⛰️     | yes, adds `.mountain.profile.`       | `Element/Maintain/BuildVariable/Source/Flavour/MountainEnvironmentVariable.rs` |
| `Dependency`                  | yes, adds `.dependency.<name>.`      | `Element/Maintain/BuildVariable/Source/Build/DependencyEnvironmentVariable.rs` |
| `NODE_ENV`                    | yes, adds `.<env>.node.environment.` | `Element/Maintain/BuildVariable/Source/Node/NodeEnvironmentVariable.rs`        |
| `NODE_VERSION`                | yes, adds `.node.<version>.`         | `Element/Maintain/BuildVariable/Source/Node/NodeVersionEnvironmentVariable.rs` |
| `Compiler`                    | yes, adds `.<compiler>.compiler.`    | `Element/Maintain/BuildVariable/Source/Build/CompilerEnvironmentVariable.rs`   |
| `MOUNTAIN_DIR`                | no, build directory only             | `Element/Maintain/BuildVariable/Source/Identity/DirEnvironmentVariable.rs`     |
| `MOUNTAIN_ORIGINAL_BASE_NAME` | yes, final name segment              | `Element/Maintain/BuildVariable/Source/Identity/NameEnvironmentVariable.rs`    |
| `MOUNTAIN_BUNDLE_ID_PREFIX`   | yes, identifier prefix               | `Element/Maintain/BuildVariable/Source/Identity/PrefixEnvironmentVariable.rs`  |

The identifier is composed in
`Element/Maintain/Configuration/Source/Build/Transaction/Process.rs`. Cleanup
recipes that target `land.editor.binary*` cover every profile naturally. There
is no need to enumerate per-variable.

`Compiler` defaults to [`Rest`][Rest] ⛱️: the current build pipeline is
`Rest Compile` (`OXC`) plus `Rest Bundle` (`Rolldown`); [`Cocoon`][Cocoon] 🦋
builds through that path.

---

## Environment Snapshot at Boot 📸

`Element/Mountain/Configuration/Source/LandFixTier.rs` logs the active tier
values at boot through `LogResolvedTiers`, called from
`Element/Mountain/Configuration/Source/Binary/Main/Entry/Parse/Run.rs`.
`Maintain Build` accepts both `--Profile <name>` for a named build profile and
`--Variant <name>` for a single shell variant. For filesystem debugging, run
with the recommended environment:

```bash
export DisableUIFixes=true \
	Trace=lifecycle,ipc,extensions,storage,storage-verbose,terminal,workspaces,workspaces-verbose,filewatcher \
	Record=1 Disable=false Inspect=1 DebugServer=both
Maintain Build --Variant Mountain
```

- `Record=1` plus `Trace=...` produces session logs at
  `<app-support>/<bundle>/logs/<stamp>/Mountain.dev.log` on macOS, or
  `<temp>/land-editor-logs/<stamp>/Mountain.dev.log` elsewhere.
- `Trace=all` produces the largest dev-log volume.
- The same tier values are hydrated into the runtime environment by
  `Element/Mountain/Configuration/Source/Binary/Build/Support/Telemetry/HydrateRuntimeEnvironment.rs`
  in debug builds.

---

## Related Documentation 📚

- [`EnvironmentVariables.md`][EnvironmentVariables] - canonical registry with
  full descriptions, tier-gating rules, and multi-file `.env` system docs.
- [`UserDotfile.md`][FilesystemFootprintUserDotfile] - what `Lodge`, `Extend`,
  `Probe`, `Ship`, `Skip`, `LAND_STORAGE_HOME`, and `LAND_LOGS_DIR` shape.
- [`PlatformPaths.md`][FilesystemFootprintPlatformPaths] - what `XDG_*`,
  `APPDATA`, `LOCALAPPDATA`, and `TMPDIR` shape per OS.
- [`PerElement.md`][FilesystemFootprintPerElement] - which Element reads each
  env var.
- [`FilesystemFootprint.md`][FilesystemFootprint] - the ownership-domain index.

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
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
[EnvironmentVariables]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EnvironmentVariables.md
[FilesystemFootprint]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint.md
[FilesystemFootprintUserDotfile]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/UserDotfile.md
[FilesystemFootprintPlatformPaths]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/PlatformPaths.md
[FilesystemFootprintPerElement]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/PerElement.md
