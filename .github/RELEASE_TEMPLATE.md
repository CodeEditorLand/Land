# Land release page template

This folder contains the reusable release page template for the per-profile GitHub releases in `CodeEditorLand/Land`. It works like a release or pull request template: take the page skeleton between the two copy markers at the end of this file, fill every placeholder from the canonical owners, validate the result, and apply the completed body to the existing release. Nothing reads this file while a release is being published.

The template covers all 96 generated build profiles on `Current`: 48 base route profiles and their 48 `-reactor` variations, including debug/development profiles, bundler-preparation profiles, Electron-compat profiles, Browser profiles and Node profiles. The release set is the profile catalog itself. Do not create a profile list or artifact registry in this file; values come from the owners named below.

## Operating rules

- One release exists per generated profile. The release tag is the exact profile name. The release title is `Land - <profile>`.
- Release metadata is ASCII-only. U+002D (`-`) is the only dash punctuation. Never add an em dash (U+2014), en dash (U+2013), or any other Unicode dash.
- Never claim that an asset exists unless the GitHub release API lists it as attached to this release. Until assets are attached, every OS row is `Pending`, the attached-assets cell is `None`, and the attached-asset count is `0`.
- Refresh the body by PATCHing the release ID with explicit `tag_name`, `name` and `body`. Always include `tag_name`: PATCHing a draft release without it can make GitHub replace the tag with an `untagged-...` placeholder. Do not change the tag, title, draft state, prerelease state, target, assets or release ID during a page refresh.
- Publishing, creating releases, deleting releases and uploading assets are separate authorized operations. This template operation does not perform them.
- Do not edit the generated manuals under `Documentation/Manual` by hand. Read them, link to them, and refresh them through their owning generator when the profile data changes.
- The release body is a snapshot assembled from the owners below. When an owner changes, refresh every affected page and re-run the verification checklist.

## Canonical sources

| Value | Owner | Rule |
| --- | --- | --- |
| Profile set | `.config/land/generated/profiles/*.toml` | Expect 96 files: 48 base profiles plus 48 `-reactor` variations. Every base profile has its `-reactor` sibling. |
| Profile fields | `.config/land/generated/profiles/<profile>.toml` | Read `LandShell`, `Variant`, `LandPreset`, `LandRoute`, `LandWorkbench`, `LandExtensionHost`, `LandTransport`, `LandCompile`, `LandBundleRelease`, `Product`, `ProductFlavor`, `LandBundleMode`, `LandBundleVariant`, `Pack` and `Boot`. An absent `Pack` is `unset`. |
| Profile catalog | `Documentation/Manual/README.md` | The 96 profile rows supply the shell default flavor, icon label and Cargo profile. Cross-check the preset and shell variant against the TOML files. |
| Manual prose | `Documentation/Manual/Profiles/<profile>.md` | Use the "When to use this build" section, the "How this build operates" prose, the last Key and Value resolved-environment table, and the "Build and launch" section. The property table carries the authoritative Cargo features list. |
| Icon | `Documentation/Manual/Assets/Icons/<icon-key>/icon.png` | The icon key is the lowercase icon label. Use the public raw URL pattern below. |
| Build plan | `Maintain Build ShowProfile <profile>` and `Element/Maintain/Configuration/Source/Build/Resolution/Plan.rs` | The `land.build-plan/1` row exposes `profile`, `base`, `reactor`, `features`, `icon`, `staging`, `packagePath`, `outDir`, `release`, `shell`, `preset`, `bundleMode` and related resolved values. |
| Staging and portable package | `Element/Maintain/Configuration/Source/Build/Package` and its `Source`, `Stage`, `Emit` and `Schema` modules | Staging is `<Preset>/<IconLabel>/<Profile>`. The package root defaults to `<BuiltRoot>/<Host>/<staging>/`, where `<BuiltRoot>` defaults to `built`. A package contains `BUILD.json`, `SHA256SUMS.txt` and `app/`. |
| Host directory label | `Element/Maintain/Runtime/Source/Runtime/Host/Label.rs` | `win-x64`, `win-arm64`, `linux-x64`, `linux-arm64`, `mac-x64`, `mac-arm64`. |
| Desktop artifacts | The profile manual "Build and launch" section and the build, export, signing and notarization modules under `Element/Maintain/Configuration/Source/Build` and `.../Script/Release` | The native binary and Tauri bundle are produced under `Element/Mountain/Target/debug/` for dev Cargo profiles and `Element/Mountain/Target/release/` for release profiles. Host bundle directories and updater artifacts are owned by the export and release scripts. |
| Server artifacts | The profile manual "Build and launch" section and the build/export owners | Browser and Node builds leave the Rest tree at `Element/Rest/Target/Microsoft/VSCode/`. `serve.js` is guaranteed only when the Rest product is `Server`. |
| Platform links and channel rules | `Documentation/GitHub/ReleaseChannels.md`, `Building.md`, `BuildPipeline.md`, `BuildMatrix.md`, `ContinuousIntegration.md`, `EnvironmentVariables.md` | `ReleaseChannels.md` is the canonical statement of the 96 release channels, their fixed names and later asset attachment. Link the refreshed manuals from every page. |
| Icons and manual pages | `Documentation/Manual/README.md`, `Profiles/README.md`, `Shells/README.md`, `Flavors/README.md`, `Presets.md`, `Reactor.md` | Link the manual index, the profile page, the shell page, the flavor pages, the preset manual and the Reactor manual. |

