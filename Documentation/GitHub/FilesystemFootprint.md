<table>
	<tr>
		<td align="left" valign="middle">
			<h3 align="left">
				Filesystem Footprint&#x2001;📂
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
					<picture>
						<source media="(prefers-color-scheme: dark)" srcset="https://editor.land/Dark/Image/GitHub/Land.svg" />
						<source media="(prefers-color-scheme: light)" srcset="https://editor.land/Image/GitHub/Land.svg" />
						<img width="28" alt="Land Logo" src="https://editor.land/Image/GitHub/Land.svg" />
					</picture>
				</a>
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
		<td align="left" valign="middle">
			<h3 align="left">
				+
			</h3>
		</td>
		<td align="left" valign="middle">
			<h3 align="left">
				FIDDEE&#x2001;🎻
			</h3>
		</td>
	</tr>
</table>

---

# **Filesystem Footprint** 📂

Every host-filesystem location the editor reads or writes, mapped to its
producing code, with cross-platform resolution and cleanup recipes.

<picture>
	<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/static/v1?label=macOS&message=supported&color=black">
	<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/static/v1?label=macOS&message=supported&color=white">
	<img src="https://img.shields.io/static/v1?label=macOS&message=supported&color=black" alt="macOS">
</picture> <picture>
	<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/static/v1?label=Linux&message=partial&color=black">
	<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/static/v1?label=Linux&message=partial&color=white">
	<img src="https://img.shields.io/static/v1?label=Linux&message=partial&color=black" alt="Linux">
</picture> <picture>
	<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/static/v1?label=Windows&message=pending&color=black">
	<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/static/v1?label=Windows&message=pending&color=white">
	<img src="https://img.shields.io/static/v1?label=Windows&message=pending&color=black" alt="Windows">
</picture>

---

## Table of Contents 📑

