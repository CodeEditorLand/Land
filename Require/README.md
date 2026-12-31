# Require

What this tree needs installed before `Maintain Update` can work, declared once,
in JSON.

| File                  | Holds                                                                                                      |
| --------------------- | ---------------------------------------------------------------------------------------------------------- |
| `Binaries.json`       | tools that must exist on PATH (`node`, `pnpm`, `cargo`, `git`), with a probe and a per-platform installer  |
| `Packages.json`       | pinned packages the availability layer needs (`npm-check-updates`, `cargo-edit`), with the kind of install |
| `../requirements.txt` | the Python side (`ruff`) and the human notes about system tools                                            |

`Maintain Update Tools` probes every binary and package in the two files and
reports its presence and version. `--Install` adds the missing pinned packages
(`pnpm add -g` for `npm-global`, `cargo install --locked` for `cargo`); a
missing binary still fails the pass with its per-platform installer printed.

```sh
Element/Maintain/Target/release/Maintain Update Tools            # report
Element/Maintain/Target/release/Maintain Update Tools --Install  # install missing packages
```

A probe is both the presence check and the version report, so the output is the
answer to "can this machine run the update pass, and with what".

Version bumps belong here, not in a shell script: `Packages.json` pins
`npm-check-updates@18` and `cargo-edit@0.13`, and
`Maintain Update Tools --Install` installs exactly those.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