Do not add a hand-maintained 96-row table to this template. Build each page from the generated profile, the generated manual page and the owners above.

## Placeholder contract

| Placeholder | Fill with | Source and rule |
| --- | --- | --- |
| {{ICON_URL}} | Verified public raw icon URL | `https://raw.githubusercontent.com/CodeEditorLand/Land/Current/Documentation/Manual/Assets/Icons/<icon-key>/icon.png`. Verify HTTP 200 at fill time. Never invent a URL. |
| {{ICON_LABEL}} | Icon display label | `Icon` column of the profile catalog, for example `Bundled`, `Default`, `RustOnly`, `Reactor`. |
| {{ICON_KEY}} | Lowercase icon key | Lowercase of `{{ICON_LABEL}}`, for example `bundled`, `default`, `rustonly`, `reactor`. |
| {{TITLE}} | `Land - <profile>` | Exact release title. It must remain unchanged when the body is refreshed. |
| {{DESCRIPTION}} | Short plain-text description | Two or three sentences naming the profile mode, preset and route, shell variant, Cargo profile, flavor and icon, plus the Reactor relationship. Use a or an to agree with the mode phrase, and use no HTML or Markdown inside the centered paragraph. |
| {{PROFILE}} | Exact generated profile name | From the TOML file name and the `LandProfile` value. |
| {{BASE_PROFILE}} | Base profile name | The profile name without the `-reactor` suffix, or the profile name itself for a base profile. |
| {{REACTOR}} | `Yes` or `No` | Yes when the profile name ends in `-reactor`; otherwise No. |
| {{PAIRED_PROFILE}} | The other profile in the base/Reactor pair | For a base profile, `<profile>-reactor`. For a Reactor profile, its base profile. |
| {{SHELL}} | Shell dimension | `LandShell` from the TOML: `Tauri`, `Electron`, `Browser` or `Node`. |
| {{SHELL_VARIANT}} | Shell variant | `Variant` from the TOML, for example `Bundled/Workbench`, `Mountain`, `Browser`, `Bundled/Browser`, `Node`, `Electron`. |
| {{PRESET}} | Route preset | `LandPreset` from the TOML. |
| {{LAND_ROUTE}} | Route identifier | `LandRoute` from the TOML, for example `R14`. |
| {{WORKBENCH}} | Workbench entry | `LandWorkbench` from the TOML. |
| {{EXTENSION_HOST}} | Extension host | `LandExtensionHost` from the TOML. |
| {{TRANSPORT}} | Transport | `LandTransport` from the TOML. |
| {{COMPILE}} | Compile composition | `LandCompile` from the TOML. |
| {{SHELL_FLAVOR}} | Shell default flavor list | Format the profile catalog flavor with inline code: for example `` `Full` + `Bundled` `` or `` `Default` (no overlay) ``. |
| {{PRODUCT_FLAVOR}} | Product flavor key | `ProductFlavor` from the TOML, for example `IWTNMMMMMM`. |
| {{CARGO_PROFILE}} | Cargo compiler profile | `Cargo` from the profile manual catalog row: `dev` or `release`. The output directory uses `debug` for `dev` and `release` for `release`. |
| {{CARGO_FEATURES}} | Authoritative Cargo features | Read the `Cargo features` row of the manual property table and remove its enclosing backticks. Never reconstruct the list from a guess. |
| {{RELEASE_FLAG}} | Release flag | `LandBundleRelease` from the TOML: `true` or `false`. |
| {{REST_PRODUCT}} | Rest product | `Product` from the TOML, for example `Static`, `Server`, `ExtensionHost`, `IPC` or `Desktop`. |
| {{BUNDLE_MODE}} | Bundle mode | `LandBundleMode` from the TOML. |
| {{BUNDLE_VARIANT}} | Bundle variant | `LandBundleVariant` from the TOML. |
| {{PACK}} | Pack value | Format `Pack` from the TOML with inline code, for example `` `workbench` ``. Use `unset` when the key is absent. |
| {{BOOT}} | Boot value | `Boot` from the TOML. Use `unset` if absent. |
| {{STAGING}} | Staging path | Canonical plan staging: `<Preset>/<IconLabel>/<Profile>`. |
| {{PACKAGE_PATH}} | Portable package root | `built/<host>/<staging>/` when packaging is run; `<host>` is one of the six host labels. `--BuiltRoot` can relocate `built`. |
| {{BUILD_OUTPUT}} | Build output directory | `Element/Mountain/Target/debug/` or `Element/Mountain/Target/release/` for Tauri and Electron shells, selected by the Cargo profile; `Element/Rest/Target/Microsoft/VSCode/` for Browser and Node shells. Use the leaf directory in the manual launch section. |
| {{WHEN_TO_USE}} | Manual "When to use this build" prose | Copy the paragraphs, sanitized as described under Manual content rules. Preserve profile-specific caveats exactly. |
| {{VARIANT_INCLUDES}} | Manual "How this build operates" prose | Copy the narrative paragraphs before the first table, sanitized. Keep all runtime caveats (Electron-compat, experimental GroveWASM, server entrypoint limits). |
| {{RESOLVED_ENVIRONMENT}} | Resolved-environment table body rows | Copy the rows of the last Key and Value table in the manual "How this build operates" section. Convert a dash-only value to `unset` and sanitize arrows, spaces and ornaments. Do not copy the full Tier table; the profile manual remains its owner. |
| {{BUILD_COMMANDS}} | Build command code block | Copy the contents of the "Build and launch" shell block without the fences. Keep the comments and all four commands. |
| {{LAUNCH_GUIDANCE}} | Launch guidance paragraphs | Copy the paragraphs after the command block and before the link list, sanitized. Keep warnings about unsupported runtime, missing `serve.js`, and experimental profiles. |
| {{MACOS_EXPECTED_ARTIFACTS}} | Expected macOS artifact types | Build this from the mode rules and the profile-specific paths. Include expected types or the exact owner path prefix, and the portable package path with `mac-x64` or `mac-arm64` as the host segments. Do not put pipe characters in the cell. |
| {{WINDOWS_EXPECTED_ARTIFACTS}} | Expected Windows artifact types | Same rule for Windows, using `Mountain.exe`, NSIS/MSI paths where they apply, and `win-x64` or `win-arm64`. |
| {{LINUX_EXPECTED_ARTIFACTS}} | Expected Linux artifact types | Same rule for Linux, using deb/rpm/AppImage paths where they apply, and `linux-x64` or `linux-arm64`. |
| {{MACOS_ASSET_STATUS}} | macOS asset status | `Pending` when no macOS asset is attached; `Attached` when at least one is attached. Read the truth from the release assets API. |
| {{WINDOWS_ASSET_STATUS}} | Windows asset status | Same rule for Windows. |
| {{LINUX_ASSET_STATUS}} | Linux asset status | Same rule for Linux. |
| {{MACOS_ATTACHED_ASSETS}} | Actual macOS asset names | `None`, or the attached asset file names separated by commas. Do not list expected files here. |
| {{WINDOWS_ATTACHED_ASSETS}} | Actual Windows asset names | Same rule for Windows. |
| {{LINUX_ATTACHED_ASSETS}} | Actual Linux asset names | Same rule for Linux. |
| {{ATTACHED_ASSET_COUNT}} | Total attached asset count | Integer read from the release assets API. It is `0` until assets are attached. |
| {{ASSET_STATE}} | Platform row state summary | For example `0 Attached, 3 Pending`. Count platform rows, not files. |
| {{INSTALL_USAGE}} | Install and usage guidance | Mode-specific Markdown list: how to build, where the output lives, how to run or serve it, and every profile-specific limitation. Never describe a non-runnable or unsupported profile as runnable. |
| {{UPDATER_NOTES}} | Updater and verification notes | Mode-specific release signing, notarization and updater behavior, verification of portable packages and distributions, and the reminder that assets attach to this same release. Use the refreshed `ReleaseChannels.md` and `BuildPipeline.md` wording. |
| {{MANUAL_REFERENCES}} | Manual link list | Absolute `https://github.com/CodeEditorLand/Land/blob/Current/...` links for the profile page, manual indexes, shell, flavor pages, Reactor documentation, icon asset, `ReleaseChannels.md` and the refreshed GitHub documents. |
| {{CHANNEL_POLICY}} | Standard channel policy | Use the fixed text under Release channel policy with `<profile>` replaced by the profile name. |

