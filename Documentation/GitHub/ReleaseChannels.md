# GitHub Release Channels

Every generated build profile in [`Land`][Land] has one durable GitHub release.
The release set is the profile catalog itself: **96** releases, made of the
**48** base route profiles and their **48** `-reactor` variations. The
debug/development profiles and `bundler-preparation` are included; every
generated profile owns a channel.

The former aggregate release channels are retired. There are no aggregate,
date-stamped or version-stamped release channels.

## Channel identity

| Property            | Rule                                                                                                                                                              |
| ------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Catalog             | `.config/land/generated/profiles/<profile>.toml`; `Common::Domain::Route::Profiles::Const` holds the 48 base rows, and each row has a `<profile>-reactor` sibling |
| Count               | 96 releases: 48 base profiles plus 48 `-reactor` variations                                                                                                       |
| Tag                 | The exact generated profile name, for example `debug`, `debug-electron-bundled-reactor`, `bundler-preparation` or `web-browser-reactor`                           |
| Title               | `Land - <profile>`; for example, the `debug-electron-bundled-reactor` release is titled `Land - debug-electron-bundled-reactor`                                   |
| Metadata            | ASCII-only; U+002D (`-`) is the only dash punctuation                                                                                                             |
| Initial publication | Published with **0 assets** as a durable channel                                                                                                                  |
| Later assets        | Built binaries and application assets are attached to the same release                                                                                            |
| Build cadence       | A new build adds assets to the existing release for its profile; it does not create a dated or version-based release                                              |

Release names use the profile only. A `ProductVersion` value, a date, a build
identifier or a git revision never appears in a release tag or title.

## Selecting a channel

`Maintain Build --Profile <profile>` builds a generated profile; the release
channel for that build is the release tagged `<profile>`. The generated profile
set is fixed by the catalog above, so the 96 profile names are also the 96
release tags.

Only those generated profiles are release channels. Shell variants
(`--Variant <name>`), flavor overlays (`--Flavor <name>`), route presets and
generated `cargo land-<profile>` build aliases are selectors for a build, not
release channels. A command-line composition that is not one of the 96 generated
profiles has no release channel of its own.

## Publishing and attaching assets

1. Build the profile: `Maintain Build --Profile <profile>`.
2. Produce and process the distribution files on the host that owns the signing
   material: `Maintain Script Sign`, `Maintain Script Notarize` on macOS, then
   `Maintain Script Updater`.
3. Attach the built binaries and application assets to the existing release
   whose tag is `<profile>` and whose title is `Land - <profile>`.
4. Keep that release as the durable channel for the profile. Later builds attach
   their assets to the same release; they do not mint a new release name.

The releases are published with zero assets first, so a channel can exist before
any build output is available. Built binaries and application assets are
attached later, once they are produced. Attaching assets to a GitHub release is
a separate step from `Maintain Build`: `Maintain` performs no network upload and
the repository checks in no release-upload workflow or upload command.
`LAND_UPDATER_PUBLISH_DIR` only stages the updater manifest and artefacts in a
local directory.

## Reference

- [GitHub Releases](https://github.com/CodeEditorLand/Land/releases)
- [Building][BuildingDoc]
- [BuildPipeline][BuildPipelineDoc]
- [BuildMatrix][BuildMatrixDoc]
- [ContinuousIntegration][ContinuousIntegrationDoc]
- [Generated Build Manual][BuildManualDoc]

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
[BuildManualDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/Manual/README.md
[BuildMatrixDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildMatrix.md
[BuildPipelineDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[BuildingDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
[ContinuousIntegrationDoc]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/ContinuousIntegration.md
