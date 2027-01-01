<table>
	<tr>
		<td align="left" valign="middle">
			<h3 align="left">
				Platform Paths&#x2001;🖥️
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

# **Platform Paths** 🖥️

OS-specific resolution for every per-bundle, OS-managed, and temp-directory path
[`Land`][Land] 🏞️ touches.

[Back to Filesystem Footprint index][FilesystemFootprint]

---

## Table of Contents 📑

1. [Resolution Rule](#resolution-rule)
2. [macOS Layout](#macos-layout)
3. [Linux Layout](#linux-layout)
4. [Windows Layout](#windows-layout)
5. [User-Dotfile Resolution (cross-OS)](#user-dotfile-resolution-cross-os)
6. [Foreign-Tool Directories Land Creates](#foreign-tool-directories-land-creates)
7. [In-Tree Build Artefacts](#in-tree-build-artefacts)
8. [Related Documentation](#related-documentation)

---

## Resolution Rule 📐

What the resolution rule does:

- It maps a single logical path request onto the correct OS-native directory.
- No call site in [`Land`][Land] 🏞️ ever hard-codes `~/Library`,
  `~/.local/share`, or `%APPDATA%`.

All per-bundle paths flow through `Tauri`'s `PathResolver`, which delegates to
the `dirs` crate. Three helpers do almost all the work.

| Helper                      | macOS                                     | Linux                                                | Windows                                                        |
| --------------------------- | ----------------------------------------- | ---------------------------------------------------- | -------------------------------------------------------------- |
| `app_data_dir()`            | `$HOME/Library/Application Support/<id>/` | `$XDG_DATA_HOME/<id>/` or `$HOME/.local/share/<id>/` | `%APPDATA%\<id>\` (`C:\Users\<user>\AppData\Roaming\<id>\`)    |
| `app_config_dir()`          | `$HOME/Library/Application Support/<id>/` | `$XDG_CONFIG_HOME/<id>/` or `$HOME/.config/<id>/`    | `%APPDATA%\<id>\`                                              |
| `app_cache_dir()`           | `$HOME/Library/Caches/<id>/`              | `$XDG_CACHE_HOME/<id>/` or `$HOME/.cache/<id>/`      | `%LOCALAPPDATA%\<id>\` (`C:\Users\<user>\AppData\Local\<id>\`) |
| `app_log_dir()`             | `$HOME/Library/Logs/<id>/`                | `$XDG_DATA_HOME/<id>/logs/`                          | `%LOCALAPPDATA%\<id>\logs\`                                    |
| `temp_dir()` via `std::env` | `$TMPDIR` (`/var/folders/<XX>/T/`)        | `/tmp/`                                              | `%TEMP%` (`C:\Users\<user>\AppData\Local\Temp\`)               |

`<id>` is whichever per-profile `Tauri` bundle identifier the build emits. See
section The Bundle-Identifier Story of the master
[`FilesystemFootprint.md`][FilesystemFootprint] for examples.

macOS folds `app_data_dir` and `app_config_dir` into the same location. Linux
and Windows split them.

### Per-Platform Summary 🗺️

One row per platform, with the root used for each path family.

| Platform | Data root                                            | Config root                                       | Cache root                                      | Log root                    | Temp root | Webview storage                      | Status                                               |
| -------- | ---------------------------------------------------- | ------------------------------------------------- | ----------------------------------------------- | --------------------------- | --------- | ------------------------------------ | ---------------------------------------------------- |
| macOS    | `$HOME/Library/Application Support/<id>/`            | same as data                                      | `$HOME/Library/Caches/<id>/`                    | `$HOME/Library/Logs/<id>/`  | `$TMPDIR` | `~/Library/WebKit/<bundle>/`         | fully supported, primary development target          |
| Linux    | `$XDG_DATA_HOME/<id>/` or `$HOME/.local/share/<id>/` | `$XDG_CONFIG_HOME/<id>/` or `$HOME/.config/<id>/` | `$XDG_CACHE_HOME/<id>/` or `$HOME/.cache/<id>/` | `$XDG_DATA_HOME/<id>/logs/` | `/tmp/`   | `~/.local/share/<bundle>/`           | partial; webview-storage paths differ from WKWebView |
| Windows  | `%APPDATA%\<id>\`                                    | `%APPDATA%\<id>\`                                 | `%LOCALAPPDATA%\<id>\`                          | `%LOCALAPPDATA%\<id>\logs\` | `%TEMP%`  | `%LOCALAPPDATA%\<bundle>\EBWebView\` | pending; not smoke-tested                            |

```mermaid
graph TB
    L[Logical path request] --> T[Tauri PathResolver]
    T --> D[dirs crate]
    D --> OS{Operating system}
    OS -->|macOS| MA[Application Support / Caches / Logs]
    OS -->|Linux| LI[XDG data / config / cache]
    OS -->|Windows| WI[APPDATA / LOCALAPPDATA]
    MA --> W[Webview-managed state]
    LI --> W
    WI --> W
    OS -->|fallback| TM[std::env::temp_dir]
```

`Element/Mountain/Configuration/Source/IPC/DevLog/Sink/WriteToFile/ResolveLogDirectory.rs`:

```rust
(match AppDataPrefix::Fn() {
	Some(Prefix) => PathBuf::from(Prefix).join("logs"),

	None => std::env::temp_dir().join("land-editor-logs"),
})
.join(Stamp)
```

> [!NOTE]
>
> `AppDataPrefix` scans the macOS app-support root for a `land.editor.*mountain`
> directory. On Linux and Windows that macOS-style base directory is normally
> absent, so the lookup resolves `None` and the [`Mountain`][Mountain] ⛰️ dev log
> uses the `<tmp>/land-editor-logs` fallback there.

---

## macOS Layout 🍎

What the macOS layout does:

- It places [`Land`][Land] 🏞️ state under the three Cocoa library roots.
- `Application Support` holds data and config.
- `Caches` holds disposable bytes.
- `Logs` receives extension-host logs through `app_log_dir`.

> [!NOTE]
>
> Status: fully supported, primary development target.

### Per-bundle paths (Tauri-resolved) 📦

| Path                                                                               | Helper          | Producer                                                                                                                               | Purpose                                                                                                       |
| ---------------------------------------------------------------------------------- | --------------- | -------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------- |
| `~/Library/Application Support/<bundle>/machine-id.txt`                            | `app_data_dir`  | `Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/Identity/GetOrGenerateMachineID.rs`                        | Stable per-install UUID surfaced as `vscode.env.machineId`. Created once with `Uuid::new_v4()` and persisted. |
| `~/Library/Application Support/<bundle>/User/settings.json`                        | `app_data_dir`  | `Element/Common/Configuration/Source/Domain/Profile/Layout/Table/Files.rs`                                                             | User settings, seeded with `{}`.                                                                              |
| `~/Library/Application Support/<bundle>/User/keybindings.json`                     | `app_data_dir`  | same seeder                                                                                                                            | Keybinding overrides, seeded with `[]`.                                                                       |
| `~/Library/Application Support/<bundle>/User/tasks.json`                           | `app_data_dir`  | same seeder                                                                                                                            | Tasks definitions, seeded with `{}`.                                                                          |
| `~/Library/Application Support/<bundle>/User/extensions.json`                      | `app_data_dir`  | same seeder                                                                                                                            | Extension recommendations, seeded with `[]`.                                                                  |
| `~/Library/Application Support/<bundle>/User/mcp.json`                             | `app_data_dir`  | same seeder                                                                                                                            | MCP server registry, seeded with `{}`.                                                                        |
| `~/Library/Application Support/<bundle>/User/globalStorage/`                       | `app_data_dir`  | `Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs` | Extension-host global storage root (`globalStorageHome`).                                                     |
| `~/Library/Application Support/<bundle>/User/globalStorage/global.json`            | `app_data_dir`  | `Element/Common/Configuration/Source/Domain/Profile/Layout/File/GlobalStateFile.rs`                                                    | Global memento file.                                                                                          |
| `~/Library/Application Support/<bundle>/User/globalStorage.json`                   | `app_data_dir`  | `Element/Mountain/Configuration/Source/ApplicationState/Internal/PathResolution.rs`                                                    | Global-scope memento storage file.                                                                            |
| `~/Library/Application Support/<bundle>/User/workspaceStorage/`                    | `app_data_dir`  | `Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs` | Extension-host workspace storage root (`workspaceStorageHome`).                                               |
| `~/Library/Application Support/<bundle>/User/workspaceStorage/<id>/storage.json`   | `app_data_dir`  | `Element/Mountain/Configuration/Source/ApplicationState/Internal/PathResolution.rs`                                                    | Per-workspace memento storage.                                                                                |
| `~/Library/Application Support/<bundle>/User/workspaceStorage/vscode-chat-images/` | `app_data_dir`  | `Element/Common/Configuration/Source/Domain/Profile/Layout/Table/Dirs.rs`                                                              | Chat-image scratch storage.                                                                                   |
| `~/Library/Application Support/<bundle>/User/extensions/`                          | `app_data_dir`  | same directory table                                                                                                                   | Per-profile extension directory seeded under userdata.                                                        |
| `~/Library/Application Support/<bundle>/User/profiles/__default__profile__/`       | `app_data_dir`  | same directory table                                                                                                                   | Default profile directory.                                                                                    |
| `~/Library/Application Support/<bundle>/User/snippets/`                            | `app_data_dir`  | same directory table                                                                                                                   | User-defined snippets.                                                                                        |
| `~/Library/Application Support/<bundle>/User/prompts/`                             | `app_data_dir`  | same directory table                                                                                                                   | Saved chat prompts.                                                                                           |
| `~/Library/Application Support/<bundle>/User/caches/`                              | `app_data_dir`  | same directory table                                                                                                                   | Per-profile caches.                                                                                           |
| `~/Library/Application Support/<bundle>/CachedConfigurations/...`                  | `app_data_dir`  | same directory table                                                                                                                   | Computed defaults overlay cache.                                                                              |
| `~/Library/Application Support/<bundle>/Backups/<workspaceID>/`                    | `app_data_dir`  | `Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/Sandbox/ConstructSandboxConfiguration.rs`                  | Sandbox configuration backup path.                                                                            |
| `~/Library/Application Support/<bundle>/logs/<stamp>/Mountain.dev.log`             | `app_data_dir`  | `Element/Mountain/Configuration/Source/IPC/DevLog/Sink/WriteToFile.rs`                                                                 | Per-session `Rust`-side dev log. Not pruned today.                                                            |
| `~/Library/Application Support/<bundle>/logs/<stamp>/window1/output_*`             | `app_data_dir`  | Workbench `LogService`                                                                                                                 | Per-window workbench-side log files.                                                                          |
| `~/Library/Caches/<bundle>/`                                                       | `app_cache_dir` | `Tauri` runtime plus webview asset caches                                                                                              | 200+ MB after a few sessions. Not pruned by the app.                                                          |
| `~/Library/Logs/<bundle>/`                                                         | `app_log_dir`   | `Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs` | Extension-host logs (`logsLocation`).                                                                         |

Producers above resolve to the following files in the [`Mountain`][Mountain] ⛰️
Element:

- [`Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/Identity/GetOrGenerateMachineID.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/ProcessManagement/InitializationData/Identity/GetOrGenerateMachineID.rs)
- [`Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Dirs/Resolve.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Binary/Main/AppLifecycle/Dirs/Resolve.rs)
- [`Element/Mountain/Configuration/Source/Environment/Transport/StorageProvider/Events/UpdateStorageValueInternal.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Environment/Transport/StorageProvider/Events/UpdateStorageValueInternal.rs)
- [`Element/Mountain/Configuration/Source/IPC/DevLog/Sink/WriteToFile/ResolveLogDirectory.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/IPC/DevLog/Sink/WriteToFile/ResolveLogDirectory.rs)

`Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/Identity/GetOrGenerateMachineID.rs`:

```rust
let machine_id_path = app_data_dir.join("machine-id.txt");
let new_machine_id = Uuid::new_v4().to_string();
```

> [!NOTE]
>
> The identifier is written once into `app_data_dir` and re-read on every later
> boot, which is why deleting that one file re-identifies the install.

### OS-managed paths (created by macOS / WKWebView, not by Land code) 🔒

What these paths do:

- They hold state the operating system writes on [`Land`][Land] 🏞️'s behalf.
- That state covers window restoration, webview storage, and crash reports.
- [`Land`][Land] 🏞️ creates or prunes none of it itself.

| Path                                                     | Owner                   | Purpose                                                                                            |
| -------------------------------------------------------- | ----------------------- | -------------------------------------------------------------------------------------------------- |
| `~/Library/Preferences/<bundle>.plist`                   | macOS NSUserDefaults    | Window position, recent docs, `Tauri`-set defaults. Cocoa-managed binary plist.                    |
| `~/Library/WebKit/<bundle>/`                             | `WKWebView`             | Webview localStorage, IndexedDB, ServiceWorker caches. 50 to 400 MB typical.                       |
| `~/Library/HTTPStorages/<bundle>/`                       | URLSession              | HTTP cookies and credentials when URLSession is used. Empty if the webview handles all networking. |
| `~/Library/Saved Application State/<bundle>.savedState/` | AppKit                  | Window restoration data when `NSQuitAlwaysKeepsWindows` is enabled.                                |
| `~/Library/Logs/DiagnosticReports/<bundle>*.crash`       | macOS diagnostic engine | Crash reports, system-managed, written on crash only.                                              |

### Temp-dir writes (macOS) 🧹

What the temp-dir writes do:

- They stage short-lived scratch files outside the per-bundle tree.
- Those files are a short-lived `.zshrc`, an extension-host socket, and fallback
  storage or log roots.

`std::env::temp_dir()` resolves to `$TMPDIR`, a per-user `/var/folders/<XX>/T/`
directory.

| Path                                                          | Producer                                                                                                    | Lifetime                                                                                                                                                                       |
| ------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `$TMPDIR/land-zsh-integration-<pid>/.zshrc`                   | `Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/Computation/Compute.rs`                 | Per integrated-terminal zsh launch. Process-scoped name, but the file lingers after the shell exits. macOS sweeps `$TMPDIR` infrequently; the user accumulates one per launch. |
| `$TMPDIR/land-exthost-<stamp>-<prefix>.sock`                  | `Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs` | Per [`Cocoon`][Cocoon] 🦋 session on Unix; the Windows equivalent is a named pipe. Removed when [`Cocoon`][Cocoon] cleans up its listener.                                         |
| `$TMPDIR/land-exthost-storage/`, `$TMPDIR/land-exthost-logs/` | `Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts`                                 | Fallback only, when `LAND_INIT_DATA_FILE` is absent.                                                                                                                           |
| `$TMPDIR/land-editor-logs/<stamp>/`                           | `Element/Mountain/Configuration/Source/IPC/DevLog/Sink/WriteToFile/ResolveLogDirectory.rs`                  | Fallback only, when `AppDataPrefix::Fn()` resolves no bundle identifier.                                                                                                       |

`Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/Computation/Compute.rs`:

```rust
let TmpDir = std::env::temp_dir()
	.join(format!("land-zsh-integration-{}", std::process::id()));
```

> [!NOTE]
>
> The directory name carries the PID, so each zsh terminal launch leaves its own
> copy behind rather than reusing one. Setting `LAND_SHELL_INTEGRATION=0`
> disables the shell-integration path.

---

## Linux Layout 🐧

What the Linux layout does:

- It splits [`Land`][Land] 🏞️ state across the XDG base directories.
- Data, config, and cache land in three separate trees instead of macOS's single
  `Application Support` root.

> [!NOTE]
>
> Status: partial. `Tauri`'s path resolver works; webview-storage paths differ
> from the WKWebView equivalents.

### Per-bundle paths (Tauri-resolved) 📦

`<XDG_*>` defaults are respected. Otherwise the `dirs` crate falls back to the
freedesktop.org base-directory spec.

| Path                                                                            | Helper           | Producer                                                                                                                               | Purpose                                                         |
| ------------------------------------------------------------------------------- | ---------------- | -------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------- |
| `~/.local/share/<bundle>/machine-id.txt`                                        | `app_data_dir`   | `Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/Identity/GetOrGenerateMachineID.rs`                        | Same content as macOS, different location.                      |
| `~/.local/share/<bundle>/User/{settings,keybindings,tasks,extensions,mcp}.json` | `app_data_dir`   | `Element/Common/Configuration/Source/Domain/Profile/Layout/Table/Files.rs`                                                             | Workbench userdata defaults.                                    |
| `~/.local/share/<bundle>/User/globalStorage/`                                   | `app_data_dir`   | `Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs` | Extension-host global storage root.                             |
| `~/.local/share/<bundle>/User/workspaceStorage/<id>/storage.json`               | `app_data_dir`   | `Element/Mountain/Configuration/Source/ApplicationState/Internal/PathResolution.rs`                                                    | Per-workspace memento storage.                                  |
| `~/.local/share/<bundle>/User/globalStorage.json`                               | `app_data_dir`   | same producer                                                                                                                          | Global-scope memento storage file.                              |
| `~/.local/share/<bundle>/Backups/<workspaceID>/`                                | `app_data_dir`   | `Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/Sandbox/ConstructSandboxConfiguration.rs`                  | Sandbox configuration backup path.                              |
| `~/.local/share/<bundle>/logs/<stamp>/window1/output_*`                         | `app_data_dir`   | Workbench `LogService`                                                                                                                 | Per-window workbench logs.                                      |
| `~/.local/share/<bundle>/logs/`                                                 | `app_log_dir`    | `Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs` | Extension-host logs (`logsLocation`).                           |
| `~/.config/<bundle>/`                                                           | `app_config_dir` | `Element/Mountain/Configuration/Source/Environment/Workspace/ConfigurationProvider/UpdateValue/UpdateConfigurationValue.rs`            | Settings writes; keybindings flow through the same config root. |
| `~/.cache/<bundle>/`                                                            | `app_cache_dir`  | `Tauri` runtime plus webview asset caches                                                                                              | Webview cache equivalent.                                       |

The config resolver is
[`Element/Mountain/Configuration/Source/Environment/Workspace/ConfigurationProvider/`](https://github.com/CodeEditorLand/Mountain/tree/Current/Configuration/Source/Environment/Workspace/ConfigurationProvider)
in the [`Mountain`][Mountain] ⛰️ Element.

```sh
XDG_DATA_HOME=~/.local/share ls ~/.local/share/<bundle>/logs/
```

> [!NOTE]
>
> Overriding `XDG_DATA_HOME` relocates the whole data tree, logs included,
> without any change to [`Land`][Land] 🏞️.

> [!NOTE]
>
> `AppDataPrefix` scans the macOS app-support path, so in normal Linux use the
> [`Mountain`][Mountain] ⛰️ dev log lands at
> `/tmp/land-editor-logs/<stamp>/Mountain.dev.log` unless `TMPDIR` overrides it.

### OS-managed paths (Linux) 🔒

What these paths do:

- They carry desktop-environment and distro state.
- That state covers WebKitGTK storage, dconf window state, and coredumps.
- [`Land`][Land] 🏞️ reads about them but never manages them.

| Path                               | Owner                      | Purpose                                                                                                     |
| ---------------------------------- | -------------------------- | ----------------------------------------------------------------------------------------------------------- |
| `~/.local/share/<bundle>/`         | WebKitGTK, `Tauri` default | Webview localStorage / IndexedDB. Layout matches `app_data_dir` and lives inside the same per-bundle tree.  |
| `~/.config/<bundle>/dconf` if used | GNOME settings backend     | `Tauri` does not write here today, but some Linux desktops persist window state via dconf.                  |
| Crash reports                      | systemd-coredump / apport  | Vary by distro, such as `~/.cache/abrt/` or `/var/lib/systemd/coredump/`. Not [`Land`][Land] 🏞️-controlled. |

### Temp-dir writes (Linux) 🧹

What the temp-dir writes do:

- They use the same scratch producers as macOS.
- They live under a system-swept `/tmp`.

`std::env::temp_dir()` resolves to `/tmp/`, unless `$TMPDIR` overrides it.

| Path                                                    | Producer                                                                                                    | Note                                                                          |
| ------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| `/tmp/land-zsh-integration-<pid>/.zshrc`                | `Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/Computation/Compute.rs`                 | systemd-tmpfiles sweeps `/tmp` on boot, so leakage is less severe than macOS. |
| `/tmp/land-exthost-<stamp>-<prefix>.sock`               | `Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Launch/BuildCocoonEnvironment.rs` | Per-session Unix socket; removed on [`Cocoon`][Cocoon] 🦋 cleanup.              |
| `/tmp/land-exthost-storage/`, `/tmp/land-exthost-logs/` | `Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts`                                 | Fallback only when `LAND_INIT_DATA_FILE` is absent.                           |
| `/tmp/land-editor-logs/<stamp>/`                        | `Element/Mountain/Configuration/Source/IPC/DevLog/Sink/WriteToFile/ResolveLogDirectory.rs`                  | Fallback for the [`Mountain`][Mountain] ⛰️ dev log.                             |

---

## Windows Layout 🪟

What the Windows layout does:

- It routes roaming state to `%APPDATA%`.
- It routes machine-local caches to `%LOCALAPPDATA%`.
- It follows the two `FOLDERID_*` roots the `dirs` crate queries.

> [!WARNING]
>
> Status: pending. The `dirs` crate paths and `Tauri` `PathResolver` are
> documented here for completeness, but the editor has not been smoke-tested on
> Windows. Treat the table as a forward-looking reference; expect minor drift
> when the platform target lands.

### Per-bundle paths (Tauri-resolved) 📦

| Path                                                                       | Helper          | Notes                                                                                                 |
| -------------------------------------------------------------------------- | --------------- | ----------------------------------------------------------------------------------------------------- |
| `%APPDATA%\<bundle>\machine-id.txt`                                        | `app_data_dir`  | `dirs` resolves to `FOLDERID_RoamingAppData`, that is `C:\Users\<user>\AppData\Roaming\<bundle>\`.    |
| `%APPDATA%\<bundle>\User\{settings,keybindings,tasks,extensions,mcp}.json` | `app_data_dir`  | Same JSON shape as macOS / Linux.                                                                     |
| `%APPDATA%\<bundle>\User\globalStorage\`                                   | `app_data_dir`  | Extension-host global storage root.                                                                   |
| `%APPDATA%\<bundle>\User\workspaceStorage\<id>\storage.json`               | `app_data_dir`  | Per-workspace memento storage.                                                                        |
| `%APPDATA%\<bundle>\User\globalStorage.json`                               | `app_data_dir`  | Global-scope memento storage file.                                                                    |
| `%APPDATA%\<bundle>\Backups\<workspaceID>\`                                | `app_data_dir`  | Sandbox configuration backup path.                                                                    |
| `%APPDATA%\<bundle>\logs\<stamp>\window1\output_*`                         | `app_data_dir`  | Per-window workbench logs.                                                                            |
| `%LOCALAPPDATA%\<bundle>\`                                                 | `app_cache_dir` | `FOLDERID_LocalAppData`, that is `C:\Users\<user>\AppData\Local\<bundle>\`. `Tauri` / webview caches. |
| `%LOCALAPPDATA%\<bundle>\logs\`                                            | `app_log_dir`   | Extension-host logs (`logsLocation`).                                                                 |

> [!NOTE]
>
> `AppDataPrefix` scans the macOS app-support root only. On Windows the
> [`Mountain`][Mountain] ⛰️ dev log uses
> `%TEMP%\land-editor-logs\<stamp>\Mountain.dev.log`.

### OS-managed paths (Windows) 🔒

What these paths do:

- They hold WebView2 browser storage.
- They hold registry-backed window state.
- They hold Windows Error Reporting minidumps.

| Path                                      | Owner                   | Purpose                                                                                                        |
| ----------------------------------------- | ----------------------- | -------------------------------------------------------------------------------------------------------------- |
| `%LOCALAPPDATA%\<bundle>\EBWebView\`      | WebView2                | Edge WebView2 storage: cookies, IndexedDB, localStorage, ServiceWorker caches. Equivalent of `Library/WebKit`. |
| `HKCU\Software\<bundle>\`                 | Windows Registry        | `Tauri` / Cocoa-equivalent default storage. The app may write window state here.                               |
| `%LOCALAPPDATA%\CrashDumps\<bundle>*.dmp` | Windows Error Reporting | Minidump destination on crash.                                                                                 |

### Temp-dir writes (Windows) 🧹

What the temp-dir writes do:

- They mirror the macOS scratch set under `%TEMP%`.
- The zsh producer is effectively dormant.

`std::env::temp_dir()` resolves to `%TEMP%`, that is
`C:\Users\<user>\AppData\Local\Temp\`.

| Path                                                        | Producer                                                                                    | Note                                                                                                  |
| ----------------------------------------------------------- | ------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| `%TEMP%\land-zsh-integration-<pid>\.zshrc`                  | `Element/Mountain/Configuration/Source/Environment/Runtime/Terminal/Computation/Compute.rs` | No-op on Windows in practice; the zsh-integration path only triggers when the user opens a zsh shell. |
| `%TEMP%\land-exthost-storage\`, `%TEMP%\land-exthost-logs\` | `Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts`                 | Fallback only when `LAND_INIT_DATA_FILE` is absent.                                                   |
| `%TEMP%\land-editor-logs\<stamp>\`                          | `Element/Mountain/Configuration/Source/IPC/DevLog/Sink/WriteToFile/ResolveLogDirectory.rs`  | Fallback for the [`Mountain`][Mountain] ⛰️ dev log.                                                     |

---

## User-Dotfile Resolution (cross-OS) 🏞️

What dotfile resolution does:

- It expands `~/.fiddee/` to the caller's home directory identically on all
  three platforms.
- No OS-specific branch is needed.

The `~/.fiddee/` tree resolves the same way on every OS. See
[`UserDotfile.md`][FilesystemFootprintUserDotfile] for the table.

| OS      | Resolves to                |
| ------- | -------------------------- |
| macOS   | `/Users/<user>/.fiddee/`   |
| Linux   | `/home/<user>/.fiddee/`    |
| Windows | `C:\Users\<user>\.fiddee\` |

`~/.land/extensions/`, the compatibility scan root, follows the same convention.

---

## Foreign-Tool Directories Land Creates 🌐

What this startup step does:

- It pre-creates two directories owned by other tools when the matching toggle
  is enabled.
- VS Code's startup `stat` probes then find them and stop logging errors.

`Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Dirs/Resolve.rs`
pre-creates the enabled entries from
`Element/Mountain/Configuration/Generated/Rest/AgentDirectories.rs`. Cross-OS:

| Path                 | macOS                            | Linux                           | Windows                            |
| -------------------- | -------------------------------- | ------------------------------- | ---------------------------------- |
| `~/.claude/agents/`  | `/Users/<user>/.claude/agents/`  | `/home/<user>/.claude/agents/`  | `C:\Users\<user>\.claude\agents\`  |
| `~/.copilot/agents/` | `/Users/<user>/.copilot/agents/` | `/home/<user>/.copilot/agents/` | `C:\Users\<user>\.copilot\agents\` |

[`Land`][Land] 🏞️ does not write to either path; it only runs `mkdir -p`. The
`Create` flag on each row is gated by the `AgentClaude` and `AgentCopilot`
toggles in `Common::Agent::Directory`. Candidate for tier-gating: see [section G
of `Encapsulation.md`][FilesystemFootprintEncapsulation].

`Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Dirs/Resolve.rs`:

```rust
for Entry in crate::AgentDirectories::Creatable() {
	Dirs.push(HomeDir.join(Entry.Path));
}
```

> [!NOTE]
>
> Both entries are members of the same `Dirs` array that a single
> `create_dir_all` loop walks at boot. The source comment records that they are
> created to avoid `stat` errors.

---

## In-Tree Build Artefacts 🛠️

What the build artefacts do:

- They hold compiler and bundler output inside the checkout.
- None of these paths belong to a user install.

Cross-OS, not part of the user-install footprint:

| Path                                          | Purpose                                                                                     |
| --------------------------------------------- | ------------------------------------------------------------------------------------------- |
| `Element/Mountain/Target/`                    | `Rust` build output. Hundreds of MB to several GB per profile.                              |
| `Element/Sky/Target/`                         | Astro / `Vite` build output, workbench and webview assets.                                  |
| `Element/Rest/Target/`                        | Compiled VS Code tree and the `extensions.manifest.json` produced by `Rest server`.         |
| `Element/Mountain/Target/<profile>/.../*.app` | Built bundle. `Maintain Script Sign` re-signs in place.                                     |
| `Element/<Other>/Target/`                     | Per-Element `TypeScript` or `Rust` compile output.                                          |
| `Element/Mountain/Cargo.toml`                 | Manifest rewritten during builds; a `.Backup` residue file may sit beside it after a crash. |

Re-signing is `Maintain Script Sign` in this repository. The `Target/` trees
belong to the Elements that produce them.

```sh
du -sh Element/Mountain/Target Element/Sky/Target
```

> [!TIP]
>
> Run this before reporting a disk-usage problem; the checkout is usually larger
> than the installed footprint.

---

## Related Documentation 📚

- [`UserDotfile.md`][FilesystemFootprintUserDotfile] - the `~/.fiddee/` tree,
  cross-OS.
- [`PerElement.md`][FilesystemFootprintPerElement] - which Element writes which
  path.
- [`Cleanup.md`][FilesystemFootprintCleanup] - per-OS cleanup recipes.
- [`EnvironmentVariables.md`][FilesystemFootprintEnvironmentVariables] -
  path-shaping env vars.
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
[FilesystemFootprint]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint.md
[FilesystemFootprintUserDotfile]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/UserDotfile.md
[FilesystemFootprintEncapsulation]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/Encapsulation.md
[FilesystemFootprintPerElement]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/PerElement.md
[FilesystemFootprintCleanup]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/Cleanup.md
[FilesystemFootprintEnvironmentVariables]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/EnvironmentVariables.md
