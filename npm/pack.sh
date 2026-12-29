#!/usr/bin/env bash
# Makes the npm package of a release, with the programs of every system: npm, pnpm and Bun install it by its link.
#   npm/pack.sh <version> <programs> <out>
# <programs> has a folder per system, such as linux-x64/rbxtsc and win32-x64/rbxtsc.exe.
set -euo pipefail

version=$1 programs=$2 out=$3
root=$(cd "$(dirname "$0")/.." && pwd)
folder=$(mktemp -d)
trap 'rm -rf "$folder"' EXIT

mkdir "$folder/package"
cp "$root"/npm/{package.json,rbxtsc.mjs} "$root"/{README.md,LICENSE,THIRD-PARTY-NOTICES.md} "$folder/package"
cp -r "$programs" "$folder/package/programs"
find "$folder/package/programs" -type f -exec chmod 755 {} +
sed -i "s/\"version\": \"[^\"]*\"/\"version\": \"$version\"/" "$folder/package/package.json"
mkdir -p "$out"
tar -czf "$out/rbxts-rs.tgz" -C "$folder" package
