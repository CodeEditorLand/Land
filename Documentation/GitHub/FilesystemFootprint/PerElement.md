<table>
	<tr>
		<td align="left" valign="middle">
			<h3 align="left">
				Per-Element Write Sites&#x2001;✍🏻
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

# **Per-Element Write Sites** ✍🏻

Every Element grouped by which filesystem location it touches. This is the
reverse map of
[`UserDotfile.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint/UserDotfile.md)
and
[`PlatformPaths.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint/PlatformPaths.md).
Those answer "which Element writes here?". This one answers "where does this
Element write?".

[Back to Filesystem Footprint index](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint.md)

---

## Table of Contents 📑

1. [Per-Element Ownership Matrix](#per-element-ownership-matrix)
2. [Mountain](#mountain) ⛰️
3. [Cocoon](#cocoon) 🦋
4. [Sky](#sky) 🌌
5. [Wind](#wind) 🍃
6. [Air](#air) 🪁
7. [SideCar](#sidecar) 🚃
8. [Grove](#grove) 🌳
9. [Maintain](#maintain) 💪🏻
10. [Exchange](#exchange) 🔁
11. [Water](#water) 💧
12. [Elements With No Filesystem Writes](#elements-with-no-filesystem-writes)
13. [Related Documentation](#related-documentation)

---

## Per-Element Ownership Matrix 🗺️

| Element                   | Owns paths?            | Writes to disk?      | Primary destinations                                                                                                                  |
| ------------------------- | ---------------------- | -------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| [`Mountain`][Mountain] ⛰️ | yes (most)             | yes                  | `~/.fiddee/*`, `<app_data_dir>/<bundle>/*`, `<temp_dir>/land-*`, OS keyring                                                           |
| [`Cocoon`][Cocoon] 🦋      | no persistent roots    | fallback temp only   | `<temp_dir>/land-exthost-storage`, `<temp_dir>/land-exthost-logs`, extension-host socket                                              |
| [`Sky`][Sky] 🌌            | no, writes via webview | no (filesystem)      | `WKWebView` localStorage / IndexedDB, managed by OS at `<webview-storage>/<bundle>/`                                                  |
| [`Wind`][Wind] 🍃          | build-time only        | no (runtime)         | `Target/` output; no runtime writes                                                                                                   |
| [`Air`][Air] 🪁            | yes, separate root     | yes                  | `<config_dir>/Air/*`, `<config_dir>/FIDDEE/*`, `<data_local_dir>/FIDDEE/*`, cache / staging / backups                                 |
| [`SideCar`][SideCar] 🚃    | build-time only        | yes, vendoring       | `Element/SideCar/Cache.json`, `Element/SideCar/Temporary/`, `Element/SideCar/<triple>/NODE/<version>/`, `.gitattributes`              |
| [`Grove`][Grove] 🌳        | minimal                | yes, configs         | `ConfigurationService` writes a caller-supplied path; IPCTransport socket under `temp_dir`                                            |
| [`Maintain`][Maintain] 💪🏻 | build-time only        | no (runtime)         | `Target/` output, guarded manifest edits, generated source trees                                                                      |
| [`Exchange`][Exchange] 🔁  | no                     | yes (`Publish` only) | `<Root>/Target/Knowledge.redb` (or `--Store`); writes the `Store::Interface::Export` family                                           |
| [`Water`][Water] 💧        | build-time only        | yes, generation      | `Element/Mountain/Configuration/Generated/Water/`, `Element/Vine/Configuration/Generated/`, `Element/Cocoon/Configuration/Generated/` |
| [`Cache`][Cache] 📦        | no                     | no                   | In-memory asset map; no filesystem writes                                                                                             |
| [`Common`][Common] 🧑🏻‍🏭   | no                     | no                   | Abstract crate; no filesystem writes                                                                                                  |
| [`Echo`][Echo] 📣          | no                     | no                   | Scheduler; no filesystem writes                                                                                                       |
| [`Mist`][Mist] 🌫️         | no                     | no                   | DNS / WebSocket; no filesystem writes                                                                                                 |
| [`Rest`][Rest] ⛱️         | no (runtime)           | build-time only      | Compiled VS Code tree and `extensions.manifest.json` under `Target/`                                                                  |
| [`Vine`][Vine] 🌿          | no                     | no                   | Proto and gRPC transport; no runtime filesystem writes                                                                                |
| [`Worker`][Worker] 🍩      | no                     | no                   | Service Worker; no filesystem writes                                                                                                  |

```mermaid
graph TB
    R[Runtime Element] --> M[Mountain owns most paths]
    R --> C[Cocoon uses fallback temp roots]
    R --> S[Sky writes via webview]
    R --> A[Air owns separate FIDDEE root]
    R --> G[Grove writes config files]
    R --> E[Exchange publishes to Knowledge.redb]
    B[Build-time Element] --> W[Wind writes Target]
    B --> MT[Maintain edits manifests and generates]
    B --> SC[SideCar vendors Node binaries]
    B --> WA[Water emits generated trees]
    B --> RS[Rest compiles the VS Code tree]
    N[No writes] --> V[Cache Common Echo Mist Vine Worker]
```

---

## [Mountain][Mountain] ⛰️

The largest write-site domain. This `Rust` backend owns:

- The `~/.fiddee/` atom.
- The workbench userdata seeder.
- The session log.
- The memento persistence layer.
- The VSIX extraction pipeline.
- The extension-host storage roots.

| Producer                                                                                                                                                                                               | Writes                                                                                                                                                       | Trigger                                                         |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------- |
| `Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Dirs/Resolve.rs`                                                                                                                       | `Common::Domain::Profile::Layout::Table::Dirs` under `<app_data_dir>/<bundle>/`, `logs/<stamp>/window1`, `Static/Application/extensions`, enabled agent dirs | First boot plus every subsequent boot, idempotent               |
| `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/UserdataDir/Ensure.rs`                                                                                            | Fallback userdata seed set and default JSON files                                                                                                            | First access to `<app_data_dir>` post-boot                      |
| `Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/Identity/GetOrGenerateMachineID.rs`                                                                                        | `<app_data_dir>/<bundle>/machine-id.txt` as a UUID                                                                                                           | First boot only; persisted thereafter                           |
| `Element/Mountain/Configuration/Source/IPC/DevLog/Sink/WriteToFile.rs`                                                                                                                                 | `<app-support>/<bundle>/logs/<stamp>/Mountain.dev.log` on macOS, or `<temp_dir>/land-editor-logs/<stamp>/Mountain.dev.log`                                   | Every dev-log emission when `Record=1` or debug trace is active |
| `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/RecentlyOpened/Mutate.rs` and `.../ApplicationState/State/WorkspaceState/WorkSpaceDelta/PersistRecentlyOpened.rs` | `~/.fiddee/workspaces/RecentlyOpened.json`                                                                                                                   | Workspace folder add or workspace delta                         |
| `Element/Mountain/Configuration/Source/ApplicationState/Internal/Persistence/MementoSaver.rs`                                                                                                          | Global and workspace memento JSON                                                                                                                            | Memento update via `storage:set` IPC                            |
| `Element/Mountain/Configuration/Source/ApplicationState/Internal/Persistence/MementoLoader/AttemptMementoRecovery.rs`                                                                                  | `<memento>.json.backup` corruption-recovery sibling                                                                                                          | JSON deserialise failure                                        |
| `Element/Mountain/Configuration/Source/ApplicationState/Internal/Persistence/MementoLoader/CreateCorruptedBackup.rs`                                                                                   | `<memento>.json.corrupted.<YYYYMMDD_HHMMSS>` timestamped corruption snapshot                                                                                 | JSON deserialise failure, parallel side-channel                 |
| `Element/Mountain/Configuration/Source/RunTime/Shutdown/SaveApplicationState.rs`                                                                                                                       | Final global memento JSON flush                                                                                                                              | App shutdown                                                    |
| `Element/Mountain/Configuration/Source/ApplicationState/Internal/PathResolution.rs` and `.../Environment/Transport/StorageProvider/Events/SaveStorageToDisk.rs`                                        | `<app_data_dir>/<bundle>/User/globalStorage.json` and `<app_data_dir>/<bundle>/User/workspaceStorage/<id>/storage.json`                                      | Storage-provider write                                          |
| `Element/Mountain/Configuration/Source/Environment/Workspace/ConfigurationProvider/UpdateValue/UpdateConfigurationValue.rs`                                                                            | User `settings.json` and workspace or folder `.vscode/settings.json`                                                                                         | User settings write                                             |
| `Element/Mountain/Configuration/Source/Environment/Language/KeybindingProvider/Storage/SaveDynamicKeybindings.rs`                                                                                      | `dynamic-keybindings.json` beside user `keybindings.json` in the app config dir                                                                              | Dynamic keybinding update                                       |
| `Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/Computation/Compute.rs`                                                                                                            | `<temp_dir>/land-zsh-integration-<pid>/.zshrc`                                                                                                               | Integrated-terminal zsh launch                                  |
| `Element/Mountain/Configuration/Source/Environment/Workspace/FileSystemProvider/WriteOperations.rs`                                                                                                    | Arbitrary user-workspace paths through a sibling temporary file and rename                                                                                   | Extension file write                                            |
| `Element/Mountain/Configuration/Source/ExtensionManagement/VSIXInstaller/Install/InstallVSIX.rs`                                                                                                       | `~/.fiddee/extensions/<id>/...` from VSIX extraction plus `HealExecutableBits`                                                                               | VSIX install                                                    |
| `Element/Mountain/Configuration/Source/ExtensionManagement/Gallery/API/Download/Download.rs`                                                                                                           | `~/.fiddee/cache/extensions/`                                                                                                                                | Gallery download                                                |
| `Element/Mountain/Configuration/Source/ExtensionManagement/Enablement/Metadata/Store/Path.rs`                                                                                                          | `~/.fiddee/extensions.metadata.json`                                                                                                                         | Extension enablement change                                     |
| `Element/Mountain/Configuration/Source/Environment/Language/SecretProvider/Keys_Path.rs`                                                                                                               | `~/.fiddee/secrets.keys.json` (key names only; values in OS keyring)                                                                                         | Secret read or write                                            |
| `Element/Mountain/Configuration/Source/Environment/Workspace/SynchronizationProvider/SnapshotPath.rs`                                                                                                  | `~/.fiddee/sync/userdata.json` via a `.tmp` staging file and rename                                                                                          | Settings Sync push                                              |
| `Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs`                                                                 | `globalStorageHome`, `workspaceStorageHome`, and `logsLocation` passed to the extension host                                                                 | Extension-host start                                            |
| `Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/Sandbox/ConstructSandboxConfiguration.rs`                                                                                  | `<app_data_dir>/<bundle>/Backups/<workspaceID>/`                                                                                                             | Sandbox configuration backup                                    |
| `Element/Mountain/Configuration/Source/Binary/Host/Extension/ScanPathConfigure.rs`                                                                                                                     | Reads extension scan roots; does not write                                                                                                                   | Boot-time scan-path configuration                               |

---

## [Cocoon][Cocoon] 🦋

The default single-process `Node.js` extension host (`CocoonInProcess`, no child
spawn). It hosts vanilla VS Code `extensionHostProcess.js` from
[`Rest`][Rest] ⛱️ and uses the storage roots that [`Mountain`][Mountain] ⛰️
supplies through `LAND_INIT_DATA_FILE`. The opt-in `CocoonChild`, `WebWorker`,
and `Stdio` hosting variants remain available (`LAND_EXTHOST_CHILD=1` selects
the child variant; see `Element/Cocoon/Source/Configuration/Variants.ts` and
`Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Child.ts`). It has no
persistent filesystem roots of its own.

| Producer                                                                    | Writes                                                                                                  | Trigger                                                       |
| --------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------- |
| `Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts` | `<tmp>/land-exthost-storage/` and `<tmp>/land-exthost-logs/` (or `LAND_STORAGE_HOME` / `LAND_LOGS_DIR`) | Fallback init-data build when `LAND_INIT_DATA_FILE` is absent |
| `Element/Cocoon/Source/Protocol/Socket/Function/Listen.ts`                  | `<temp_dir>/land-exthost-<stamp>-<prefix>.sock` on Unix; named pipe on Windows                          | Extension-host IPC listener; removed on `Cleanup()`           |
| `Element/Cocoon/Source/Telemetry/OTLPBridge/Function/CaptureSpan.ts`        | No local file; POSTs OTLP spans to `<Pipe>/v1/traces`                                                   | Span capture in non-production builds                         |

[`Cocoon`][Cocoon] 🦋 does not write to `<app_data_dir>/<bundle>/` directly. The
extension host's storage and log directories are resolved by
[`Mountain`][Mountain] ⛰️ and passed in the init data; the vanilla extension
host writes through those roots.

---

## [Sky][Sky] 🌌

[`Sky`][Sky] 🌌 writes via the OS-native webview storage APIs. The actual
filesystem destination is the webview's per-bundle storage tree:

- `~/Library/WebKit/<bundle>/` on macOS.
- `~/.local/share/<bundle>/` on Linux.
- `%LOCALAPPDATA%\<bundle>\EBWebView\` on Windows.

| Producer                                                                                                                        | localStorage key | Purpose                                                                                                |
| ------------------------------------------------------------------------------------------------------------------------------- | ---------------- | ------------------------------------------------------------------------------------------------------ |
| `Element/Sky/Source/Workbench/Bundled/Electron/Entry.ts`, `Element/Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge.ts` | `Disable`        | UI-fix toggle. Survives reload.                                                                        |
| `Element/Sky/Source/Function/SmokeTest/Auto/Diagnose/Input.ts`                                                                  | `Disable`        | Smoke-test side reads the same key.                                                                    |
| `Element/Sky/Source/Function/SmokeTest/Run/Command/Catalog/Smoke/Test.ts`                                                       | `Smoke`          | Sticky smoke-test gate.                                                                                |
| Workbench-internal VS Code `LocalStorageService`                                                                                | many             | Editor state, layout, opened editors, and more. Not enumerable from source without runtime inspection. |

- `Element/Sky/Source/Workbench/Electron/OTelBridge.ts` observes `land:*`
  performance marks and POSTs OTLP spans to `Pipe` in development builds. It
  keeps no local queue.
- [`Sky`][Sky] 🌌 does **not** make direct filesystem writes. Every write goes
  through the webview's storage layer or via `MountainIPCInvoke` IPC to
  [`Mountain`][Mountain] ⛰️, which then writes the file.

---

## [Wind][Wind] 🍃

Build-time only. Reads `process.env` and `import.meta.env` to compose route,
defines, and shim configuration. No runtime filesystem writes.

| Producer                                            | Reads, build-time                                                                              | Purpose                                             |
| --------------------------------------------------- | ---------------------------------------------------------------------------------------------- | --------------------------------------------------- |
| `Element/Wind/Source/Configuration/Route.ts`        | route axes and profile environment                                                             | Route resolution and plan selection.                |
| `Element/Wind/Source/Configuration/RouteCatalog.ts` | route catalog values                                                                           | Catalog of route entries.                           |
| `Element/Wind/Source/Shim/`                         | `TierShim` and route selection                                                                 | Tracked Electron-to-Tauri compatibility shims.      |
| `Element/Wind/Source/Configuration/Defines.ts`      | `Capture`, `Emit`, `Pipe`, `Disable`, `DisableUIFixes`, `Render`, `Smoke`, `Trace`, `NODE_ENV` | Build-time `define` values for the renderer bundle. |

---

## [Air][Air] 🪁

Background daemon. It uses `<config_dir>/Air/` for configuration and runtime
state, and the uppercase `FIDDEE` roots for update backups and rollback:

- `<config_dir>/Air/Air.toml` is the default configuration file.
- `<config_dir>/Air/daemon-state.json` carries the runtime bind address and
  config path.
- `<config_dir>/FIDDEE/`, `<data_local_dir>/FIDDEE/`, `~/.config/land/`, and
  `~/.local/share/land/` are backup and restore targets.

Reconciliation candidate: see
[section H of `Encapsulation.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint/Encapsulation.md).

| Producer                                                                                                  | Writes                                                                                                 | Notes                                                                   |
| --------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------- |
| `Element/Air/Configuration/Source/Binary/Support/State/DaemonStateFilePath.rs`                            | `<config_dir>/Air/daemon-state.json`                                                                   | Daemon runtime state.                                                   |
| `Element/Air/Configuration/Source/Configuration/ConfigurationManager/Methods/Get/GetDefaultConfigPath.rs` | `<config_dir>/Air/Air.toml`                                                                            | Default configuration path.                                             |
| `Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/CreateBackup.rs`           | `<cache>/backups/backup-<version>-<timestamp>/`, plus `config/` and `data/` copies                     | Update backups; `config` and `data` copy the `FIDDEE` and `land` roots. |
| `Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/New/New.rs`                       | `<cache>/staging/`, `<cache>/backups/rollback_history.json`                                            | Staging and rollback history under the configured cache directory.      |
| `Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/RollbackToBackup.rs`       | Restores `<config_dir>/FIDDEE/`, `<data_local_dir>/FIDDEE/`, `~/.config/land/`, `~/.local/share/land/` | Rollback target directories.                                            |
| `Element/Air/Configuration/Source/Downloader/DownloadManager/Methods/Set/DownloadFileWithChunks.rs`       | `<destination>.chunks/` and the destination file                                                       | Chunked download; the chunk directory is removed after reassembly.      |
| `Element/Air/Configuration/Source/Downloader/DownloadManager/Methods/New/CurrentCacheDirectory.rs`        | Configured `Downloader.CacheDirectory`                                                                 | Download cache directory.                                               |
| `Element/Air/Configuration/Source/Authentication/CredentialsStore.rs`                                     | `<credentials-store-path>`, resolved at config time                                                    | Credentials store, separate from the OS keychain.                       |
| `Element/Air/Configuration/Source/Binary.rs`                                                              | Caller-supplied binary install path                                                                    | Binary copy or install.                                                 |
| `Element/Air/Configuration/Source/Binary/Support/Logging/ResolveLoggingSettings.rs`                       | `AIR_LOG_FILE`, `AIR_LOG_DIR`, or configured `Logging.FilePath`                                        | Daemon log destination; `AIR_LOG_JSON` selects JSON output.             |

`<config_dir>` and `<data_local_dir>` resolve per OS via `dirs::config_dir()`
and `dirs::data_local_dir()`. See
[`PlatformPaths.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint/PlatformPaths.md)
for the resolution table.

[`Air`][Air] 🪁 is the only Element that uses SCREAMING_SNAKE_CASE env vars,
such as `AIR_LOG_*`. The project convention permits this for the daemon because
[`Air`][Air] 🪁 ships as an external tool with its own naming convention.

---

## [SideCar][SideCar] 🚃

Build-time vendor. It downloads and installs the Node.js sidecar binaries into
the [`SideCar`][SideCar] 🚃 Element tree; it makes no runtime filesystem writes.

| Producer                                                                              | Writes                                                                                                     | Trigger                               |
| ------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- | ------------------------------------- |
| `Element/SideCar/Configuration/Source/Download.rs`                                    | `Element/SideCar/Cache.json`, `Element/SideCar/Temporary/`, and `Element/SideCar/<triple>/NODE/<version>/` | Sidecar vendoring run                 |
| `Element/SideCar/Configuration/Source/Download/Support/Tasks/ProcessDownloadTask.rs`  | Temporary `SideCar-Download-*` directory inside `Element/SideCar/Temporary/`                               | Per sidecar download task             |
| `Element/SideCar/Configuration/Source/Download/Support/Layout/UpdateGitattributes.rs` | `Element/SideCar/.gitattributes`                                                                           | Vendor run; appends missing LFS rules |

[SideCar][SideCar] 🚃 paths are resolved from the [`SideCar`][SideCar] 🚃 crate
root, not under `FiddeeRoot`.

---

## [Grove][Grove] 🌳

[`Grove`][Grove] 🌳 is the `Rust`/`WASM` extension host (`Wasmtime` sandbox). It
writes configuration files at caller-supplied paths and uses a platform IPC
endpoint.

| Producer                                                                                                 | Writes                              | Trigger                                       |
| -------------------------------------------------------------------------------------------------------- | ----------------------------------- | --------------------------------------------- |
| `Element/Grove/Configuration/Source/Services/ConfigurationService/Methods/Files/SaveToFile.rs`           | `<path>` from the argument          | `ConfigurationService.SaveToFile` API         |
| `Element/Grove/Configuration/Source/Transport/Channel/IPCTransport/Methods/State/DefaultSocketPath.rs`   | `<temp_dir>/grove-ipc.sock` on Unix | IPC transport bind; Windows uses a named pipe |
| `Element/Grove/Configuration/Source/DevLog.rs`                                                           | Env read, no write                  | Dev-log tag filtering                         |
| `Element/Grove/Configuration/Source/API/VSCode/ExtensionSurface/Environment/Methods/Identity/AppRoot.rs` | Env read, no write                  | `VSCODE_APP_ROOT` proxy                       |

---

## [Maintain][Maintain] 💪🏻

Build-time only. Reads env through the build argument set and runs build,
codegen, and transaction steps. No runtime writes.

- Build-time writes go to `Target/` and to temporarily rewritten manifest files
  guarded by `Element/Maintain/Configuration/Source/Build/Transaction/Guard/`.
- The guard backup suffix is `.Backup`, so a crash can leave `Cargo.toml.Backup`
  or a Tauri-config backup beside the original.
- `Element/Maintain/Configuration/Source/Build/Transaction/Mountain/Tauri/Ensure_Extensions_Manifest.rs`
  refuses a missing `extensions.manifest.json`; `Rest server` is its producer.
- Codegen steps emit generated source trees under the target Elements' generated
  directories, for example `Configuration/Generated/` and
  `Source/Function/Generated/`.
- [`Maintain`][Maintain] 💪🏻 owns the build/update/format CLI; each Element keeps
  its own build/smoke scripts (`prepublishOnly.sh`, and `Run.sh` where present).

---

## [Exchange][Exchange] 🔁

[`Exchange`][Exchange] 🔁 is the Element-agnostic export plane. Its `Publish`
verb is the one write site:

| Producer                                                            | Writes                                                   | Trigger                          |
| ------------------------------------------------------------------- | -------------------------------------------------------- | -------------------------------- |
| `Element/Exchange/Configuration/Source/CLI/Run/Artifact/Publish.rs` | `<Root>/Target/Knowledge.redb` (or the `--Store` path)   | [`Exchange`][Exchange] 🔁 publish |
| `Element/Exchange/Configuration/Source/Publish.rs`                  | Export, dialect, proposal, and reading rows in the store | Publish pass                     |

---

## [Water][Water] 💧

Build-time generator. It emits the generated trees consumed by
[`Mountain`][Mountain] ⛰️, [`Vine`][Vine] 🌿, and [`Cocoon`][Cocoon] 🦋; it has
no runtime filesystem writes.

| Producer                                               | Writes                                                                             | Trigger                      |
| ------------------------------------------------------ | ---------------------------------------------------------------------------------- | ---------------------------- |
| `Element/Water/Configuration/Source/CLI/Run`           | `Element/Mountain/Configuration/Generated/Water/`                                  | [Water][Water] 💧 run         |
| `Element/Water/Configuration/Source/CLI/Run/VSCode.rs` | `Element/Vine/Configuration/Generated/`, `Element/Cocoon/Configuration/Generated/` | [Water][Water] 💧 VSCode pass |

---

## Elements With No Filesystem Writes ⚫

For completeness:

| Element                 | Role                                                | Notes                                                          |
| ----------------------- | --------------------------------------------------- | -------------------------------------------------------------- |
| [`Cache`][Cache] 📦      | Asset memory map                                    | In-memory cache; no concrete filesystem writes.                |
| [`Common`][Common] 🧑🏻‍🏭 | Abstract crate with traits, DTOs and Effect actions | Foundational; no concrete I/O.                                 |
| [`Echo`][Echo] 📣        | Scheduler runtime                                   | No filesystem; manages `tokio` tasks.                          |
| [`Mist`][Mist] 🌫️       | DNS plus WebSocket transport                        | Network-only.                                                  |
| [`Rest`][Rest] ⛱️       | OXC / Rust language bindings and VS Code tree       | Build-time dependency surface; no runtime writes.              |
| [`Vine`][Vine] 🌿        | gRPC proto plus transport                           | Loopback + token + optional TLS; no runtime filesystem writes. |
| [`Worker`][Worker] 🍩    | Service Worker bundle                               | Webview-only; no `Node.js` filesystem access.                  |

---

## Related Documentation 📚

- [`UserDotfile.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint/UserDotfile.md) -
  target table for `~/.fiddee/` writes.
- [`PlatformPaths.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint/PlatformPaths.md) -
  target tables for per-OS paths.
- [`EnvironmentVariables.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint/EnvironmentVariables.md) -
  per-Element env-var registry.
- [`Cleanup.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint/Cleanup.md) -
  per-OS cleanup recipes that pick up every destination in this document.
- [`FilesystemFootprint.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint.md) -
  the ownership-domain index.

---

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
