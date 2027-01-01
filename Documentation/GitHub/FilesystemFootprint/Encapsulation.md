<table>
	<tr>
		<td align="left" valign="middle">
			<h3 align="left">
				Encapsulation Directions&#x2001;🚧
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

# **Encapsulation Directions** 🚧

Potential refactors that would shrink [`Land`][Land] 🏞️'s filesystem footprint,
simplify cleanup, or unblock versioning.

- Each option is feasible because both [`Land`][Land] 🏞️ and the bundled VS Code
  dependency are ours to modify.
- None are decided plans.
- All should be costed against [`PerElement.md`][FilesystemFootprintPerElement]
  and [`PlatformPaths.md`][FilesystemFootprintPlatformPaths] before
  implementation.

[Back to Filesystem Footprint index][FilesystemFootprint]

---

## Table of Contents 📑

1. [At-a-Glance Roadmap](#at-a-glance-roadmap)
2. [A. Single Product Root (`~/.fiddee/<profile>/`)](#a-single-product-root-fiddeeprofile)
3. [B. Stable Short Bundle Identifier](#b-stable-short-bundle-identifier)
4. [C. Log Rotation and Retention](#c-log-rotation-and-retention)
5. [D. Versioned Userdata Schema](#d-versioned-userdata-schema)
6. [E. Tier Parity for Every Location](#e-tier-parity-for-every-location)
7. [F. Self-Uninstall Command](#f-self-uninstall-command)
8. [G. Foreign-Tool Probe Tier-Gate](#g-foreign-tool-probe-tier-gate)
9. [H. FIDDEE Root Reconciliation (`Air` vs `Mountain`)](#h-fiddee-root-reconciliation-air-vs-mountain)
10. [I. OS Keychain Enumeration](#i-os-keychain-enumeration)
11. [Sequencing Suggestion](#sequencing-suggestion)
12. [Versioning Sketch](#versioning-sketch)
13. [Related Documentation](#related-documentation)

---

## At-a-Glance Roadmap 🗺️

| ID  | Direction                                                                 | Effort | Impact                                             | Risk                             |
| --- | ------------------------------------------------------------------------- | ------ | -------------------------------------------------- | -------------------------------- |
| A   | Single product root (`~/.fiddee/<profile>/`)                              | L      | One-line uninstall                                 | `Tauri` / `WKWebView` sandboxing |
| B   | Stable short bundle identifier                                            | M      | Eliminates per-profile path explosion              | Existing-install migration       |
| C   | Log rotation + retention                                                  | S      | Bounds disk growth from `Trace=`                   | Low                              |
| D   | Versioned userdata schema                                                 | M      | Safe forward / backward migrations                 | Low                              |
| E   | Tier parity for every location                                            | S      | Portable / sandboxed installs                      | Low                              |
| F   | Self-uninstall command                                                    | S      | One-step user-facing cleanup                       | Low                              |
| G   | Foreign-tool probe tier-gate                                              | S      | Stops creating `.claude/agents`, `.copilot/agents` | Low                              |
| H   | FIDDEE root reconciliation ([`Air`][Air] 🪁 vs [`Mountain`][Mountain] ⛰️) | M      | One product root across daemon + editor            | [`Air`][Air] daemon migration    |
| I   | OS keychain enumeration                                                   | M      | Cleanup recipes can clear secrets too              | Per-OS API surface               |

Effort legend:

- `S` means at most one day.
- `M` means one to five days.
- `L` means one to two weeks.

```mermaid
graph LR
    A[A single product root] --> B[B stable identifier]
    A --> C[C log rotation]
    A --> D[D versioned schema]
    A --> E[E tier parity]
    A --> F[F self-uninstall]
    A --> H[H root reconciliation]
    I[I keychain enumeration] --> F
    G[G foreign-tool gate] --> F
```

---

## A. Single Product Root (`~/.fiddee/<profile>/`) 🏞️

**Move every per-bundle path under `~/.fiddee/<profile>/`.** Replace `Tauri`'s
`app_data_dir()`, `app_cache_dir()`, and `app_log_dir()` calls with an internal
resolver. That resolver returns:

- `~/.fiddee/<profile>/data/`
- `~/.fiddee/<profile>/cache/`
- `~/.fiddee/<profile>/logs/`

Extension-host storage folds in naturally as
`~/.fiddee/<profile>/globalStorage/`, `~/.fiddee/<profile>/workspaceStorage/`,
and similar leaves.

- Webview-managed paths such as `Library/WebKit/<bundle>/` and equivalents stay
  where the OS puts them. [`Land`][Land] 🏞️ cannot rename those.
- Everything else is ours.

**Win:** Uninstall becomes `rm -rf ~/.fiddee` plus a documented short list of
OS-managed cleanups.

**Risk:** `Tauri`'s webview bridge expects `app_data_dir` to be the OS-blessed
location for some sandboxing-related operations. An experiment must confirm that
`WKWebView` still gets its keychain-equivalents when the userdata moves.

**Touches:**

- `Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Dirs/Resolve.rs`
  (userdata seeder).
- `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/UserdataDir/`
  (userdata base resolver).
- `Element/Mountain/Configuration/Source/IPC/DevLog/Path/AppDataPrefix.rs` (path
  discoverer).
- `Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/Identity/GetOrGenerateMachineID.rs`
  (machine-id resolver).

---

## B. Stable Short Bundle Identifier 🆔

Stop encoding the build matrix into the `Tauri` `identifier`. Use a single
identifier such as `cloud.fiddee.editor`. Represent the profile as a
subdirectory or env var. Per-profile separation is preserved via
`~/.fiddee/<profile>/` from option A, rather than via separate Library trees.

**Win:**

- The example debug bundle identifier is 145 characters.
- Profile churn from rebuilds and variant switches accumulates per-profile
  Library trees that must be enumerated for cleanup.
- A single identifier collapses that.

**Risk:** Existing-install migration is a one-shot [`Maintain`][Maintain] 💪🏻
step. It walks all `land.editor.binary*mountain*` and `fiddee.editor.binary*`
paths and moves contents into the new layout. Workbench userdata needs careful
handling so settings do not reset.

**Touches:**

- `Element/Mountain/tauri.conf.json` (identifier seed).
- `Element/Maintain/Configuration/Source/Build/Transaction/Process.rs`
  (identifier composer).
- `Element/Maintain/BuildVariable/Source/Identity/PrefixEnvironmentVariable.rs`
  (identifier prefix).
- `Element/Maintain/BuildFallback/Source/Prefix.rs` (fallback prefix).

---

## C. Log Rotation and Retention 🪵

A single `~/.fiddee/<profile>/logs/<ts>/` tree from option A opens the door to:

- Boot-time pruning of sessions older than `LogRetention=<days>`.
- Size-bounded ring buffers via the existing
  `Element/Mountain/Configuration/Source/IPC/DevLog/` infrastructure.
- Per-tag retention overrides, such as keeping `breaker` and `lifecycle` longer
  than `ipc-verbose`.

Today `Record=1` plus `Trace=all` debug sessions leave behind roughly 200 MB per
run forever. The fix is mechanical once the log root is single-source.

**Touches:**

- `Element/Mountain/Configuration/Source/IPC/DevLog/`.
- One new boot hook to prune on start in
  `Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Dirs/Resolve.rs`.
- New env vars - `LogRetention`, `LogMaxSize`, `LogPruneOnBoot` - with registry
  entries in [`EnvironmentVariables.md`][EnvironmentVariables].

---

## D. Versioned Userdata Schema 🔢

Stamp `~/.fiddee/<profile>/data/.schema-version`. In the current layout the
marker would sit at `<app_data_dir>/<bundle>/User/.schema-version`.

- Boot-time migrations move data forward.
- Backward-incompatible changes write to `User-vN+1/` and leave the older
  snapshot for rollback.
- Today the userdata directory has no version marker.
- Future format changes such as the `mcp.json` shape or settings categorisation
  have no recourse but in-place rewrite.

**Per-document version fields** complement this. Every JSON the editor writes
should grow a top-level `_v` key. That is cheap to add today, by writing the key
and ignoring it on read for now. It is expensive to retrofit later.

**Touches:**

- `Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Dirs/Resolve.rs`
  (boot-time migration step).
- A new migration module under
  `Element/Mountain/Configuration/Source/ApplicationState/Internal/Persistence/`.
- Optional `RetainPreviousSchemaVersions=<N>` env var to bound rollback snapshot
  retention.

---

## E. Tier Parity for Every Location 🎚️

`Lodge` and `Extend` let operators redirect the extension paths. Today
`<app_data_dir>`, `<app_log_dir>`, and `<app_cache_dir>` cannot be redirected
without `Tauri`-level config changes.

Add equivalent overrides for every location:

| Existing | Proposed            | Role                       |
| -------- | ------------------- | -------------------------- |
| `Lodge`  | already done        | Extensions root            |
| -        | `Lair`              | Workbench userdata root    |
| -        | `Hive`              | Logs root                  |
| -        | [`Cache`][Cache] 📦 | Cache root                 |
| -        | `Storage`           | Per-extension storage root |

Pair each with a registry entry in
[`EnvironmentVariables.md`][EnvironmentVariables]. This is useful for **portable
installs** such as a USB-stick FIDDEE, and for CI runners that should not
accumulate state.

---

## F. Self-Uninstall Command 🧼

`fiddee --uninstall`, or a menu item, walks the
[`PerElement.md`][FilesystemFootprintPerElement] tables and removes every path
it owns. It optionally archives to `~/.fiddee-archive-<ts>/` first. This matches
the procedure in [`Cleanup.md`][FilesystemFootprintCleanup] done by hand.

**Bonus:** integrate with option I, so the uninstall also clears OS-keychain
entries.

**Touches:**

- New CLI flag handler in
  `Element/Mountain/Configuration/Source/Binary/Initialize/CLIParse.rs`.
- Path enumeration via the centralised resolvers:
  `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/FiddeeRoot.rs`,
  `Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Shared/Utilities/Path/UserdataDir/`,
  and `PathResolver`.
- Optional UI surface in the workbench (`File`, then `Uninstall...`).

---

## G. Foreign-Tool Probe Tier-Gate 🌐

`TierForeignToolProbe=Off` would stop `AppLifecycle::Dirs::Resolve` from
pre-creating `~/.claude/agents` and `~/.copilot/agents`. Workbench-side, make
the missing-dir probe failure-tolerant so the create-on-startup step is not
needed.

Default tier value: `On`, for backwards-compatible boot behaviour.

**Touches:**

- `Element/Mountain/Configuration/Source/Binary/Main/AppLifecycle/Dirs/Resolve.rs`.
- `Element/Mountain/Configuration/Build.rs` tier registry.
- `Element/Mountain/Configuration/Source/LandFixTier.rs` runtime banner.
- `Element/Mountain/Configuration/Generated/Rest/AgentDirectories.rs` and
  `Element/Common/Configuration/Source/Domain/Agent/Directory/` policy rows.
- The vendored VS Code prompt-location `stat` probe.

---

## H. FIDDEE Root Reconciliation ([`Air`][Air] 🪁 vs [`Mountain`][Mountain] ⛰️) 🫱

[`Mountain`][Mountain] ⛰️ owns `~/.fiddee/` (lowercase dotfile). The
[`Air`][Air] 🪁 background daemon uses `<config_dir>/Air/` for configuration and
daemon state, and writes update backups and rollback targets to
`<config_dir>/FIDDEE/` and `<data_local_dir>/FIDDEE/`, plus `~/.config/land/`
and `~/.local/share/land/`.

Two products, several roots. Cleanup recipes that target `~/.fiddee/` miss
[`Air`][Air] 🪁's state and vice versa.

**Proposed:**

- [`Air`][Air] 🪁 migrates to `~/.fiddee/air/` or `~/.fiddee/daemon/` so both
  processes share one root.
- Alternatively, if [`Air`][Air] 🪁 needs the OS config dir specifically, such
  as for a system-service installation, [`Mountain`][Mountain] ⛰️ also writes a
  pointer file under `<config_dir>/FIDDEE/` so cleanup tools find both roots
  from either entry point.

**Touches:**

- `Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/CreateBackup.rs`
  (configured backup roots).
- `Element/Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/RollbackToBackup.rs`
  (restore roots).
- `Element/Air/Configuration/Source/Authentication/CredentialsStore.rs`
  (credentials store path).
- `Element/Air/Configuration/Source/Downloader/DownloadManager/Methods/New/CurrentCacheDirectory.rs`
  (cache directory).
- `Element/Air/Configuration/Source/Binary/Support/State/DaemonStateFilePath.rs`
  (daemon state path).
- `Element/Air/Configuration/Source/Configuration/ConfigurationManager/Methods/Get/GetDefaultConfigPath.rs`
  (default configuration path).
- [`Air`][Air] 🪁's configuration file format - new schema version, which is
  option D's territory.

---

## I. OS Keychain Enumeration 🔐

[`Element/Mountain/Configuration/Source/Environment/Language/SecretProvider.rs`](https://github.com/CodeEditorLand/Mountain/blob/Current/Configuration/Source/Environment/Language/SecretProvider.rs)
writes through `keyring_core`, and
`Element/Mountain/Configuration/Source/Environment/Language/SecretProvider/Keys_Path.rs`
records key names in `~/.fiddee/secrets.keys.json`. [`Land`][Land] 🏞️ does not
enumerate the keychain entries it creates. A complete uninstall requires either
user-side commands or per-OS API enumeration:

- `security delete-generic-password` (macOS).
- `secret-tool clear` (Linux).
- `cmdkey /delete` (Windows).

**Proposed:**

- `fiddee --uninstall` from option F reads `~/.fiddee/secrets.keys.json` and
  removes each entry through the platform keyring API.
- Extend the index with the service name used for each extension so deletion
  does not depend on re-deriving it.

**Touches:**

- `Element/Mountain/Configuration/Source/Environment/Language/SecretProvider.rs`
  (record service name on every write).
- `Element/Mountain/Configuration/Source/Environment/Language/SecretProvider/Keys_Path.rs`.
- Option F, the self-uninstall implementation.

---

## Sequencing Suggestion 📐

If we tackle these, the natural order is:

1. **C** - log rotation, cheap and independent.
2. **G** - foreign-tool probe tier-gate, cheap and independent.
3. **A** - single product root, which unlocks B, C, D, and E.
4. **B** - stable bundle identifier, which depends on A's migration tooling.
5. **D** - versioned userdata schema, which depends on A for the canonical path.
6. **E** - tier parity for every location, which depends on A.
7. **F** - self-uninstall, which depends on A and ideally I.
8. **H** - [`Air`][Air] 🪁 / [`Mountain`][Mountain] ⛰️ root reconciliation,
   which depends on A for the target shape.
9. **I** - keychain enumeration, which can ship with F.

---

## Versioning Sketch 🔢

Once option A lands, the versioning story becomes straightforward:

1. **`.schema-version` markers** at the root of each owned tree:
   `~/.fiddee/.schema-version`, `~/.fiddee/<profile>/data/.schema-version`, and
   `~/.fiddee/<profile>/.machine-id-version`. Version-aware migrations run at
   boot when the marker is missing or stale.
2. **Per-document version fields** on every JSON file [`Land`][Land] 🏞️ writes:
   `settings.json`, `keybindings.json`, `tasks.json`, `mcp.json`,
   `RecentlyOpened.json`, and every memento file. Add a top-level `_v` key.
   Cheap to add today, expensive to retrofit later.
3. **Forward-compat shape rules:** anything [`Land`][Land] 🏞️ adds to a JSON
   document is optional with a sane default. Anything removed goes through a
   migration step.
4. **Rollback snapshots** stored under a versioned path such as `User-v3/` or
   `User-v4/`, so a downgrade is plausible. Bounded by the
   `RetainPreviousSchemaVersions=<N>` env var.

The combination of A, the single product root, and D, schema versions, makes the
versioning story straightforward. Without A, versioning has to be replicated
across all four ownership domains.

---

## Related Documentation 📚

- [`UserDotfile.md`][FilesystemFootprintUserDotfile] - the `~/.fiddee/` tree,
  which is option A's target shape.
- [`PerElement.md`][FilesystemFootprintPerElement] - per-Element write-site
  inventory.
- [`Cleanup.md`][FilesystemFootprintCleanup] - the manual recipe option F would
  automate.
- [`EnvironmentVariables.md`][EnvironmentVariables] - where new env var
  registries land.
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
[FilesystemFootprintPerElement]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/PerElement.md
[FilesystemFootprintPlatformPaths]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/PlatformPaths.md
[FilesystemFootprint]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint.md
[EnvironmentVariables]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/EnvironmentVariables.md
[FilesystemFootprintCleanup]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/Cleanup.md
[FilesystemFootprintUserDotfile]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/UserDotfile.md
