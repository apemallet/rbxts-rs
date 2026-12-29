# Installing outside npm, and a project's own compiler

Until the first release here, the downloads below are the original project's.

The main way to use rbxts-rs is now a project's own `compiler/` folder (below, "A project's own compiler"): its
launcher downloads, or builds, the exact compiler the project pins, plugins included, on every machine and in CI. The
ways in this section install a compiler outside any project: a plain `rbxtsc`, or a plugin build.

Each version goes into a folder of its own, so projects on different versions live side by side (`<tools>` is any
folder you keep them in). Install an exact version, never a range: upgrading is a deliberate change of folder.

**Rokit (Windows x64): a release binary as a tool.** [Rokit](https://github.com/rojo-rbx/rokit) installs a release's
binary and puts it on the path:

```sh
rokit add rbxts-rs/rbxts-rs@0.1.8 rbxtsc
```

That adds `rbxtsc = "rbxts-rs/rbxts-rs@0.1.8"` to the `rokit.toml` (the project's, or with `--global` the user's):
the key names the command, `rbxtsc build`. Name an exact version; moving to another is editing that line (or `rokit
add` again) and `rokit install`. It is the plain `rbxtsc`, without plugins.

**Windows x64: download a release.** Each [release](https://github.com/rbxts-rs/rbxts-rs/releases) has
`rbxts-rs-<version>-windows-x64.zip` (`rbxtsc.exe`, the license files and the README) and its SHA-256 in the
release notes. Unzip it into `<tools>/rbxtsc-<version>/bin/`, for example for 0.1.8:

```powershell
$v = "0.1.8"; $zip = "rbxts-rs-$v-windows-x64.zip"
Invoke-WebRequest "https://github.com/rbxts-rs/rbxts-rs/releases/download/v$v/$zip" -OutFile $zip
(Get-FileHash $zip -Algorithm SHA256).Hash   # compare with the release notes
Expand-Archive $zip -DestinationPath "<tools>/rbxtsc-$v/bin"
```

**Any platform: build a release tag with Cargo.** Linux and macOS have no prebuilt binary: build one this way, or let a
project's `compiler/` build it (`templates/compiler/README.md`, "Building with Rust"). Besides rustup, a build needs a
C and C++ compiler and, on Linux and macOS, CMake (`cmake` on the PATH); that section lists them per platform.

```sh
# once: the Rust version rbxts-rs pins (rust-toolchain.toml)
rustup toolchain install 1.100.0 --profile minimal
# plain rbxtsc (no plugins), from this repository
cargo +1.100.0 install --locked --git https://github.com/rbxts-rs/rbxts-rs --tag v0.1.8 rbxts_cli --root <tools>/rbxtsc-0.1.8
# a plugin build, for example Flamework's rbxtsc-fw from flamework-rs, one folder per version
cargo +1.100.0 install --locked --git https://github.com/rbxts-rs/flamework-rs --tag v<version> rbxtsc_fw --root <tools>/fw-<version>
```

That gives `<tools>/rbxtsc-0.1.8/bin/rbxtsc` and `<tools>/fw-<version>/bin/rbxtsc-fw` (`.exe` on Windows); `--rev
<commit>` instead of `--tag` builds an unreleased commit.
`+1.100.0` is the `channel` of the `rust-toolchain.toml` at the rev you install: `cargo install --git` builds with
the toolchain of the folder it runs in, not the package's, so with an older default toolchain it fails with
"requires rustc 1.100 or newer".
`--locked` builds with the repository's `Cargo.lock` (without it, `cargo install` resolves the dependencies again).
`cargo install` uses the `release` profile (fat LTO), so it builds slowly, in a temporary target directory removed
afterwards.

- **A project** points its `package.json` build script at its version's folder:
  `"build": "<tools>/fw-<version>/bin/rbxtsc-fw build"` (or `<tools>/rbxtsc-<version>/bin/rbxtsc build`), with the same
  arguments as stock `rbxtsc` (`-w` for watch mode).
- **Upgrading** is pointing the script at another folder (with a plugin build, together with the plugin's npm
  packages); **removing** a version is deleting its folder, or `cargo uninstall <crate> --root <dir>`.
- **What a binary contains:** `rbxtsc --build-info` (and `rbxtsc-fw --build-info`) prints it as `key: value` lines;
  `--version` prints the roblox-ts version, as stock does.

```text
rbxts-rs-version: 0.1.8
rbxts-rs-commit: <the rbxts-rs commit it was built from, or unknown>
rbxts-rs-dirty: <true when the tracked files it was built from had uncommitted changes, false, or unknown>
tsrs-commit: <the tsrs commit>
roblox-ts-version: 3.0.0
plugin: <name> <version>
```

There is one `plugin` line per compiled-in plugin, none for the plain `rbxtsc`. Lines may be added later; the keys
above keep their meaning. A build from a git dependency (`cargo install --git`, or a plugin workspace such as
flamework-rs depending on rbxts-rs by rev) reports the pinned rbxts-rs commit; a copy without git history reports
`unknown`. `rbxts-rs-dirty` looks at the workspace `Cargo.toml`, `Cargo.lock` and `rust-toolchain.toml` and at `rbxts_cli`
and the crates it depends on, without their tests (`crates/rbxts_cli/build.rs`); edits elsewhere in the checkout do
not count.

## A project's own compiler (`templates/compiler`)

A project carries its compiler in a `compiler/` folder: a standalone Cargo package (`Cargo.toml` with its own
`[workspace]`, `Cargo.lock`, `rust-toolchain.toml`, `.cargo/config.toml`, `src/main.rs` registering its plugins), a
`preset.json` and a Node launcher, `rbxtsc.mjs` (`node compiler/rbxtsc.mjs build`). The binary is not committed: the launcher keeps it in
`compiler/bin/<target triple>/` with a stamp of the config hash it was made from, downloads the release's prebuilt
binary when the config still hashes to the preset, and otherwise offers to build it with Rust. `templates/compiler`
is the plain one (`rbxtsc`, no plugins), the source the template repositories copy; its README covers running,
building, adding a plugin and changing versions. `node tools/test-launcher.mjs` tests the launcher (also run by
`cargo test -p rbxts_cli --test launcher`).

The skeleton's release profile is thin LTO over 16 codegen units, chosen by measuring a clean build of the package
(rbxts-rs 0.1.0, fresh target folder, one desktop PC) and the binary's clean no-plugin builds of a real project
(about 600 files) and of roblox-ts's tests project (7 rounds, interleaved, medians):

| Profile | Build | Binary | Real project | Tests project |
| --- | --- | --- | --- | --- |
| fat LTO, 1 codegen unit (the workspace `release`) | 5 min 18 s | 21.2 MB | 1436 ms | 548 ms |
| thin LTO, 16 codegen units (chosen) | 2 min 27 s | 22.7 MB | 1465 ms (+2%) | 577 ms (+5%) |
| no LTO, 16 codegen units (`measure`) | 1 min 37 s | 22.8 MB | 1602 ms (+12%) | 646 ms (+18%) |

### Release notes: the prebuilt binary

The preset's binary is built from `templates/compiler` itself, so the preset's config hash is the hash of the files it
was built from: `node tools/release-binary.mjs` builds it (release profile, temporary target folder) and writes
`rbxts-rs-<version>-windows-x64.zip` and the fixed-name `rbxtsc-windows-x64.zip` (the binary as the only executable,
LICENSE, THIRD-PARTY-NOTICES.md and the README as git has them at the tag), and prints the preset's `binaries` entry
and the config hash. It publishes nothing. The skeleton pins `rbxts_cli` by git tag and `Cargo.lock` records that git
source, so a release binary is built from the pushed tag, never through a `[patch]` (which rewrites the lock and the
hash). The build is reproducible: two runs give byte-identical zips. The skeleton's `.cargo/config.toml` links Windows
binaries with `/Brepro` (no link time, a content-hashed debug id), and the tool ignores rustflags from the environment
and maps Cargo's home and the target folder out of the binary's paths (`--remap-path-prefix`). The order:

1. push the tag `v<version>`;
2. point `templates/compiler` at it (`rbxts_cli`'s `tag`, `cargo update -p rbxts_cli` there, `preset.json`'s
   `version` and `config`, `binaries` emptied) and commit: `node templates/compiler/rbxtsc.mjs --where` prints the
   config hash (`config:`) once the other edits are made, and the release tool refuses a preset whose `config` or
   `version` does not match the skeleton;
3. build with `node tools/release-binary.mjs`;
4. create the GitHub release for the tag with the two zips;
5. write the printed url and sha256 into `preset.json`'s `binaries` and commit;
6. measure the release binary against stock roblox-ts with `node bench/release-bench.mjs <config.json>` (clean builds
   and watch rebuilds of a few projects, interleaved; the config names the projects and commands and stays out of
   the repo when a project is private) and record the tables under "Per release" in `bench/RESULTS.md`, with the
   same projects as the previous release where possible; the release notes get a short "Performance" line that
   links there.

The tool's header has the details. Steps 2 and 5 land after the tag, so the skeleton inside a tag's own tree pins the
previous release.

The same tool builds a plugin repo's release from its project's skeleton, flamework-rs's from flamework-template's
`compiler/`: `node tools/release-binary.mjs --skeleton <template>/compiler --repo <plugin repo>`. The text files and the
lock it checks come from `--repo` at `v<version>`, the version is the tag of the skeleton's dependency on that repo
(its git URL is the repo's `origin`; `--version-crate` names another), and the zips are
`<repo>-<version>-<platform>.zip` and `<bin>-<platform>.zip` (`flamework-rs-0.1.0-windows-x64.zip`,
`rbxtsc-fw-windows-x64.zip`), with the url under the `origin`'s GitHub releases (`--name` and `--releases` override
them). The lock check then compares rbxts-rs's crates too: git packages on both sides.
