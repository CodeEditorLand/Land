<table>
	<tr>
		<td align="left" valign="middle">
			<h3 align="left">
				Cleanup Recipes&#x2001;🧼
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

# **Cleanup Recipes** 🧼

Per-OS commands to wipe every piece of [`Land`][Land] 🏞️ / `FIDDEE` state from a
system, plus the archive pattern used in production cleanups.

[Back to Filesystem Footprint index][FilesystemFootprint]

---

## Table of Contents 📑

1. [Safety Preamble](#safety-preamble)
2. [Cleanup Lifecycle](#cleanup-lifecycle)
3. [macOS - Complete Wipe](#macos---complete-wipe)
4. [Linux - Complete Wipe](#linux---complete-wipe)
5. [Windows - Complete Wipe (PowerShell)](#windows---complete-wipe-powershell)
6. [What This Removes vs Preserves](#what-this-removes-vs-preserves)
7. [OS Keychain / Credential Store](#os-keychain--credential-store)
8. [Archive Pattern (Production-Validated)](#archive-pattern-production-validated)
9. [Developer: Regenerate the Extension Manifest](#developer-regenerate-the-extension-manifest)
10. [Related Documentation](#related-documentation)

---

## Safety Preamble ⚠️

Read before running anything below:

1. **Quit the editor first.** Active file handles can defeat `rm -rf` on Linux /
   macOS and outright fail on Windows. Check with
   `ps -A | grep -iE "Mountain|Cocoon"` (POSIX) or `Get-Process Mountain,Cocoon`
   (PowerShell).
2. **Archive before deleting.** `~/.fiddee/extensions/` can be several GB of
   user-installed extensions. Lose it once, lose hours of reinstall time.
3. **Cleanup targets one bundle profile by default.** Each
   [`Maintain`][Maintain] 💪🏻 build profile produces its own per-bundle tree.
   Adapt the glob if you need to keep one profile while wiping another.
4. **Foreign-tool dirs.** `~/.claude/agents/` and `~/.copilot/agents/` are
   pre-created by [`Land`][Land] 🏞️ when the matching toggle is enabled but
   belong to third-party tools. Delete only if you are also uninstalling those
   tools, or you can confirm [`Land`][Land] 🏞️ was the sole creator.

---

## Cleanup Lifecycle 🔄

The recipe order is identical on all three operating systems. Only the path
roots differ.

```mermaid
sequenceDiagram
    participant O as Operator
    participant P as Process check
    participant A as Archive step
    participant D as Delete step
    participant T as Temp + OS leftovers
    participant V as Verify
    O->>P: quit editor, confirm no processes
    P-->>O: ps -A or Get-Process is empty
    O->>A: ditto or Copy-Item into dated archive
    A-->>O: archive complete
    O->>D: rm -rf or Remove-Item per domain
    D->>T: clear temp leftovers, keychain, crash dumps
    T-->>D: OS-managed state reported
    D-->>V: list what survives
    alt restore needed
        V->>A: ditto archive back into home
    else clean install
        V->>O: done
    end
```

Lifecycle steps:

1. Quit the editor. Confirm no [`Mountain`][Mountain] ⛰️ or
   [`Cocoon`][Cocoon] 🦋 process remains.
2. Archive the product dotfile and per-bundle trees. Keep a dated copy off the
   volume being cleaned.
3. Delete the product dotfile, compatibility user roots, workbench userdata,
   workbench caches, extension-host logs, webview storage, and OS-managed
   defaults.
4. Clear temp-dir leftovers and, where needed, OS keychain entries and crash
   dumps.
5. Verify the survivors listed in
   [What This Removes vs Preserves](#what-this-removes-vs-preserves).
6. Restore from the archive only when a reinstall needs the old state back.

---

## macOS - Complete Wipe 🍎

Archive-then-delete pattern.

```bash
ARCH=/Volumes/ < external-disk > /Archive/ApplicationSupport/$(date +%Y-%m-%d)-fresh
mkdir -p "$ARCH"/Library/{Application\ Support,Caches,Preferences,Logs,WebKit,Saved\ Application\ State,HTTPStorages} \
	"$ARCH"/Home

# ---------- Archive ----------
for d in "$HOME/Library/Application Support/"{land,fiddee}.editor.binary*; do
	[ -d "$d" ] && ditto "$d" "$ARCH/Library/Application Support/$(basename "$d")"
done
for d in "$HOME/Library/Caches/"{land,fiddee}.editor.binary*; do
	[ -d "$d" ] && ditto "$d" "$ARCH/Library/Caches/$(basename "$d")"
done
for d in "$HOME/Library/Logs/"{land,fiddee}.editor.binary*; do
	[ -d "$d" ] && ditto "$d" "$ARCH/Library/Logs/$(basename "$d")"
done
for d in "$HOME/Library/WebKit/"{land,fiddee}.editor.binary*; do
	[ -d "$d" ] && ditto "$d" "$ARCH/Library/WebKit/$(basename "$d")"
done
for d in "$HOME/Library/HTTPStorages/"{land,fiddee}.editor.binary*; do
	[ -d "$d" ] && ditto "$d" "$ARCH/Library/HTTPStorages/$(basename "$d")"
done
for d in "$HOME/Library/Saved Application State/"{land,fiddee}.editor.binary*; do
	[ -d "$d" ] && ditto "$d" "$ARCH/Library/Saved Application State/$(basename "$d")"
done
for f in "$HOME/Library/Preferences/"{land,fiddee}.editor.binary*.plist; do
	[ -f "$f" ] && cp -p "$f" "$ARCH/Library/Preferences/$(basename "$f")"
done
[ -d "$HOME/.fiddee" ] && ditto "$HOME/.fiddee" "$ARCH/Home/.fiddee"
[ -d "$HOME/.fiddee" ] && ditto "$HOME/.fiddee" "$ARCH/Home/.fiddee"
[ -d "$HOME/.land" ] && ditto "$HOME/.land" "$ARCH/Home/.land"

# ---------- Delete ----------
rm -rf "$HOME/Library/Application Support/"{land,fiddee}.editor.binary*
rm -rf "$HOME/Library/Caches/"{land,fiddee}.editor.binary*
rm -rf "$HOME/Library/Logs/"{land,fiddee}.editor.binary*
rm -rf "$HOME/Library/WebKit/"{land,fiddee}.editor.binary*
rm -rf "$HOME/Library/HTTPStorages/"{land,fiddee}.editor.binary* 2> /dev/null
rm -rf "$HOME/Library/Saved Application State/"{land,fiddee}.editor.binary* 2> /dev/null
rm -f "$HOME/Library/Preferences/"{land,fiddee}.editor.binary*.plist
rm -rf "$HOME/.fiddee"
rm -rf "$HOME/.fiddee"
rm -rf "$HOME/.land"

# Temp-dir leftovers (best-effort; macOS sweeps weekly anyway)
rm -rf /var/folders/*/T/land-zsh-integration-* 2> /dev/null
rm -rf /var/folders/*/T/land-editor-logs 2> /dev/null
rm -rf /var/folders/*/T/land-exthost-* 2> /dev/null

# Foreign-tool dirs (DELETE ONLY IF LAND WAS SOLE CREATOR)
# rmdir "$HOME/.claude/agents" "$HOME/.copilot/agents" 2>/dev/null

# In-tree developer artefacts
cd /path/to/Land && find Element -maxdepth 2 -name Target -prune -exec rm -rf {} + 2> /dev/null
```

What survives this recipe, intentionally:

- [`Air`][Air] 🪁 daemon state under `~/Library/Application Support/Air/` and
  update backup roots under `~/Library/Application Support/FIDDEE/`,
  `~/.config/land/`, and `~/.local/share/land/`. Add explicit removal if you
  want to clear them too.
- `~/Library/Logs/DiagnosticReports/<bundle>*.crash` - system-managed crash
  reports. macOS prunes after 30 days.
- `~/Library/Application Support/com.apple.AssistiveControl.editor.plist` - an
  Apple system file matched by `*editor*` globs, not [`Land`][Land] 🏞️ state.

---

## Linux - Complete Wipe 🐧

XDG-aware. Adapts `$XDG_*` overrides correctly.

```bash
ARCH="/mnt/<external-disk>/Archive/ApplicationSupport/$(date +%Y-%m-%d)-fresh"
mkdir -p "$ARCH"/{Config,Data,Cache,Home}

XDG_CONFIG="${XDG_CONFIG_HOME:-$HOME/.config}"
XDG_DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
XDG_CACHE="${XDG_CACHE_HOME:-$HOME/.cache}"

# ---------- Archive ----------
for d in "$XDG_CONFIG"/{land,fiddee}.editor.binary* "$XDG_DATA"/{land,fiddee}.editor.binary* "$XDG_CACHE"/{land,fiddee}.editor.binary*; do
	[ -d "$d" ] || continue
	target="$ARCH/$(basename "$(dirname "$d")")/$(basename "$d")"
	mkdir -p "$(dirname "$target")"
	cp -a "$d" "$target"
done
[ -d "$HOME/.fiddee" ] && cp -a "$HOME/.fiddee" "$ARCH/Home/.fiddee"
[ -d "$HOME/.fiddee" ] && cp -a "$HOME/.fiddee" "$ARCH/Home/.fiddee"
[ -d "$HOME/.land" ] && cp -a "$HOME/.land" "$ARCH/Home/.land"

# ---------- Delete ----------
rm -rf "$XDG_CONFIG"/{land,fiddee}.editor.binary*
rm -rf "$XDG_DATA"/{land,fiddee}.editor.binary*
rm -rf "$XDG_CACHE"/{land,fiddee}.editor.binary*
rm -rf "$HOME/.fiddee"
rm -rf "$HOME/.fiddee"
rm -rf "$HOME/.land"

# Temp-dir leftovers
rm -rf /tmp/land-zsh-integration-* 2> /dev/null
rm -rf /tmp/land-editor-logs 2> /dev/null
rm -rf /tmp/land-exthost-* 2> /dev/null
# Honour TMPDIR if set
[ -n "$TMPDIR" ] && rm -rf "$TMPDIR/land-zsh-integration-"* "$TMPDIR/land-editor-logs" "$TMPDIR/land-exthost-"* 2> /dev/null

# Foreign-tool dirs (DELETE ONLY IF LAND WAS SOLE CREATOR)
# rmdir "$HOME/.claude/agents" "$HOME/.copilot/agents" 2>/dev/null

# In-tree developer artefacts
cd /path/to/Land && find Element -maxdepth 2 -name Target -prune -exec rm -rf {} + 2> /dev/null
```

What survives this recipe, intentionally:

- [`Air`][Air] 🪁 daemon state under `$XDG_CONFIG_HOME/Air/` and
  `$XDG_CONFIG_HOME/FIDDEE/`, `$XDG_DATA_HOME/FIDDEE/`, `~/.config/land/`, and
  `~/.local/share/land/`. Add explicit removal if needed.
- systemd-coredump entries under `/var/lib/systemd/coredump/`.
- WebKitGTK storage on some distros may live under `$XDG_DATA_HOME/<bundle>/`
  (already covered). Rare distros split it. Verify with
  `find $XDG_DATA_HOME -maxdepth 2 -iname "*land*"` if you suspect drift.

---

## Windows - Complete Wipe (PowerShell) 🪟

Status: pending at the time of writing. The layout per `dirs` crate resolution
is documented here. Expect minor drift in path leaf names until the Windows
target ships.

```powershell
$ArchRoot = "D:\Archive\ApplicationSupport\$(Get-Date -Format 'yyyy-MM-dd')-fresh"
New-Item -ItemType Directory -Force "$ArchRoot\AppData\Roaming","$ArchRoot\AppData\Local","$ArchRoot\Home" | Out-Null

$Roaming = "$env:APPDATA"
$Local   = "$env:LOCALAPPDATA"
$Home    = "$env:USERPROFILE"
$Temp    = "$env:TEMP"

# ---------- Archive ----------
Get-ChildItem -Path "$Roaming" -Directory -ErrorAction SilentlyContinue |
	Where-Object { $_.Name -like 'land.editor.binary*' -or $_.Name -like 'fiddee.editor.binary*' } |
	ForEach-Object { Copy-Item -Recurse -Force $_.FullName "$ArchRoot\AppData\Roaming\$($_.Name)" }
Get-ChildItem -Path "$Local" -Directory -ErrorAction SilentlyContinue |
	Where-Object { $_.Name -like 'land.editor.binary*' -or $_.Name -like 'fiddee.editor.binary*' } |
	ForEach-Object { Copy-Item -Recurse -Force $_.FullName "$ArchRoot\AppData\Local\$($_.Name)" }
if (Test-Path "$Home\.fiddee")    { Copy-Item -Recurse -Force "$Home\.fiddee"    "$ArchRoot\Home\.fiddee" }
if (Test-Path "$Home\.fiddee") { Copy-Item -Recurse -Force "$Home\.fiddee" "$ArchRoot\Home\.fiddee" }
if (Test-Path "$Home\.land")   { Copy-Item -Recurse -Force "$Home\.land"   "$ArchRoot\Home\.land" }

# ---------- Delete ----------
Get-ChildItem -Path "$Roaming" -Directory -ErrorAction SilentlyContinue |
	Where-Object { $_.Name -like 'land.editor.binary*' -or $_.Name -like 'fiddee.editor.binary*' } |
	Remove-Item -Recurse -Force
Get-ChildItem -Path "$Local" -Directory -ErrorAction SilentlyContinue |
	Where-Object { $_.Name -like 'land.editor.binary*' -or $_.Name -like 'fiddee.editor.binary*' } |
	Remove-Item -Recurse -Force
Remove-Item -Recurse -Force "$Home\.fiddee"    -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force "$Home\.fiddee" -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force "$Home\.land"   -ErrorAction SilentlyContinue

# Temp-dir leftovers
Get-ChildItem -Path "$Temp" -Filter "land-zsh-integration-*" -Directory -ErrorAction SilentlyContinue |
	Remove-Item -Recurse -Force
Remove-Item -Recurse -Force "$Temp\land-editor-logs" -ErrorAction SilentlyContinue
Get-ChildItem -Path "$Temp" -Filter "land-exthost-*" -ErrorAction SilentlyContinue |
	Remove-Item -Recurse -Force

# Registry traces (if any). HKCU\Software\<bundle> is the Tauri default.
# Get-ChildItem "HKCU:\Software" | Where-Object { $_.PSChildName -like 'land.editor.binary*' -or $_.PSChildName -like 'fiddee.editor.binary*' } |
# 	Remove-Item -Recurse -Force -ErrorAction SilentlyContinue

# Crash dumps
Get-ChildItem -Path "$Local\CrashDumps" -Filter "land.editor.binary*.dmp" -ErrorAction SilentlyContinue |
	Remove-Item -Force
Get-ChildItem -Path "$Local\CrashDumps" -Filter "fiddee.editor.binary*.dmp" -ErrorAction SilentlyContinue |
	Remove-Item -Force
```

What survives this recipe, intentionally:

- [`Air`][Air] 🪁 daemon state under `%APPDATA%\Air\` and `%APPDATA%\FIDDEE\`,
  plus `%LOCALAPPDATA%\FIDDEE\`.
- WebView2 cache may have `%LOCALAPPDATA%\<bundle>\EBWebView\` subtrees. Those
  match the `land.editor.binary*` / `fiddee.editor.binary*` globs and get
  removed correctly. Verify the registry key cleanup if the install was via the
  official MSI.

---

## What This Removes vs Preserves 📊

Cross-OS summary of what a complete cleanup touches.

| Domain                   | What `rm -rf` clears                                                          | What survives intentionally                                                                                        |
| ------------------------ | ----------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| Product dotfile          | `~/.fiddee/` (extensions, cache, workspaces, metadata, sync)                  | -                                                                                                                  |
| Compatibility user roots | `~/.fiddee/`, `~/.land/`                                                      | -                                                                                                                  |
| Workbench userdata       | `<app_data_dir>/<bundle>/` (machine-id, settings, profiles, storage, Backups) | -                                                                                                                  |
| Workbench caches         | `<app_cache_dir>/<bundle>/`                                                   | -                                                                                                                  |
| Extension-host logs      | `<app_log_dir>/<bundle>/`                                                     | -                                                                                                                  |
| Webview storage          | `<webview-storage>/<bundle>/`                                                 | OS may retain encrypted credential store entries (keychain / Credential Manager / secret-service)                  |
| OS-managed defaults      | `~/Library/Preferences/<bundle>.plist` and equivalents                        | -                                                                                                                  |
| Saved app state          | `Saved Application State/<bundle>.savedState/`                                | -                                                                                                                  |
| Crash reports            | [`Land`][Land] 🏞️ does not write these directly                               | OS-managed retention applies (macOS: 30 days; Linux: distro-dependent; Windows: per WER policy)                    |
| [`Air`][Air] 🪁 daemon   | NOT touched by the recipes above                                              | `<config_dir>/Air/`, `<config_dir>/FIDDEE/`, `<data_local_dir>/FIDDEE/`, `~/.config/land/`, `~/.local/share/land/` |
| Foreign-tool dirs        | NOT touched by default                                                        | `~/.claude/agents/`, `~/.copilot/agents/` - delete only if [`Land`][Land] 🏞️ was sole creator                      |
| In-tree build artefacts  | `Element/*/Target/` (developer machines only)                                 | Source tree itself                                                                                                 |

---

## OS Keychain / Credential Store 🔐

[`Element/Mountain/Configuration/Source/Environment/Language/SecretProvider.rs`](https://github.com/CodeEditorLand/Mountain/tree/Current/Configuration/Source/Environment/Language/SecretProvider.rs)
writes through the `keyring_core` crate. That crate delegates to the OS backends
below. [`Land`][Land] 🏞️ also records secret key names in
`~/.fiddee/secrets.keys.json`; values stay in the OS keyring.

| OS      | Backend                                      | Survives `rm -rf`? |
| ------- | -------------------------------------------- | ------------------ |
| macOS   | Keychain (`security` framework)              | yes                |
| Linux   | Secret Service (`gnome-keyring` / `kwallet`) | yes                |
| Windows | Credential Manager                           | yes                |

[`Land`][Land] 🏞️ does not enumerate the keychain entries it creates. Removal
requires one of:

- `security delete-generic-password -s "<service>"` per entry (macOS).
- `secret-tool clear <attributes>` per entry (Linux).
- `cmdkey /delete:<target>` per entry (Windows).

A self-uninstall command (see [section F of
`Encapsulation.md`][FilesystemFootprintEncapsulation]) would enumerate and clear
these.

---

## Archive Pattern (Production-Validated) 📦

A production cleanup ran the macOS recipe above against an active developer
workstation.

- Archive total: 4.5 GB.
- Library subtrees: roughly 780 MB.
- Primary user dotfile: 1.1 GB.
- Compatibility user root: 2.6 GB.
- Wall-clock time: roughly two minutes across volumes, from internal APFS to
  external HFS+.

The archive directory structure:

```text
$ARCH/
+-- Library/
|   +-- Application Support/
|   |   +-- land.editor.binary.<profile>.mountain/
|   +-- Caches/
|   |   +-- land.editor.binary.<profile>.mountain/
|   +-- Preferences/
|   |   +-- land.editor.binary.<profile>.mountain.plist
|   +-- Logs/
|   |   +-- land.editor.binary.<profile>.mountain/
|   +-- WebKit/
|       +-- land.editor.binary.<profile>.mountain/
+-- Home/
    +-- .fiddee/
    |   +-- extensions/
    |   +-- cache/
    |   +-- workspaces/
    |   +-- extensions.metadata.json
    |   +-- secrets.keys.json
    |   +-- sync/
    +-- .fiddee/
    +-- .land/
        +-- extensions/
```

Restoration, if needed:

```bash
ditto "$ARCH/Library/Application Support/<bundle>" \
	"$HOME/Library/Application Support/<bundle>"
ditto "$ARCH/Home/.fiddee" "$HOME/.fiddee"
ditto "$ARCH/Home/.fiddee" "$HOME/.fiddee"
ditto "$ARCH/Home/.land" "$HOME/.land"
```

---

## Developer: Regenerate the Extension Manifest 🗂️

`Rest server` writes `extensions.manifest.json` into its `Target/` tree. It
accelerates boot-time extension scanning. [`Maintain`][Maintain] 💪🏻 refuses to
build when the manifest is missing at its resolved path; it does not fabricate a
stub. Clear it to force a fresh manifest on the next `Rest server` or
`Maintain Build`:

```sh
# Clear the generated extension manifest (forces a fresh manifest on next build)
find Element -path '*/Target/*' -name 'extensions.manifest.json' -delete 2> /dev/null
```

This is an in-tree developer artefact. It is never written inside the installed
`.app` bundle. Normal user cleanup does not require this step.

---

## Related Documentation 📚

- [`UserDotfile.md`][FilesystemFootprintUserDotfile] - what is inside
  `~/.fiddee/`.
- [`PlatformPaths.md`][FilesystemFootprintPlatformPaths] - what is inside each
  per-OS path.
- [`PerElement.md`][FilesystemFootprintPerElement] - who wrote it.
- [`Encapsulation.md`][FilesystemFootprintEncapsulation] - the self-uninstall
  direction (section F).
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
[FilesystemFootprintEncapsulation]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/Encapsulation.md
[FilesystemFootprintUserDotfile]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/UserDotfile.md
[FilesystemFootprintPlatformPaths]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/PlatformPaths.md
[FilesystemFootprintPerElement]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/FilesystemFootprint/PerElement.md
