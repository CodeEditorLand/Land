# requirements

What this tree needs installed before `Maintain/Update.sh` can work, declared
once, in JSON.

| File                  | Holds                                                                                                      |
| --------------------- | ---------------------------------------------------------------------------------------------------------- |
| `Binaries.json`       | tools that must exist on PATH (node, pnpm, cargo, git), with a probe and a per-platform installer          |
| `Packages.json`       | pinned packages the availability layer needs (`npm-check-updates`, `cargo-edit`), with the kind of install |
| `Install.sh`          | probe everything, install only what is missing                                                             |
| `../requirements.txt` | the Python side (ruff) and the human notes about system tools                                              |

```sh
sh requirements/Install.sh            # report
sh requirements/Install.sh --install  # install what is missing
```

A probe is both the presence check and the version report, so the output is the
answer to "can this machine run the update pass, and with what".

Version bumps belong here, not in a shell script: `Packages.json` pins
`npm-check-updates@18` and `cargo-edit@0.13`, and `Install.sh` installs exactly
those.
