# Other ways to install

Most projects should use the [npm package](../README.md#installation).

## Nix

```sh
nix run github:apemallet/rbxts-rs -- --version
nix profile install github:apemallet/rbxts-rs
```

Both build from source, on Linux and on Macs with Apple silicon. Add a version to pin one: `github:apemallet/rbxts-rs/v0.2.0`.

## Standalone programs

Every [release](https://github.com/apemallet/rbxts-rs/releases) includes `rbxtsc` for Windows, macOS and Linux, with
checksums in `SHA256SUMS`. Unpack the one for your system into a folder on your `PATH`.

## From source

Requires [rustup](https://rustup.rs), a C and C++ compiler and, on macOS and Linux, CMake.

```sh
rustup toolchain install 1.100.0 --profile minimal
cargo +1.100.0 install --locked --git https://github.com/apemallet/rbxts-rs --tag v0.2.0 rbxts_cli
```

Use `--rev <commit>` instead of `--tag` for an unreleased commit. The Rust version has to match `rust-toolchain.toml`.

## With plugins

[Plugins](../crates/rbxts_plugin/README.md) are compiled into `rbxtsc`, so projects that use them need their own build.
Copy `templates/compiler` and follow [the readme there](../templates/compiler/README.md). The template still builds
version 0.1.8 of the original project.

## Checking a build

`rbxtsc --build-info` prints the versions and commits of rbxts-rs and tsrs, the supported roblox-ts version and the
included plugins. `rbxtsc --version` prints the roblox-ts version, just like roblox-ts does.