## Icon and header contract

- Icon URL pattern: `https://raw.githubusercontent.com/CodeEditorLand/Land/Current/Documentation/Manual/Assets/Icons/<icon-key>/icon.png`.
- Icon labels and keys in this catalog:

  | Icon label | Icon key |
  | --- | --- |
  | Default | default |
  | RustOnly | rustonly |
  | NodeFirst | nodefirst |
  | Full | full |
  | Bundled | bundled |
  | Embedded | embedded |
  | Reactor | reactor |

- The icon files are real assets under `Documentation/Manual/Assets/Icons/<icon-key>/`. At fill time verify every used URL returns HTTP 200. If an icon asset is renamed or removed, update the generated icon assets and the manual first; never point a release at an invented URL.
- The compact header is a centered `<p>` containing an `<img>` with `width="64"` and `height="64"`, followed by the centered `<h1>` with the unchanged release title and a centered plain-text description.
- The release page title metadata is still `Land - <profile>` and must not be edited during a body refresh. If the title or tag is wrong, stop and report it; do not repair it by creating another release.

## Profile modes

Read the profile fields and the manual prose; do not rely on a profile-name exception list beyond the named tooling families. The manual remains authoritative for exact caveats.

| Mode | Recognize by | Expected artifact family | Usage and caveats | Updater behavior |
| --- | --- | --- | --- | --- |
| Tauri desktop | `LandShell=Tauri`, excluding the tooling profiles below and the experimental `Grove` preset | Tauri pipeline: native binary, host bundle directories, portable package | Runnable desktop app unless release notes say otherwise. Run the native binary from the app directory. | Release profiles (`LandBundleRelease=true`) follow the release sign, notarize on macOS, and updater steps. Development profiles (`false`) do not imply signed, notarized or updater output. |
| Electron-compat | `LandShell=Electron` | Tauri pipeline binary and package | The Electron shell label is a legacy compat shim on Tauri. It does not run Electron and opens no window; the packaged profile is unsupported at runtime beyond build and package. Do not instruct anyone to install or run it as an Electron app. | Build and package only. No runnable updater or install path is defined. |
| Browser server | `LandShell=Browser` and `Product=Server`, preset `ServerBrowser` | Rest tree at `Element/Rest/Target/Microsoft/VSCode/`, `serve.js`, portable package | No Tauri window. Serve the workbench from the Rest tree with the Node `serve.js` command. | No Tauri installer or updater manifest is defined for server trees. |
| Browser worker | `LandShell=Browser` and preset `WorkerBrowser` | Rest tree, static worker output, portable package | The bundled browser workbench uses the Web Worker extension-host path. The Rest product is `Static`, not `Server`, so `serve.js` is not guaranteed and worker routes may have no HTTP entrypoint. Use the shell and workbench entry named by the preset. | No installer or updater manifest is defined. |
| GroveWeb browser | `LandShell=Browser` and preset `GroveWeb` | Rest static tree, portable package | Experimental/unavailable GroveWASM browser profile: no runnable Grove host is launched and extensions are disabled. The Rest product is not `Server`, so `serve.js` is not guaranteed. | No runnable host, installer or updater manifest is defined. |
| Node server | `LandShell=Node` and `Product=Server`, preset `ServerNode` | Rest tree with the Node HTTP entrypoint, portable package | Start the server from the Rest tree with Node and `serve.js`. No workbench UI is provided by a Tauri window. | No Tauri installer or updater manifest is defined. |
| Node headless | `LandShell=Node` and `Product=ExtensionHost`, preset `Headless` | Rest extension-host tree, portable package | Node shell with no workbench UI. The Rest product is `ExtensionHost`, not `Server`, so `serve.js` is not guaranteed and headless routes may have no HTTP entrypoint. | No installer or updater manifest is defined. |
| bundler-preparation | Profile family `bundler-preparation` (base and `-reactor`) | Tauri pipeline outputs and bundler inputs for the bundled workbench | Prepares bundler inputs and bundled workbench assets before a release or bundle step. Do not treat the result as a runnable application. | A development profile. No runnable install step and no updater manifest are implied. |
| OXC bundle | Profile family `oxc-bundle` (base and `-reactor`) | Tauri release pipeline outputs | Tauri bundled workbench build with OXC-oriented bundling and release settings. Follow the Tauri desktop rules and the manual caveats. | Release profile. Use the Tauri release signing and updater rules. |
| SWC bundle | Profile family `swc-bundle` (base and `-reactor`) | Tauri release pipeline outputs | Tauri bundled workbench build with SWC-oriented bundling and release settings. Follow the Tauri desktop rules and the manual caveats. | Release profile. Use the Tauri release signing and updater rules. |
| Grove desktop | `LandShell=Tauri` and preset `Grove` | Tauri pipeline with the Grove workbench | Experimental/unavailable GroveWASM profile: no runnable Grove host is launched and extensions are disabled. Keep the Tauri artifact paths, but do not present it as a supported runnable runtime. | Use the Tauri release or development behavior by `LandBundleRelease`, with the Grove limitation stated. |

