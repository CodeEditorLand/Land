# Require

What this tree needs installed before `Maintain update` can work, declared
once, in JSON.

| File                  | Holds                                                                                                      |
| --------------------- | ---------------------------------------------------------------------------------------------------------- |
| `Binaries.json`       | tools that must exist on PATH (node, pnpm, cargo, git), with a probe and a per-platform installer          |
| `Packages.json`       | pinned packages the availability layer needs (`npm-check-updates`, `cargo-edit`), with the kind of install |
| `../requirements.txt` | the Python side (ruff) and the human notes about system tools                                              |

`Maintain update tools` probes every binary and installs only what is missing.

```sh
Element/Maintain/Target/release/Maintain update tools            # report
Element/Maintain/Target/release/Maintain update tools --install  # install
```

A probe is both the presence check and the version report, so the output is the
answer to "can this machine run the update pass, and with what".

Version bumps belong here, not in a shell script: `Packages.json` pins
`npm-check-updates@18` and `cargo-edit@0.13`, and `Maintain update tools`
installs exactly those.