1. [Why This Document Exists](#why-this-document-exists)
2. [The Four Ownership Domains](#the-four-ownership-domains)
3. [The Bundle-Identifier Story](#the-bundle-identifier-story)
4. [Document Index](#document-index)
5. [Cross-Cutting Observations](#cross-cutting-observations)
6. [Related Documentation](#related-documentation)

---

## Why This Document Exists 🎯

The reason for this document:

- Both [`Land`][Land] 🏞️ (`Tauri` shell plus workbench wiring) and the bundled
  VS Code dependency are ours to modify.
- The current filesystem layout is incidental rather than required.
- The document enumerates what we touch.
- Future work on **cleanup**, **versioning**, **packaging**, and
  **encapsulation** has a single source of truth to start from.
- The minimum-effect-over-the-system goal demands knowing exactly where the side
  effects are.
- Each section below states its own context.
- The document survives being read out of order.

---

## The Four Ownership Domains 🗺️

The domain rule:

- Every path the editor touches belongs to exactly one of four domains.
- The domain decides who may rename the path.
- The domain decides whether an uninstall removes it.

| Status     | Domain                 | Owner                  | Path family                              | Survives uninstall? |
| ---------- | ---------------------- | ---------------------- | ---------------------------------------- | ------------------- |
| full       | Product dotfile        | [`Land`][Land] 🏞️ code | `~/.fiddee/`                             | yes (intentional)   |
| partial    | Workbench userdata     | Bundled VS Code        | `<app_data_dir>/<bundle>/`               | yes (intentional)   |
| pending    | Webview / OS state     | OS / `WKWebView`       | `<webview-storage>/`, plist, Saved State | yes (OS rules)      |
| build-only | Build / temp / scratch | Toolchain / shell      | `<tmp>/land-*`, `Element/*/Target/`      | no, but not pruned  |

Three observations follow from this split:

- The bundled VS Code expects a per-instance `app_data_dir`-style root for
  settings, keybindings, and profiles. `Tauri`'s `PathResolver` resolves it per
  OS, so one tree exists per build profile with an OS-specific leaf.
- [`Land`][Land] 🏞️'s own product state lives under `~/.fiddee/` across
  operating systems. That tree is shared across every build profile of the
  editor a user runs.
- The webview half writes through the OS-native webview. Its persisted state
  lands in OS-controlled directories. [`Land`][Land] 🏞️ cannot rename those
  locations but can configure what the webview writes into them.

```mermaid
graph TB
    R[Path request] --> D{Ownership domain}
    D -->|product| P[Product dotfile ~/.fiddee]
    D -->|workbench| U[Workbench userdata app_data_dir]
    D -->|webview| W[OS / WKWebView state]
    D -->|toolchain| T[Build / temp / scratch]
    P --> S{Uninstall}
    U --> S
    W --> S
    T --> S
    S -->|intentional or OS rules| K[Kept]
    S -->|not pruned| X[Left behind]
```

### Dotfile root resolution 🏠

The `~/.fiddee/` root is a single atom in [`Mountain`][Mountain] ⛰️. There is no
`TypeScript` mirror: [`Cocoon`][Cocoon] 🦋 receives its storage and log roots
through the init data that [`Mountain`][Mountain] ⛰️ supplies.

```rust
/// Returns `$HOME/.fiddee` (or `$USERPROFILE/.fiddee`), falling back to a relative
/// `.fiddee` when no home variable resolves.
pub fn Fn() -> PathBuf {
```

> [!NOTE]
>
> This is the `Rust` atom in
> [`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/FiddeeRoot.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/FiddeeRoot.rs).
> `FiddeeRoot::Name::Const` is the single spelling of the leaf, `.fiddee`. The
> product identity string `ProductDataFolderName` is `.fiddee`; the path atom is
> the filesystem authority.

### Userdata seeding 🌱

The workbench userdata base is scaffolded once on first access, before the first
configuration merge. The canonical directory and default-file tables live in
`Element/Common/Configuration/Source/Domain/Profile/Layout/Table/` and are
applied by
`Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Dirs/Resolve.rs`.

```rust
let Dirs = [
	format!("{}/User", Base),
	format!("{}/User/globalStorage", Base),
	format!("{}/User/profiles/__default__profile__", Base),
	format!("{}/User/snippets", Base),
	format!("{}/User/prompts", Base),
	format!("{}/User/cacheHome", Base),
	format!("{}/logs", Base),
	format!("{}/User/workspaceStorage", Base),
	format!("{}/CachedConfigurations/defaults/__default__profile__-configurationDefaultsOverrides", Base),
];
```

> [!NOTE]
>
> An excerpt of the directory list created by
> [`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/UserdataDir/Ensure.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/UserdataDir/Ensure.rs).
> The startup seeder in `Common::Domain::Profile::Layout::Table::Dirs` also
> seeds `User/caches`, `User/extensions`, and
> `User/workspaceStorage/vscode-chat-images`.

---

## The Bundle-Identifier Story 🆔

The `Tauri` `identifier` is the leaf segment of every per-bundle path. The
checked-in `Element/Mountain/tauri.conf.json` carries the short seed
`fiddee.editor.binary`. [`Maintain`][Maintain] 💪🏻 composes the full identifier
per build from the flavour arguments and restores the seed when the build
finishes.

| Profile                  | Identifier                                                                                                                                        |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| `debug-electron-bundled` | `land.editor.binary.development.node.environment.microsoft.vscode.dependency.node.22.bundle.clean.debug.electron.profile.rest.compiler.mountain`  |
| `release`                | `land.editor.binary.production.node.environment.microsoft.vscode.dependency.node.22.bundle.clean.compile.electron.profile.rest.compiler.mountain` |
| Browser variants         | `land.editor.binary...browser...mountain`, and further flavour combinations                                                                       |

Source of truth:

- [`Element/Mountain/tauri.conf.json`](https://github.com/CodeEditorLand/Mountain/blob/Current/tauri.conf.json).
- [`Element/Maintain/Configuration/Source/Build/Transaction/Process.rs`](https://github.com/CodeEditorLand/Maintain/blob/Current/Configuration/Source/Build/Transaction/Process.rs)
  composes the identifier from the flavour arguments.
- [`Element/Maintain/BuildFallback/Source/Prefix.rs`](https://github.com/CodeEditorLand/Maintain/blob/Current/BuildFallback/Source/Prefix.rs)
  holds the fallback prefix `land.editor.binary`.

The current build pipeline compiles and bundles through `Rest Compile` (`OXC`)
and `Rest Bundle` (`Rolldown`); the compiler segment in the examples above is
`rest.compiler`.

> [!IMPORTANT]
>
> The checked-in `identifier` in `tauri.conf.json` is the short seed
> `fiddee.editor.binary`. The long matrix identifiers above are what
> [`Maintain`][Maintain] 💪🏻 writes into that field per build, restoring the seed
> on completion through the `Build/Transaction/Guard` path.

Two consequences:

- A user who runs both `debug` and `release` accumulates two parallel per-bundle
  trees. One tree of caches and logs exists per profile.
- `Element/Mountain/Configuration/Source/IPC/DevLog/Path/AppDataPrefix.rs`
  performs a runtime `read_dir` of the macOS app-support root. It looks for the
  directory whose name starts with `land.editor.` and contains `mountain`. The
  match returns its own bundle identifier. When the dev log needs to write a
  session log, it discovers the path rather than hard-coding it. This makes the
  editor robust against identifier changes from [`Maintain`][Maintain] 💪🏻
  regenerating `tauri.conf.json`.

```mermaid
graph LR
    B[Build profile] --> I[Tauri identifier leaf]
    I --> A[app_data_dir tree]
    I --> C[app_cache_dir tree]
    I --> L[app_log_dir tree]
    D[DevLog session write] --> RD[read_dir of macOS app-support root]
    RD --> M{name starts land.editor. and contains mountain}
    M -->|match| P[Discovered bundle identifier]
    M -->|no match| F[temp-dir fallback]
```

### Runtime prefix discovery 🔎

```rust
if !Name.starts_with("land.editor.") || !Name.contains("mountain") {
	continue;
}
```

> [!NOTE]
>
> The match test inside `DetectAppDataPrefix` in
> [`Element/Mountain/Configuration/Source/IPC/DevLog/Path/AppDataPrefix/DetectAppDataPrefix.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/DevLog/Path/AppDataPrefix/DetectAppDataPrefix.rs),
> which prefers a strict suffix match on the binary signature and otherwise
> falls back to the first `*.mountain` candidate. The scan is macOS-specific;
> other platforms resolve `None` and use the temp fallback.

A shorter, stable bundle identifier such as `cloud.fiddee.editor` or
`editor.fiddee.binary` would fold all profile-specific differences into a
per-profile subdirectory. It would make uninstall a one-line `rm -rf`. This is
not done today.

---

## Document Index 📑

The footprint splits across six focused documents. Read in order for a full
tour, or jump to whichever matches the task at hand. Each document covers one
ownership domain or one operational concern; the Key source files
table below maps every concern to the file that owns it.

| Document                                                                                 | Topic                                                                                                                                                                                                                                                                    |
| ---------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [`FilesystemFootprint/UserDotfile.md`][FilesystemFootprintUserDotfile]                   | `~/.fiddee/` tree, compatibility scan roots, cross-OS resolution, extension storage roots                                                                                                                                                                                |
| [`FilesystemFootprint/PlatformPaths.md`][FilesystemFootprintPlatformPaths]               | Per-OS Library / XDG / AppData paths, OS-managed state, temp-dir conventions                                                                                                                                                                                             |
| [`FilesystemFootprint/PerElement.md`][FilesystemFootprintPerElement]                     | Write-site index by Element ([`Mountain`][Mountain] ⛰️, [`Cocoon`][Cocoon] 🦋, [`Sky`][Sky] 🌌, [`Wind`][Wind] 🍃, [`Air`][Air] 🪁, [`SideCar`][SideCar] 🚃, [`Grove`][Grove] 🌳, [`Maintain`][Maintain] 💪🏻, [`Exchange`][Exchange] 🔁, [`Water`][Water] 💧, and others) |
| [`FilesystemFootprint/EnvironmentVariables.md`][FilesystemFootprintEnvironmentVariables] | Path-shaping env vars catalogued by Element and role                                                                                                                                                                                                                     |
| [`FilesystemFootprint/Cleanup.md`][FilesystemFootprintCleanup]                           | Per-OS cleanup recipes, archive pattern, what each `rm -rf` removes                                                                                                                                                                                                      |
| [`FilesystemFootprint/Encapsulation.md`][FilesystemFootprintEncapsulation]               | Potential directions for compaction, versioning, self-uninstall, foreign-tool gating                                                                                                                                                                                     |

---

## Cross-Cutting Observations 🔍

These are the patterns no single sub-document owns, because each one spans at
least two ownership domains:

- **Three log destinations.** [`Mountain`][Mountain] ⛰️ session logs land in
  `<app-support>/<bundle>/logs/<stamp>/Mountain.dev.log` on macOS and in
  `<temp>/land-editor-logs/<stamp>/Mountain.dev.log` elsewhere. Workbench logs
  live in `<app_data_dir>/<bundle>/logs/<stamp>/window1/output_*`.
  Extension-host logs live under `app_log_dir` for the bundle. No central
  rotation exists. No max-size enforcement exists. `Trace=all` debug sessions of
  roughly 200 MB compound quickly.
- **Two userdata bases per profile.** `<app_data_dir>/<bundle>/` comes from
  `Tauri`, is per-profile, and holds machine-id plus workbench userdata.
  `~/.fiddee/` is product-wide, shared across profiles, and holds extensions,
  extension metadata, workspaces, secret-key names, and the sync snapshot.
  Wiping the app's state requires touching both plus OS-managed locations.
- **Two extension roots.** `~/.fiddee/extensions/` is the primary root.
  `~/.land/extensions/` is a read-only compatibility scan root. Both are scanned
  when present. Only the primary root is written. [`Rest`][Rest] ⛱️'s build-time
  manifest derivation also scans `~/.land`, `~/.fiddee`, and `~/.vscode` user
  roots.
- **Two FIDDEE roots.** [`Mountain`][Mountain] ⛰️ owns `~/.fiddee/`. The
  [`Air`][Air] 🪁 background daemon uses `<config_dir>/Air/` for configuration
  and daemon state, and `<config_dir>/FIDDEE/` plus `<data_local_dir>/FIDDEE/`
  for update backups and rollback targets. Reconciliation is a `Branch H`
  encapsulation candidate.
- **Install identity vs telemetry identity.**
  `<app_data_dir>/<bundle>/machine-id.txt` carries the durable
  [`Mountain`][Mountain] ⛰️ UUID. OTLP spans use per-session random trace/span
  identifiers, and [`Cocoon`][Cocoon] 🦋's fallback init data uses fixed dev
  seeds (`land-dev-device`, `land-machine`, `land-sqm`) plus a random session
  UUID. There is no persistent analytics identity shared across processes.
- **Backup files accumulate.** Memento corruption recovery writes
  `<state>.json.backup` and `<state>.json.corrupted.<YYYYMMDD_HHMMSS>` siblings.
  Nothing prunes them.
- **Temp-dir leakage.** `<tmp>/land-zsh-integration-<pid>/` accumulates with one
  directory per zsh terminal launch. `<tmp>/land-exthost-storage/` and
  `<tmp>/land-exthost-logs/` are the [`Cocoon`][Cocoon] 🦋 fallback roots when
  `LAND_INIT_DATA_FILE` is absent. The extension-host Unix socket is removed on
  [`Cocoon`][Cocoon] 🦋 cleanup.
- **Extension storage lives outside the bundle.** [`Mountain`][Mountain] ⛰️
  supplies `globalStorageHome`, `workspaceStorageHome`, and `logsLocation` in
  the init data. Extension bundles under `~/.fiddee/extensions/` hold code and
  assets; their persistent state lives under
  `<app_data_dir>/<bundle>/User/globalStorage/` and `User/workspaceStorage/`.
- **Bundle identifier explosion.** Each [`Maintain`][Maintain] 💪🏻 profile
  produces its own per-bundle tree. A developer running `debug`, `release`, and
  a browser variant accumulates three full sets.

### Session log destination 🪵

```rust
(match AppDataPrefix::Fn() {
	Some(Prefix) => PathBuf::from(Prefix).join("logs"),

	None => std::env::temp_dir().join("land-editor-logs"),
})
.join(Stamp)
```

> [!NOTE]
>
> `ResolveLogDirectory` in
> [`Element/Mountain/Configuration/Source/IPC/DevLog/Sink/WriteToFile/ResolveLogDirectory.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/DevLog/Sink/WriteToFile/ResolveLogDirectory.rs)
> falls back to `<tmp>/land-editor-logs` whenever prefix discovery has not yet
> succeeded. Prefix discovery is macOS-specific, so non-macOS platforms use the
> fallback.

### Temp-dir leakage 🧹

```rust
let TmpDir = std::env::temp_dir()
	.join(format!("land-zsh-integration-{}", std::process::id()));
```

> [!NOTE]
>
> One directory per integrated-terminal zsh launch, created by
> [`Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/Computation/Compute.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Environment/Runtime/Terminal/Computation/Compute.rs)
> and never removed on exit. Setting `LAND_SHELL_INTEGRATION=0` disables the
> shell-integration path.

### Extension storage roots 📦

```typescript
const StorageRoot =
	process.env["LAND_STORAGE_HOME"] ??
	path.join(os.tmpdir(), "land-exthost-storage");
```

> [!NOTE]
>
> This is the [`Cocoon`][Cocoon] 🦋 fallback in
> [`Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts`](https://github.com/CodeEditorLand/Cocoon/blob/Current/Source/Protocol/InitData/Function/Product/BuildInitData.ts).
> When `LAND_INIT_DATA_FILE` is readable, [`Cocoon`][Cocoon] 🦋 uses the init
> data from [`Mountain`][Mountain] ⛰️ instead, with the storage and log roots
> under the per-bundle app-data tree and `app_log_dir`.

---

## Related Documentation 📚

- [`EnvironmentVariables.md`][EnvironmentVariables] - the canonical
  environment-variable registry. Cross-referenced from
  [`FilesystemFootprint/EnvironmentVariables.md`][FilesystemFootprintEnvironmentVariables].
- [`Building.md`][Building] - [`Maintain`][Maintain] 💪🏻 build profiles and how
  they produce the bundle identifiers enumerated above.
- [`BuildMatrix.md`][BuildMatrix] - the matrix of (profile, target, level)
  combinations that map to bundle identifier suffixes.
- [`Workflow/ApplicationStartupAndHandshake.md`][WorkflowApplicationStartupAndHandshake] -
  the boot sequence inside which `AppLifecycle::Dirs` runs.

### Key source files 🦴

Each Element is its own repository, so most links below resolve into the Element
that owns the file; shared substrate files resolve into [`Land`][Land] 🏞️.

| Concern                              | File                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  |
| ------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Dotfile atom (`Rust`)                | [`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/FiddeeRoot.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/FiddeeRoot.rs)                                                                                                                                                                                                                                                                                       |
| Userdata directory and file tables   | [`Element/Common/Configuration/Source/Domain/Profile/Layout/Table/Dirs.rs`](https://github.com/CodeEditorLand/Common/blob/Current/Configuration/Source/Domain/Profile/Layout/Table/Dirs.rs) and [`Element/Common/Configuration/Source/Domain/Profile/Layout/Table/Files.rs`](https://github.com/CodeEditorLand/Common/blob/Current/Configuration/Source/Domain/Profile/Layout/Table/Files.rs)                                                                                                                                         |
| Userdata seeder                      | [`Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Dirs/Resolve.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Binary/Main/AppLifecycle/Dirs/Resolve.rs)                                                                                                                                                                                                                                                                                                                             |
| Userdata base resolver               | [`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/UserdataDir/Ensure.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/UserdataDir/Ensure.rs)                                                                                                                                                                                                                                                                       |
| Bundle-identifier runtime discoverer | [`Element/Mountain/Configuration/Source/IPC/DevLog/Path/AppDataPrefix.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/DevLog/Path/AppDataPrefix.rs)                                                                                                                                                                                                                                                                                                                                             |
| Extension scan-path classifier       | [`Element/Mountain/Configuration/Source/ExtensionManagement/Scanner/Scan/Directory/IsUserExtensionScanPath.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/ExtensionManagement/Scanner/Scan/Directory/IsUserExtensionScanPath.rs)                                                                                                                                                                                                                                                                   |
| Extension install root               | [`Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extension/UserExtensionDirectory.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extension/UserExtensionDirectory.rs) and [`Element/Mountain/Configuration/Source/ExtensionManagement/VSIXInstaller/Install/InstallVSIX.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/ExtensionManagement/VSIXInstaller/Install/InstallVSIX.rs) |
| Extension storage roots              | [`Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs)                                                                                                                                                                                                                 |
| Session log destination              | [`Element/Mountain/Configuration/Source/IPC/DevLog/Sink/WriteToFile/ResolveLogDirectory.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/DevLog/Sink/WriteToFile/ResolveLogDirectory.rs)                                                                                                                                                                                                                                                                                                         |
| [`Air`][Air] 🪁 daemon root          | [`Element/Air/Configuration/Source/Binary/Support/State/DaemonStateFilePath.rs`](https://github.com/CodeEditorLand/Air/blob/Current/Configuration/Source/Binary/Support/State/DaemonStateFilePath.rs) and [`Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/CreateBackup.rs`](https://github.com/CodeEditorLand/Air/blob/Current/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/CreateBackup.rs)                                                                                     |
| Machine-id write site                | [`Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/Identity/GetOrGenerateMachineID.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/ProcessManagement/InitializationData/Identity/GetOrGenerateMachineID.rs)                                                                                                                                                                                                                                                               |
| Memento corrupted-state backup       | [`Substrate/Hosted/Source/Persistence/Store.rs`](https://github.com/CodeEditorLand/Land/blob/Current/Substrate/Hosted/Source/Persistence/Store.rs)                                                                                                                                                                                                                                                                                                                                                                                    |
| Extension enablement metadata        | [`Element/Mountain/Configuration/Source/ExtensionManagement/Enablement/Metadata/Store/Path.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/ExtensionManagement/Enablement/Metadata/Store/Path.rs)                                                                                                                                                                                                                                                                                                   |
| Secret key-name index                | [`Element/Mountain/Configuration/Source/Environment/Language/SecretProvider/Keys_Path.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Environment/Language/SecretProvider/Keys_Path.rs)                                                                                                                                                                                                                                                                                                             |
| Settings Sync snapshot               | [`Element/Mountain/Configuration/Source/Environment/Workspace/SynchronizationProvider/SnapshotPath.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Environment/Workspace/SynchronizationProvider/SnapshotPath.rs)                                                                                                                                                                                                                                                                                   |

Update this index and the relevant sub-document when adding any new path,
renaming a leaf, or retiring a location.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

---

## Reference Links 🔗

[Water]: https://github.com/CodeEditorLand/Water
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
[FilesystemFootprintUserDotfile]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/UserDotfile.md
[FilesystemFootprintPlatformPaths]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/PlatformPaths.md
[FilesystemFootprintPerElement]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/PerElement.md
[FilesystemFootprintEnvironmentVariables]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/EnvironmentVariables.md
[FilesystemFootprintCleanup]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/Cleanup.md
[FilesystemFootprintEncapsulation]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/Encapsulation.md
[EnvironmentVariables]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EnvironmentVariables.md
[Building]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
[BuildMatrix]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildMatrix.md
[WorkflowApplicationStartupAndHandshake]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Workflow/ApplicationStartupAndHandshake.md
