# rbxts-rs

A TypeScript to Luau compiler for Roblox in Rust, a descendant of roblox-ts. The README says what it aims for,
[`docs/internals.md`](docs/internals.md) how it works and where everything is.

## Rules

- **roblox-ts projects have to keep working.** The Luau does what roblox-ts's does. Differ where that makes games
  faster, errors clearer or fixes a bug, and list it in `docs/differences.md`.
- **A change of behaviour comes with a test that fails without it.** `RBXTS_RS_FIXTURE_UPDATE=1` writes the expected
  Luau of the fixtures again. Read that diff, and compare with roblox-ts's output where you didn't mean to differ.
- **Faster Luau is measured in Roblox** before it goes in, not guessed.
- **Windows, macOS and Linux.** Mind paths, letter case, links and file events. Tests make their folders in
  `rbxts_test_support::temp_dir()`.
- **Fix a flaky test, don't run it again.** With watch mode it can be a real bug.
- **This repository is public.** Try changes on real projects, but keep the names, code and output of private ones out
  of commits, issues and pull requests.
- Plugins build on `rbxts_plugin`, and scripts on what `rbxtsc` takes and prints. Both are public interfaces.
- Keep docs short, and write them for people who use roblox-ts.

## Commands

- `just setup`: once, for the packages that the tests need.
- `just build`: an optimized `rbxtsc` in `target/measure`, quicker to build than a release.
- `just test [filter]`: the tests.
- `just test-roblox-ts [ref]`: roblox-ts's own tests, built with rbxtsc. `tools/roblox-ts-commit` is the commit we are level with.
- `just ci`: everything a pull request is checked for. Run it before you call a change done.

## Pull requests and releases

- Never commit to `main`. Work on a branch of your own, in a git worktree if others work here too, and leave the
  branches and pull requests of others alone.
- The title is a conventional commit (`fix: ...`), because it becomes the commit and the line in the changelog.
- Merging the pull request titled `chore: release` publishes a version, so leave that to a maintainer.
- [`docs/tsrs.md`](docs/tsrs.md) has the steps to update tsrs, the type checker.
