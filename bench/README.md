# Measuring

Use the `measure` profile (`just build`) or a release, never a debug build. Other programs move the times by two or
three times, so close what you can, and run both compilers in turns instead of one after the other.

**A build and its steps:**

```sh
cargo build --profile measure --bin rbxts-bench
cd <a project>
rbxts-bench load      # parsing and checking alone
rbxts-bench build     # everything
```

**Against roblox-ts, on Windows:** `node bench/release-bench.mjs <config.json>` runs clean builds and rebuilds of both in
turns. It edits a file that nothing imports and the one that most files import. The file's first lines describe the
config, which can stay outside of the repository.

**The Luau:** time it in Studio with `--!optimize 2`, which is what live games run. Studio itself uses 1. Take the
shortest of many rounds, and try lists of several sizes.

The numbers in the main README come from a game with 1,410 output files, on Windows with 12 threads.
