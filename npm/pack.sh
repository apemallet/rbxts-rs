#!/usr/bin/env bash
# Makes the npm packages of a release: one with the program of each system, and `rbxts-rs`, which depends on all of
# them. A package manager only downloads the one for its own system.
#   npm/pack.sh <version> <archives> <out>
# <archives> has what a release has, such as rbxtsc-linux-x64.tar.gz and rbxtsc-win32-x64.zip.
set -euo pipefail

version=$1 archives=$2 out=$3
root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$out"

pack() { # <file>, whose contents are in $work/<file>/package
	# Windows does not know which files are programs
	tar --mode=755 -czf "$out/$1.tgz" -C "$work/$1" package
}

dependencies=
for archive in "$archives"/rbxtsc-*; do
	system=$(basename "$archive" | sed -E 's/^rbxtsc-//; s/\.(zip|tar\.gz)$//')
	name=@rbxts-rs/$system
	package=$work/rbxts-rs-$system/package
	mkdir -p "$package"
	case "$archive" in
		*.zip) unzip -q "$archive" -d "$package" ;;
		*) tar -xzf "$archive" -C "$package" ;;
	esac
	# the programs for Linux need glibc
	libc=; [[ $system == linux-* ]] && libc=$'\n\t"libc": ["glibc"],'
	cat > "$package/package.json" <<JSON
{
	"name": "$name",
	"version": "$version",
	"description": "The program of rbxts-rs for $system",
	"license": "MIT",
	"repository": { "type": "git", "url": "git+https://github.com/apemallet/rbxts-rs.git" },
	"os": ["${system%-*}"],
	"cpu": ["${system#*-}"],$libc
	"preferUnplugged": true,
	"publishConfig": { "access": "public" }
}
JSON
	echo "The program of [rbxts-rs](https://www.npmjs.com/package/rbxts-rs) for $system. Install \`rbxts-rs\` instead." > "$package/README.md"
	pack "rbxts-rs-$system"
	dependencies+="${dependencies:+, }\"$name\": \"$version\""
done

package=$work/rbxts-rs/package
mkdir -p "$package"
cp "$root"/npm/rbxtsc.mjs "$root"/{README.md,LICENSE} "$package"
sed "s/\"version\": \"[^\"]*\"/\"version\": \"$version\"/; s|\"optionalDependencies\": {}|\"optionalDependencies\": { $dependencies }|" \
	"$root/npm/package.json" > "$package/package.json"
pack rbxts-rs