## Platform artifacts table

The table has five columns and exactly three OS rows. Keep this structure even when no assets exist.

```
| Platform | Expected artifacts | Host segment | Status | Attached assets |
| --- | --- | --- | --- | --- |
| macOS | {{MACOS_EXPECTED_ARTIFACTS}} | `mac-x64` or `mac-arm64` | {{MACOS_ASSET_STATUS}} | {{MACOS_ATTACHED_ASSETS}} |
| Windows | {{WINDOWS_EXPECTED_ARTIFACTS}} | `win-x64` or `win-arm64` | {{WINDOWS_ASSET_STATUS}} | {{WINDOWS_ATTACHED_ASSETS}} |
| Linux | {{LINUX_EXPECTED_ARTIFACTS}} | `linux-x64` or `linux-arm64` | {{LINUX_ASSET_STATUS}} | {{LINUX_ATTACHED_ASSETS}} |
```

- Host labels are owned by `Runtime::Host::Label`: macOS uses `mac-x64` or `mac-arm64`, Windows uses `win-x64` or `win-arm64`, and Linux uses `linux-x64` or `linux-arm64`.
- For Tauri-based builds (Tauri desktop, Electron-compat, bundler-preparation, OXC/SWC bundle and Grove desktop), use the profile manual's target directory. Let `<target>` be `Element/Mountain/Target/<debug|release>`; use `debug` for Cargo profile `dev` and `release` for Cargo profile `release`.
  - macOS expected artifacts: `<target>/Mountain`; `<target>/bundle/macos/Mountain.app`; the portable package root `built/mac-x64|mac-arm64/<staging>/`. For release builds, the updater artifact is `Mountain.app.tar.gz` under `bundle/macos/` with its `.sig` when `Maintain Script Updater` runs.
  - Windows expected artifacts: `<target>/Mountain.exe`; installers under `<target>/bundle/nsis/` and `<target>/bundle/msi/`; the portable package root `built/win-x64|win-arm64/<staging>/`. For release builds, the updater artifacts are the NSIS/MSI installers and their `.sig` files when the release scripts run.
  - Linux expected artifacts: `<target>/Mountain`; packages under `<target>/bundle/deb/`, `<target>/bundle/rpm/` and `<target>/bundle/appimage/`; the portable package root `built/linux-x64|linux-arm64/<staging>/`. For release builds, the updater artifacts are those packages and their `.sig` files when the release scripts run.
  - Development profiles do not list updater artifacts as expected outputs. Add a short qualifier in the row for Electron-compat (build/package only, runtime unsupported), bundler-preparation (bundler inputs, not runnable), GroveWASM (experimental/unavailable) or other caveats from the manual.
