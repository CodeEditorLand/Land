<table>
	<tr>
		<td align="left" valign="middle">
			<h3 align="left">
				User Dotfile&#x2001;🏞️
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
	</tr>
</table>

---

# **User Dotfile** 🏞️

The `~/.fiddee/` tree, [`Land`][Land] 🏞️'s primary product-owned filesystem
domain.

[Back to Filesystem Footprint index](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint.md)

---

## Table of Contents 📑

1. [At a Glance](#at-a-glance)
2. [Cross-OS Resolution](#cross-os-resolution)
3. [Sub-Directory Map](#sub-directory-map)
4. [Extension Scan Overrides](#extension-scan-overrides)
5. [Extension Storage Roots](#extension-storage-roots)
6. [Compatibility Scan Roots](#compatibility-scan-roots)
7. [Lifecycle](#lifecycle)
8. [Open Questions](#open-questions)
9. [Related Documentation](#related-documentation)

---

## At a Glance 🗺️

`~/.fiddee/` is centralised by **one atom**, `FiddeeRoot::Fn` in `Rust`:

- `FiddeeRoot::Name::Const` is the single spelling of the leaf: `.fiddee`.
- Every [`Mountain`][Mountain] ⛰️ call site resolves sub-paths through this
  atom.
- [`Cocoon`][Cocoon] 🦋 does not resolve the dotfile itself;
  [`Mountain`][Mountain] ⛰️ supplies the storage and log roots through the
  extension-host init data.

| Source of truth                   | File                                                                                                   |
| --------------------------------- | ------------------------------------------------------------------------------------------------------ |
| `Rust`, [`Mountain`][Mountain] ⛰️ | `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/FiddeeRoot.rs`    |
| Constant                          | `FiddeeRoot::Name::Const = ".fiddee"`                                                                  |
| Product identity                  | `ProductDataFolderName = ".fiddee"` (identity string; the path atom above is the filesystem authority) |

```mermaid
graph LR
    C[Land call site] --> R[Mountain FiddeeRoot::Fn]
    R --> D[~/.fiddee root]
    D --> E[extensions / extensions.metadata.json]
    D --> W[workspaces / RecentlyOpened.json]
    D --> K[cache / extensions]
    D --> S[secrets.keys.json / sync/userdata.json]
```

---

## Cross-OS Resolution 🌐

The dotfile root resolves to the user's home directory with `.fiddee` appended.

| OS      | Resolves to                                                  |
| ------- | ------------------------------------------------------------ |
| macOS   | `$HOME/.fiddee/`, that is `/Users/<user>/.fiddee/`           |
| Linux   | `$HOME/.fiddee/`, that is `/home/<user>/.fiddee/`            |
| Windows | `%USERPROFILE%\.fiddee\`, that is `C:\Users\<user>\.fiddee\` |

Fallback order:

1. `dirs::home_dir()` is the primary resolver.
2. If it returns `None`, the code falls back to `$HOME`.
3. The next fallback is `$USERPROFILE`; Windows uses the latter.
4. A final fallback to a relative `.fiddee` keeps callers receiving a valid
   `PathBuf`.

---

## Sub-Directory Map 🗂️

| Path                                           | Producer                                                                                                                                                                                             | Purpose                                                                                                         |
| ---------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| `.fiddee/extensions/<publisher>.<name>-<ver>/` | `Element/Mountain/Configuration/Source/ExtensionManagement/VSIXInstaller/Install/InstallVSIX.rs`                                                                                                     | Primary user-extension root. VSIX archive extraction target. Sets executable bits through `HealExecutableBits`. |
| `.fiddee/cache/extensions/`                    | `Element/Mountain/Configuration/Source/ExtensionManagement/Gallery/API/Download/Download.rs`                                                                                                         | Downloaded VSIX cache for gallery installs.                                                                     |
| `.fiddee/extensions.metadata.json`             | `Element/Mountain/Configuration/Source/ExtensionManagement/Enablement/Metadata/Store/Path.rs`                                                                                                        | Extension enablement metadata keyed by extension identifier.                                                    |
| `.fiddee/workspaces/RecentlyOpened.json`       | `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/RecentlyOpened/Path.rs` and `.../ApplicationState/State/WorkspaceState/WorkSpaceDelta/PersistRecentlyOpened.rs` | Up to 50 most-recent workspace folder URIs with labels. Pretty-printed JSON.                                    |
| `.fiddee/secrets.keys.json`                    | `Element/Mountain/Configuration/Source/Environment/Language/SecretProvider/Keys_Path.rs`                                                                                                             | Index of extension secret key names. Values remain in the OS keyring.                                           |
| `.fiddee/sync/userdata.json`                   | `Element/Mountain/Configuration/Source/Environment/Workspace/SynchronizationProvider/SnapshotPath.rs`                                                                                                | Local Settings Sync snapshot envelope (`data`, `updatedAt`), written atomically through a sibling `.tmp` file.  |

Typical footprint after a few months of use:

- Dominated by extensions.
- Roughly 1 to 5 GB, depending on which language servers are installed.

---

## Extension Scan Overrides 🎛️

`Lodge` re-roots the user-extensions tree. The other scan keys add roots without
moving the storage trees.

| Variable | Effect                                                                                       | Default                         |
| -------- | -------------------------------------------------------------------------------------------- | ------------------------------- |
| `Lodge`  | Replaces the user-extensions root (`FiddeeRoot()/extensions`).                               | `~/.fiddee/extensions`          |
| `Extend` | Adds extra extension scan paths, `:`-separated on POSIX and `;`-separated on Windows.        | unset                           |
| `Probe`  | Adds one development extensions root.                                                        | unset                           |
| `Ship`   | Replaces the built-in extension source directory.                                            | executable-relative probe chain |
| `Skip`   | When `1` or `true`, skips all built-in scan paths while keeping user, `Extend`, and `Probe`. | unset                           |

- `Lodge`, `Extend`, and `Probe` apply only to extension scanning.
- They do **not** re-root the storage or log trees.
- See
  [`EnvironmentVariables.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint/EnvironmentVariables.md)
  for the full registry.

---

## Extension Storage Roots 🪞

[`Mountain`][Mountain] ⛰️ owns the extension-host storage roots and passes them
to [`Cocoon`][Cocoon] 🦋 through `LAND_INIT_DATA_FILE`. [`Cocoon`][Cocoon] 🦋
reads that file when it exists; the storage lives under the per-bundle app-data
tree, not inside the extension's own directory.

| Root              | Resolved by                                                                                                                            | Location                                            |
| ----------------- | -------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------- |
| Global storage    | `Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs` | `<app_data_dir>/<bundle>/User/globalStorage/`       |
| Workspace storage | same producer                                                                                                                          | `<app_data_dir>/<bundle>/User/workspaceStorage/`    |
| Extension logs    | same producer (`logsLocation` from `app_log_dir()`)                                                                                    | `app_log_dir` for the bundle                        |
| Fallback storage  | `Element/Cocoon/Source/Protocol/InitData/Function/Product/BuildInitData.ts`                                                            | `LAND_STORAGE_HOME` or `<tmp>/land-exthost-storage` |
| Fallback logs     | same producer                                                                                                                          | `LAND_LOGS_DIR` or `<tmp>/land-exthost-logs`        |

- The `LAND_INIT_DATA_FILE` branch is the normal path: [`Mountain`][Mountain] ⛰️
  writes the init-data file and passes its path to [`Cocoon`][Cocoon] 🦋.
- The fallback branch creates `globalStorage`, `workspaceStorage`, and the logs
  directory under the temporary defaults.
- Extension bundles under `.fiddee/extensions/` hold code and assets; their
  persistent state lives under the app-data storage roots above.

---

## Compatibility Scan Roots 🦴

Some user roots are scanned but never written by the runtime.

| Path                                             | Status                                  | Producer                                                                           |
| ------------------------------------------------ | --------------------------------------- | ---------------------------------------------------------------------------------- |
| `~/.land/extensions/`                            | read-only scan, never written, additive | `Element/Mountain/Configuration/Source/Binary/Host/Extension/ScanPathConfigure.rs` |
| `~/.fiddee/extensions/`, `~/.vscode/extensions/` | build-time manifest scan only           | `Element/Rest/Configuration/Source/Extension/Manifest/Fn.rs`                       |

- `ScanPathConfigure` adds `~/.land/extensions/` when that directory exists.
- `IsUserExtensionScanPath` recognises it as a user scan path.
- **Read-only:** new VSIX installs land under `~/.fiddee/extensions/`, never in
  the compatibility roots.
- [`Rest`][Rest] ⛱️'s build-time manifest derivation also reads `~/.land`,
  `~/.fiddee`, and `~/.vscode` user roots to collect extension manifests.
- Existing installs in `~/.land/extensions/` are still scanned and activated
  until the user, or a migration step, moves them.

The compatibility paths are documented because:

1. Existing installs can live there. Removing the scan would hide them.
2. Cleanup recipes targeting only `~/.fiddee/` will miss them.

Retirement plan, deferred: a one-shot migration that moves
`~/.land/extensions/*` to `~/.fiddee/extensions/`, then removes the scan path.

---

## Lifecycle 📅

- **First boot:** `FiddeeRoot::Fn()` is resolved lazily. Sub-paths are created
  on first use, for example the first gallery install creates
  `.fiddee/cache/extensions/`.
- **Extension install:** `InstallVSIX` extracts archives to
  `.fiddee/extensions/<id>/`. It then runs `HealExecutableBits` on `bin/`,
  `server/`, `tools/`, and other directories to promote `0o644` to `0o755` on
  ELF, Mach-O, and shebang files.
- **Extension activation:** [`Mountain`][Mountain] ⛰️ supplies
  `globalStorageHome`, `workspaceStorageHome`, and `logsLocation` in the init
  data. [`Cocoon`][Cocoon] 🦋 passes them to the vanilla extension host; the
  extension bundle directory is not used for storage.
- **Recently-opened update:** `PersistRecentlyOpened` updates
  `.fiddee/workspaces/RecentlyOpened.json` whenever a workspace folder is added.
  Entries are deduped by URI, truncated to 50, and pretty-printed.
- **Enablement metadata:** extension enable/disable state persists in
  `.fiddee/extensions.metadata.json`.
- **Secrets:** secret values go to the OS keyring; key names are recorded in
  `.fiddee/secrets.keys.json`.
- **Sync snapshot:** `PushUserData` writes `.fiddee/sync/userdata.json` through
  a staging file and rename.

---

## Open Questions ❓

- The path atom resolves `.fiddee`, while the product identity carries
  `ProductDataFolderName = ".fiddee"`. The atom is the filesystem authority; the
  identity string is display metadata. Keeping those two spellings aligned is an
  open naming question.
- [`Air`][Air] 🪁 uses `<config_dir>/FIDDEE/` and `<data_local_dir>/FIDDEE/` for
  its daemon state and update backups, while [`Mountain`][Mountain] ⛰️ uses
  `~/.fiddee/`. See section [Air][Air] 🪁 of
  [`PerElement.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint/PerElement.md)
  for the divergence.

---

## Related Documentation 📚

- [`PlatformPaths.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint/PlatformPaths.md) -
  per-OS Library / XDG / AppData paths that coexist with `~/.fiddee/`.
- [`PerElement.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint/PerElement.md) -
  which Element writes which sub-path.
- [`EnvironmentVariables.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint/EnvironmentVariables.md) -
  `Lodge`, `Extend`, `Probe`, `Ship`, `Skip`, `LAND_STORAGE_HOME`, and
  `LAND_LOGS_DIR`.
- [`Cleanup.md`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/FilesystemFootprint/Cleanup.md) -
  per-OS recipes that include `~/.fiddee/`.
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
