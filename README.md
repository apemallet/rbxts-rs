# rbxts-rs

The [roblox-ts](https://github.com/roblox-ts/roblox-ts) compiler rewritten in Rust: TypeScript to Luau, many times
faster. You write the same TypeScript, call the same `rbxtsc`, and get the same Luau.

| A game with 1,410 output files | roblox-ts | rbxts-rs |
| --- | --- | --- |
| Clean build | 14 to 20 s | 2 s |
| Rebuild after saving a file | 7 s | 0.3 s |
| Rebuild after saving a file that many others import | 14 s | 1.1 s |

It checks types with [tsrs](https://github.com/oxc-project/tsrs), the Rust port of TypeScript 7.

## What we aim for

- **The same output as roblox-ts.** Where it differs, it fixes a bug, and
  [the list](crates/rbxts_bench/parity/divergences.json) says which.
- **One simple install** on Windows, macOS and Linux.
- **Any package manager:** npm, pnpm and Bun, in a single game or a workspace. Bun workspaces that keep their packages
  at the root don't work yet.
- **Maintained:** something broken or missing? Open an [issue](https://github.com/apemallet/rbxts-rs/issues).

## Install

There is no release yet, so for now it is built from source. This needs [Rust](https://rustup.rs), a C++ compiler, and
CMake on macOS and Linux:

```sh
cargo +1.100.0 install --locked --git https://github.com/apemallet/rbxts-rs rbxts_cli
```

Then [change your tsconfig](docs/upgrading.md) to what TypeScript 7 expects, and use `rbxtsc` as before:

```sh
rbxtsc build
rbxtsc -w
```

TypeScript transformers don't run in it. A [plugin](crates/rbxts_plugin/README.md) is written in Rust and compiled in,
and [flamework-rs](https://github.com/rbxts-rs/flamework-rs) is one for Flamework.

## Develop

With [just](https://just.systems) and Node installed:

```sh
just setup    # once: the packages that the tests need
just test
just ci       # everything a pull request is checked for
```

[How it works](docs/internals.md), its [design](docs/design.md), and [updating tsrs](docs/tsrs.md).

## Credits

This started as [rbxts-rs/rbxts-rs](https://github.com/rbxts-rs/rbxts-rs) by Catargo, who wrote everything up to version
0.1.8. It is a port of roblox-ts. MIT licensed (`LICENSE`); `THIRD-PARTY-NOTICES.md` lists the works it builds on.