- For Browser and Node builds, use the Rest tree directly. Do not invent a per-OS installer type; the owner tree is the artifact.
  - macOS expected artifacts: `Element/Rest/Target/Microsoft/VSCode/` (with `serve.js` only for a `Server` product); the portable package root `built/mac-x64|mac-arm64/<staging>/`. No installer or updater manifest is defined.
  - Windows expected artifacts: `Element/Rest/Target/Microsoft/VSCode/` (with `serve.js` only for a `Server` product); the portable package root `built/win-x64|win-arm64/<staging>/`. No installer or updater manifest is defined.
  - Linux expected artifacts: `Element/Rest/Target/Microsoft/VSCode/` (with `serve.js` only for a `Server` product); the portable package root `built/linux-x64|linux-arm64/<staging>/`. No installer or updater manifest is defined.
  - For non-Server Browser/Node profiles, state in the expected-artifact text that `serve.js` is not guaranteed. For Headless, state that there is no workbench UI and no guaranteed HTTP entrypoint. For GroveWeb, state the experimental/unavailable caveat.
- Asset status and attached-assets fields come from the release API, not from expectations:
  - `Pending` with `None` when that platform has no attached asset.
  - `Attached` with the actual attached file names (comma-separated) once assets are attached to that OS row.
  - If only some platforms have assets, the other rows stay `Pending`. The summary line below the table must match the API: total attached count and the count of `Attached` versus `Pending` platform rows.
- Portable package outputs are produced only when packaging is run. Listing the expected package root is not a claim that it exists. Do not add a portable package path to the Attached assets cell.
- Do not upload files, create a release or add an asset as part of a body refresh.

## Manual content rules

- Copy the "When to use this build" paragraphs verbatim from the profile manual except for the sanitizing below.
- Copy the narrative paragraphs of "How this build operates" before its first table. Change references to "the tables below" or "recorded below" to the matching "At a glance table" wording so they match this page layout. Keep every runtime caveat and compatibility note. Do not copy the property, dimension or Tier tables a second time; the page summarizes their values in At a glance and links the manual.
- Copy the resolved-environment table from the last `Key | Value` table in the manual "How this build operates" section. Convert a dash-only value to `unset`. The full Tier table stays in the manual.
- Copy the "Build and launch" shell block without its fences and keep its comments. Copy the paragraphs that follow the block as launch guidance, but omit the link list at the end of the section; the Manual references list owns the links.
- Remove manual reference-link syntax such as `[`Rest`][Rest]` and relative Markdown links. Keep the plain label. The release page must not contain link reference definitions from the manual source.
- Sanitize every piece of copied prose before assembling the body:
  - Map Unicode dash punctuation to U+002D (`-`).
  - Map non-breaking spaces and exotic spaces to one ASCII space.
  - Convert a dash-only table value to `unset`.
  - Strip emoji, variation selectors, ornaments and other unsupported non-ASCII characters.
  - Normalize runs of spaces and tabs and trim line edges.
  - Reject the result if any character is outside ASCII or if any Unicode category `Pd` character other than U+002D remains.
