# Task runner. Run `just` to list the recipes. The `ci-*` recipes are what GitHub Actions runs.

set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-NonInteractive", "-Command"]

[private]
default:
    @just --list --unsorted

# install the @rbxts packages that the tests link into their projects
[group("dev")]
setup:
    npm ci --prefix tools/test-packages --no-audit --no-fund

# build rbxtsc into target/measure, without the slow link step of a release
[group("dev")]
build:
    cargo build --profile measure --bin rbxtsc

# run the tests, optionally filtered, e.g. `just test watch`. More at once can take over 20 GB of memory
[group("dev")]
test *filter:
    cargo test --workspace --profile measure {{ filter }} -- --test-threads 4

# format the code
[group("dev")]
format:
    cargo fmt --all

# run every check of a pull request
[group("ci")]
ci: ci-format ci-lint setup ci-test

[group("ci")]
ci-format:
    cargo fmt --all --check

[group("ci")]
ci-lint:
    cargo clippy --workspace --all-targets --profile measure --locked -- -D warnings

[group("ci")]
ci-test:
    cargo test --workspace --profile measure --locked --no-fail-fast -- --test-threads 4
