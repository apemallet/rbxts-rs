#!/usr/bin/env node
// Runs the rbxtsc of this system, which is in a package of its own.
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join } from "node:path";

function fail(message) {
	console.error(`rbxts-rs: ${message}`);
	process.exit(1);
}

const name = `@rbxts-rs/${process.platform}-${process.arch}`;
const { optionalDependencies } = JSON.parse(readFileSync(new URL("package.json", import.meta.url), "utf8"));
if (!(name in optionalDependencies)) {
	fail(`there is no program for ${process.platform}-${process.arch}. It can be built from source: https://github.com/apemallet/rbxts-rs/blob/main/docs/installing.md`);
}
let program;
try {
	const folder = dirname(createRequire(import.meta.url).resolve(`${name}/package.json`));
	program = join(folder, process.platform === "win32" ? "rbxtsc.exe" : "rbxtsc");
} catch {
	fail(`the package ${name} is not installed. Install again with optional dependencies, so without --omit=optional or --no-optional. If that changes nothing, delete node_modules and the lock file first.`);
}

const child = spawn(program, process.argv.slice(2), { stdio: "inherit" });
// a terminal's Ctrl+C reaches rbxtsc by itself; this only waits for it to end
process.on("SIGINT", () => {});
for (const signal of ["SIGTERM", "SIGHUP"]) process.on(signal, () => child.kill(signal));
child.on("error", (error) => fail(`could not start ${program}: ${error.message}`));
child.on("exit", (code) => process.exit(code ?? 1));