- Do not change the meaning of a caveat while sanitizing. If a manual states that a runtime is unsupported, experimental, unavailable, non-runnable or without a guaranteed HTTP entrypoint, that statement must survive in the release page.

## Manual references list

Each page links to the refreshed manuals with absolute `Current` branch URLs. Required links:

- Build manual index: `https://github.com/CodeEditorLand/Land/blob/Current/Documentation/Manual/README.md`
- All build profiles: `.../Documentation/Manual/Profiles/README.md`
- Profile manual: `.../Documentation/Manual/Profiles/<profile>.md`
- Route presets: `.../Documentation/Manual/Presets.md`
- Shell manual: `.../Documentation/Manual/Shells/<shell-slug>.md`, where `<shell-slug>` is the shell variant with `/` replaced by `-` (`Bundled-Workbench`, `Bundled-Browser`, `Mountain`, `Browser`, `Node`, `Electron`).
- Shells index: `.../Documentation/Manual/Shells/README.md`
- Flavor manuals: the flavor pages for the shell default flavor (`Full`, `Bundled`, `RustOnly`, `NodeFirst`, `Default`) plus `.../Documentation/Manual/Flavors/Reactor.md` for the Reactor relationship.
- Flavors index: `.../Documentation/Manual/Flavors/README.md`
- Reactor and Proactor cores: `.../Documentation/Manual/Reactor.md`
- Icon asset: the verified raw icon URL for the profile icon.
- Release channels: `.../Documentation/GitHub/ReleaseChannels.md`
- Building, BuildPipeline, BuildMatrix, ContinuousIntegration and EnvironmentVariables: `.../Documentation/GitHub/<name>.md`

List labels must be ASCII. Link all relevant refreshed GitHub documents; `ReleaseChannels.md` is required for every page.

## Install and usage writing guide

- Tauri desktop: state how to build, how to run the native binary from the app directory, that resource resolution is relative to the executable, and that host installers/bundles are listed above. Mention the portable package and `--BuiltRoot` when packaging is relevant. Do not overstate that a debug or development profile is signed or notarized.
- Electron-compat: state explicitly that no Electron runtime is used, Mountain opens no window for the Electron shell, and the profile is unsupported at runtime beyond build and package. Give build/package usage only.
- bundler-preparation: state that it prepares bundler inputs and bundled workbench assets and is not a runnable application. Do not give app launch steps.
- OXC/SWC bundle: use Tauri desktop usage and retain the OXC or SWC bundling description from the manual.
- Browser server and Browser worker: use the profile manual's launch guidance. Include the full Node command for `serve.js` only when the manual provides it:
  `node serve.js --start-server --host 127.0.0.1 --port <port> --without-connection-token --accept-server-license-terms --server-data-dir <dir>`
  For worker profiles, state that the Rest product is not `Server` and `serve.js` is not guaranteed.
- Node server: include the full `serve.js` command. Node headless: state that there is no workbench UI and no guaranteed `serve.js` or HTTP entrypoint.
- Grove desktop and GroveWeb: state that no runnable Grove host is launched and extensions are disabled. For GroveWeb, also state the missing `serve.js` guarantee.
- Keep the exact paths and commands from the profile manual. Do not invent flags, archive names or environment variables.

## Updater and verification writing guide

- Release profiles (`LandBundleRelease=true`) using Tauri: cover `Maintain Script Sign`, `Maintain Script Notarize` on macOS, and `Maintain Script Updater`. The updater script finds the host updater artifacts under `bundle/{macos,nsis,msi,appimage,deb,rpm}`, signs them, verifies the `.sig` files and writes `bundle/updater/latest.json`. `LAND_UPDATER_BASE_URL` owns manifest URLs; `LAND_UPDATER_PUBLISH_DIR` stages local output only. There is no remote upload in Maintain.
- Development profiles (`LandBundleRelease=false`): do not imply release signing, notarization or updater output. State that debug/development artifacts are local build outputs and that the updater script is a release step.
- Portable package verification: use `BUILD.json` and `SHA256SUMS.txt`; the package owner verifies package contents. Do not claim a package exists until its files are actually attached or present.
- Server profiles: no Tauri installer or updater manifest is defined for the Rest tree. Say so. Mention `serve.js` only where the Rest product is `Server`.
- Electron-compat, bundler-preparation and GroveWASM profiles: retain their non-runnable or unsupported caveats in the verification notes. Do not advertise an installer or updater for them.
- Every page ends this section with the rule that verified artifacts attach to this same release and that this page must be refreshed from the GitHub API after attachment. Never create a new dated or versioned release.
- Link `ReleaseChannels.md` and the refreshed `BuildPipeline.md`; `ReleaseChannels.md` owns channel identity, publication and later asset attachment.

