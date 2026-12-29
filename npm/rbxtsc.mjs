#!/usr/bin/env node
// Runs the rbxtsc of this system.
import { spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";

const system = `${process.platform}-${process.arch}`;
const file = process.platform === "win32" ? "rbxtsc.exe" : "rbxtsc";
const program = fileURLToPath(new URL(`programs/${system}/${file}`, import.meta.url));

function fail(message) {
	console.error(`rbxts-rs: ${message}`);
	process.exit(1);
}
if (!existsSync(program)) {
	fail(`there is no rbxtsc for ${system}. It can be built from source: https://github.com/apemallet/rbxts-rs/blob/main/docs/installing.md`);
}

const child = spawn(program, process.argv.slice(2), { stdio: "inherit" });
// a terminal's Ctrl+C reaches rbxtsc by itself; this only waits for it to end
process.on("SIGINT", () => {});
for (const signal of ["SIGTERM", "SIGHUP"]) process.on(signal, () => child.kill(signal));
child.on("error", (error) => fail(`could not start ${program}: ${error.message}`));
child.on("exit", (code) => process.exit(code ?? 1));
