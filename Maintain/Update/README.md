# Update

Dependency updates for Land, Element, and nothing else.

`sh Maintain/Update.sh` is the entry point. It reads `Policy.json` (what may
change, and who owns which dependency) and the manifests (what is declared
today). No script here carries a version of its own.

## Why this exists next to `Maintain/Fn/Update`

The Maintain tree's `Fn/Update/{Cargo,NPM,Composer}.sh` run at the repo root and
assume every manifest belongs to the repo. Land is not shaped like that:

- `Dependency/` is a **vendored fork tree** (a submodule). Its Tauri crates are
  redirected into Land's graph by `[patch.crates-io]` in `Land/Cargo.toml`.
  Bumping them from here would fight the patches.
- `Element/` is a set of submodules whose crates are workspace members, so
  `cargo update` at the root already covers them.
- `pnpm-workspace.yaml` lists `Dependency/*/NPM/**`, so `ncu` at the root would
  rewrite vendored `package.json` files.

So the boundary is explicit and enforced in code (`Program/Scope.ts`):
`Dependency/<Vendor>/` is a wrapper this repo owns; the fork below
`Dependency/<Vendor>/Dependency/` is not ours to update unless asked.

## Modes

`Policy.json` `mode`, or `--mode=`:

| Mode                | Authority          | Cargo                                                | npm       | First install                                            |
| ------------------- | ------------------ | ---------------------------------------------------- | --------- | -------------------------------------------------------- |
| `defined` (default) | the manifests      | `cargo update` within declared ranges                | untouched | `pnpm install`                                           |
| `outdated`          | the committed tree | nothing                                              | nothing   | `pnpm install --frozen-lockfile`, `cargo fetch --locked` |
| `latest`            | the registry       | `cargo upgrade --incompatible --ignore-rust-version` | `ncu -u`  | after rewrite                                            |

`outdated` is the "use the repository as shipped" answer for a fresh clone: the
vendored, possibly stale, Dependency pins stay exactly as committed. `latest` is
the "override it all" answer, and it is the only mode that writes a version.

## Registry: chain vs public (inside Policy.json)

`Policy.json`'s `registry` block splits every dependency in two:

- **chain** - patched or vendored (`tauri*`, `wry`, `tao`, `muda`, `tray-icon`).
  Land decides their version; the only legal value is `effectiveLatest[name]`.
  The availability layer never sees them.
- **public** - everything else. `cargo upgrade` / `ncu` propose, and
  `Policy.cargo.reject` / `Policy.npm.reject` decide.

Bumping the Tauri family is one edit to `effectiveLatest`, then
`sh Maintain/Update.sh pin`. `pin` writes `=x.y.z` into
`[workspace.dependencies]` and `[patch.crates-io]` (or a bare `x.y.z` when
`cargo.pinStyle` is `"caret"`), and expands unfinished ranges (`1` or `1.2`)
from `Cargo.lock`.

`cargo upgrade` takes one `--exclude <crate>` pair per rejected crate (the comma
form is silently ignored), and a rejected crate is also put back after the
command runs - that is the `restore rejected` write in `plan`. `latest` then
runs `cargo update`, because `cargo upgrade` rewrites `Cargo.toml` only and
leaves the lockfile stale.

## Where this differs from the DeepSeek governor

Deliberate, after reading its source:

| DeepSeek                                                                                   | Land                                                                                                                |
| ------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------- |
| `registry.json` sidecar + `update-policy.json`                                             | one `Policy.json`, `registry` block inside it                                                                       |
| only `effectiveLatest` keys govern; a name in `chain` but not there is public and bumpable | `chain` names the governed set; a chain name without `effectiveLatest` is _frozen_, never handed to `cargo upgrade` |
| policy file replaces the defaults whole (no per-field merge)                               | merged field by field over the defaults, so a partial file cannot silently drop a default                           |
| no dry run                                                                                 | `plan` / `--dry-run`                                                                                                |
| `strict` strips unknown entries                                                            | not implemented - deleting a dependency is not an update                                                            |
| `Guard` refuses the whole rewrite on any unknown section                                   | discovery only collects dependency sections, so the same entries are seen                                           |

## Commands

```sh
sh Maintain/Update.sh                    # apply, per Policy.json
sh Maintain/Update.sh plan               # show the plan, change nothing
sh Maintain/Update.sh install            # first install for the current mode
sh Maintain/Update.sh pin                # write registry pins + expand ranges
sh Maintain/Update.sh tools              # report required binaries
sh Maintain/Update.sh tools --install    # install what is missing
sh Maintain/Update.sh latest             # apply --mode=latest
sh Maintain/Update.sh dangerous          # apply --mode=latest --dangerous

sh Maintain/Update/Cargo.sh              # cargo only
sh Maintain/Update/NPM.sh                # npm only
sh Maintain/Update/Python.sh             # python only (report-only by default)
```

Flags: `--mode=defined|outdated|latest`, `--ecosystem=cargo|npm|python`,
`--dangerous`, `--dry-run`.

## Dangerous

`dangerous.dependents` lets `latest` write inside the fork roots named in
`dangerous.repos` (default: `Dependency/Tauri/Dependency`). That is what an
upstream bump would do, and it can break the patch set, because those crates'
own dependency lists then disagree with the `[patch.crates-io]` versions Land
pins. `Dependency/Microsoft/Dependency/Editor` is deliberately not a repo root:
it is not in the Cargo workspace and is not this repo's to bump.

Nothing is ever committed, staged, or submodule-bumped by this pass.

## Output

`plan` and `apply` print one line per action:

```
  cargo  command  cargo upgrade --incompatible --ignore-rust-version  <dir>
  cargo  write    wry =0.55.0 -> =0.55.1 (registry)                  <file>
  refuse bincode  rejected by Policy.cargo.reject                     <file>
  note   python: requirements.txt has no lockfile - report only
```

`refuse` is not noise: it is the list of entries the pass saw and did not touch.
A run that hides a refusal is a run that lied.

## Performance

Discovery asks git, not the filesystem: `git ls-files` per repo through
`.gitmodules`. On this volume a filesystem walk of the same tree takes ~50 s;
the git query takes ~1-3 s. Cold OS caches still make the first run slower.

## Requirements

`Land/requirements/` declares the tooling (`Binaries.json`, `Packages.json`).
`sh requirements/Install.sh --install` installs what is missing, at the pinned
version.