## Release channel policy

Use this fixed text with `<profile>` replaced by the profile name:

> This release is the durable channel for `<profile>`. The release tag is the exact profile name and the title is `Land - <profile>`. The Land release set is the 96 generated profiles: 48 base route profiles plus their 48 `-reactor` variations, including debug/development and `bundler-preparation` profiles. There are no aggregate, date-stamped or version-stamped release channels.
>
> Initial publication carries 0 assets. Built binaries and application assets are attached later to this same release; a new build does not create a new release and does not rename this channel. Each profile, including each Reactor variation, has its own release. Release channel rules are owned by the GitHub release channels manual: https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ReleaseChannels.md. Publishing and asset attachment are separate authorized steps.

Do not change the policy per profile except for substituting the profile name. Do not use the policy section to claim that assets exist.

## Refresh procedure

1. Read the owners. Enumerate `.config/land/generated/profiles/*.toml` and verify there are 96 profiles, 48 base and 48 `-reactor`, all paired. Cross-check the 96 profile rows of `Documentation/Manual/README.md`; stop on any mismatch.
2. For each profile, read the TOML fields and the manual sections. Read Cargo features only from the manual property table. Compute the base, Reactor relationship, staging and package root from the owners.
3. Compute the icon key, verify the public raw icon URL and verify all link targets exist. Do not invent paths.
4. Build each body from the template skeleton. Validate that no placeholder remains and that the body is ASCII-only with U+002D as the only dash punctuation.
5. List all releases including drafts with `gh api repos/CodeEditorLand/Land/releases`. The 96 releases fit one page at `per_page=100`, but draft ordering can duplicate entries across pages at larger counts. Deduplicate by release ID, retry on an unstable listing, and never rely on a duplicate tag or duplicate ID. Confirm the final set before editing: exactly 96 releases, tags equal to the 96 generated profile names, titles equal to `Land - <profile>`, target Current, draft count equal to 96 while task-11 is unpublished, zero assets, and no obsolete aggregate IDs. Read the current draft/published state and assets from the API rather than assuming them.
6. Save each release's ID, tag, title, draft flag, target, prerelease flag and asset list. Map the profile name to its release ID. Verify the tags and titles against the profile catalog before touching anything. If the set is not exactly the expected 96, stop and report.
7. PATCH each release by ID with a JSON payload containing explicit `tag_name`, `name` and `body`. Keep the title and tag identical. Do not send `draft`, `prerelease`, `make_latest` or asset changes during a page refresh. If a PATCH fails, stop and report the partial state; do not create a replacement release.
8. Re-list and verify all 96 pages: ID, tag, title, state, target, zero assets and tags endpoint unchanged by the body refresh; template structure and profile-specific content present; all bodies ASCII-only; titles and tags unchanged; bodies unique. Verify the tags endpoint is still empty while drafts remain, or returns the 96 tags after publication.
9. Refresh only the affected pages when a single profile, asset state or mode changes. Refresh all 96 pages for a global template, link or channel-policy change.
10. After a build attaches assets, refresh that profile's page from the GitHub API: counts, per-OS status, attached asset names and verification notes. Do not create a new release for the build.

## Publishing and asset lifecycle

- A body refresh never changes draft state. Publishing is done only by the separately authorized publishing task. Publish by release ID with explicit `tag_name`, `name`, `body`, `draft=false`, `prerelease=false` and `make_latest=false`. Publishing creates the fixed Git tag for the profile. Never duplicate a tag or create a second release for the same profile. Always include `tag_name` in a draft PATCH to avoid GitHub's `untagged-...` placeholder.
- Assets attach to the existing release for the profile. Use ASCII hyphen-minus only in asset file names. After publication the future upload command is `gh release upload <tag> <files> --clobber`; during draft state use the release's `upload_url` with an authenticated request. Maintain itself does not upload; no release-upload workflow or upload command is checked in.
- `LAND_UPDATER_PUBLISH_DIR` only stages local updater output. It does not attach assets or publish a release.
- The release page reports `Pending` until assets exist. After attachment, update status and attached asset names, then verify the page against the API. Do not update the page from local build output alone.
- Publishing leaves the body unchanged only when the body is already accurate. If assets are attached, refresh the page before or after publication so the body states the real asset state.

## Verification checklist

- [ ] Template file is ASCII-only and uses only U+002D as dash punctuation.
- [ ] All 96 generated profiles are covered, with 48 base and 48 Reactor pairs.
- [ ] Every body has the icon, centered title `Land - <profile>`, centered short description, At a glance table, When to use, What this variant includes, Resolved environment, Build and launch, Platform artifacts, Install and usage, Updater and verification, Manual references and Release channel policy sections.
- [ ] The OS table has macOS, Windows and Linux rows, expected artifact types, host segments, per-row status and attached-assets cells.
- [ ] All rows are `Pending` with `None` and a count of `0` unless the GitHub API lists attached assets.
- [ ] All profile-specific values match the generated TOML, the generated manual and the plan/package owners.
- [ ] Cargo features come from the profile manual property table.
- [ ] Every icon URL returns HTTP 200 and every manual link target exists.
- [ ] No placeholder text remains in any release body.
- [ ] All 96 release tags, titles, IDs, targets and lifecycle states are unchanged from the pre-refresh snapshot; still 96 releases; no aggregate IDs; no duplicate tags; zero assets unless assets were actually attached.
- [ ] Tags endpoint is empty while all releases are drafts, and returns 96 tags only after authorized publication.
- [ ] No release was published, created, deleted or given an asset by the refresh.
- [ ] No repository files outside `.github` were changed by the page refresh, and no workflow was modified.

## Release page skeleton

Copy only the lines between the two markers. Replace every placeholder; do not copy these instructions into a release body.

<!-- BEGIN RELEASE PAGE SKELETON -->
<p align="center">
  <img src="{{ICON_URL}}" width="64" height="64" alt="{{ICON_LABEL}} icon" />
</p>

<h1 align="center">{{TITLE}}</h1>

<p align="center">{{DESCRIPTION}}</p>

## At a glance

| Field | Value |
| --- | --- |
| Profile | `{{PROFILE}}` |
| Base profile | `{{BASE_PROFILE}}` |
| Reactor variation | {{REACTOR}} |
| Paired profile | `{{PAIRED_PROFILE}}` |
| Shell | `{{SHELL}}` |
| Shell variant | `{{SHELL_VARIANT}}` |
| Preset | `{{PRESET}}` |
| LandRoute | `{{LAND_ROUTE}}` |
| Workbench | `{{WORKBENCH}}` |
| Extension host | `{{EXTENSION_HOST}}` |
| Transport | `{{TRANSPORT}}` |
| Compile | `{{COMPILE}}` |
| Shell default flavor | {{SHELL_FLAVOR}} |
| Product flavor key | `{{PRODUCT_FLAVOR}}` |
| Icon | {{ICON_LABEL}} (`{{ICON_KEY}}`) |
| Cargo profile | `{{CARGO_PROFILE}}` |
| Cargo features | `{{CARGO_FEATURES}}` |
| Release flag | `{{RELEASE_FLAG}}` |
| Rest product | `{{REST_PRODUCT}}` |
| Bundle mode | `{{BUNDLE_MODE}}` |
| Bundle variant | `{{BUNDLE_VARIANT}}` |
| Pack | {{PACK}} |
| Boot | `{{BOOT}}` |
| Staging | `{{STAGING}}` |
| Portable package | `{{PACKAGE_PATH}}` (when packaged) |
| Build output | `{{BUILD_OUTPUT}}` |

## When to use this build

{{WHEN_TO_USE}}

## What this variant includes

{{VARIANT_INCLUDES}}

## Resolved environment

| Key | Value |
| --- | --- |
{{RESOLVED_ENVIRONMENT}}

## Build and launch

```sh
{{BUILD_COMMANDS}}
```

{{LAUNCH_GUIDANCE}}

## Platform artifacts

| Platform | Expected artifacts | Host segment | Status | Attached assets |
| --- | --- | --- | --- | --- |
| macOS | {{MACOS_EXPECTED_ARTIFACTS}} | `mac-x64` or `mac-arm64` | {{MACOS_ASSET_STATUS}} | {{MACOS_ATTACHED_ASSETS}} |
| Windows | {{WINDOWS_EXPECTED_ARTIFACTS}} | `win-x64` or `win-arm64` | {{WINDOWS_ASSET_STATUS}} | {{WINDOWS_ATTACHED_ASSETS}} |
| Linux | {{LINUX_EXPECTED_ARTIFACTS}} | `linux-x64` or `linux-arm64` | {{LINUX_ASSET_STATUS}} | {{LINUX_ATTACHED_ASSETS}} |

Attached assets on this release: {{ATTACHED_ASSET_COUNT}}. Platform status: {{ASSET_STATE}}.

## Install and usage

{{INSTALL_USAGE}}

## Updater and verification

{{UPDATER_NOTES}}

## Manual references

{{MANUAL_REFERENCES}}

## Release channel policy

{{CHANNEL_POLICY}}
<!-- END RELEASE PAGE SKELETON -->
