// Runs roblox-ts's own tests with rbxtsc: builds its tests project, runs it in Lune, and builds each file that has to
// be refused. `node tools/roblox-ts-tests.mjs [ref]`; needs git, npm, rojo and lune on the PATH, and `just build`.
// Without a ref it takes `tools/roblox-ts-commit`, the last commit whose changes are in rbxts-rs.
import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { availableParallelism } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const windows = process.platform === "win32";
const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const target = resolve(root, process.env.CARGO_TARGET_DIR ?? "target");
const rbxtsc = process.env.RBXTSC ?? join(target, "measure", windows ? "rbxtsc.exe" : "rbxtsc");
const checkout = join(target, "roblox-ts");
const tests = join(checkout, "tests");

function run(command, args, options = {}) {
	const { status, error } = spawnSync(command, args, { stdio: "inherit", ...options });
	if (error || status !== 0) {
		console.error(`${command} ${args.join(" ")} failed${error ? `: ${error.message}` : ""}`);
		process.exit(1);
	}
}

const readJson = file => JSON.parse(readFileSync(file, "utf8").replace(/^\s*\/\/.*$/gm, ""));
const writeJson = (file, value) => writeFileSync(file, JSON.stringify(value, undefined, "\t"));

const ref = process.argv[2] ?? readFileSync(join(root, "tools", "roblox-ts-commit"), "utf8").trim();
mkdirSync(checkout, { recursive: true });
if (!existsSync(join(checkout, ".git"))) {
	run("git", ["init", "-q", checkout]);
}
run("git", ["-C", checkout, "fetch", "-q", "--depth", "1", "https://github.com/roblox-ts/roblox-ts", ref]);
run("git", ["-C", checkout, "checkout", "-q", "--force", "FETCH_HEAD"]);
run("npm ci --no-audit --no-fund", [], { cwd: tests, shell: true });

// what docs/upgrading.md says to change
const config = readJson(join(tests, "tsconfig.json"));
const { downlevelIteration, baseUrl, ...options } = config.compilerOptions;
config.compilerOptions = {
	...options,
	module: "preserve",
	moduleResolution: "bundler",
	types: ["types", "compiler-types"],
	paths: { "*": [`./${baseUrl}/*`] },
};
writeJson(join(tests, "tsconfig.json"), config);

const flags = ["--allowCommentDirectives", "--optimizedLoops"];
const build = (project, options) => [["build", "-p", project, ...flags], { cwd: tests, ...options }];

// the files that must build
writeJson(join(tests, "tsconfig.run.json"), { extends: "./tsconfig.json", exclude: ["src/diagnostics"], references: config.references });
for (const folder of ["out", "include"]) {
	rmSync(join(tests, folder), { recursive: true, force: true });
}
run(rbxtsc, ...build("tsconfig.run.json"));
mkdirSync(join(tests, "out", "diagnostics"), { recursive: true });
run("rojo", ["build", tests, "-o", join(tests, "test.rbxl")]);
run("lune", ["run", join(tests, "runTestsWithLune.luau"), join(tests, "test.rbxl")]);

// the files that must not: each is named after its error, whose text is in roblox-ts's list when it is a plain one
const texts = new Map();
const list = readFileSync(join(checkout, "src", "Shared", "diagnostics.ts"), "utf8");
for (const [, name, quoted] of list.matchAll(/^\t(\w+): error\(\s*("(?:[^"\\]|\\.)*")/gm)) {
	texts.set(name, JSON.parse(quoted));
}
const files = readdirSync(join(tests, "src", "diagnostics")).filter(file => /\.tsx?$/.test(file));
const failures = [];
// TypeScript 7 refuses these itself
const refusedByTypeScript = new Map([["noPrivateIdentifier.1.ts", "error TS18064"]]);

async function refuse(file, worker) {
	const project = `tsconfig.refuse-${worker}.json`;
	writeJson(join(tests, project), { extends: "./tsconfig.json", include: [`src/diagnostics/${file}`, "src/*.d.ts"] });
	const child = spawn(rbxtsc, ...build(project));
	let output = "";
	for (const stream of [child.stdout, child.stderr]) {
		stream.on("data", data => (output += data));
	}
	const status = await new Promise(done => child.on("close", done));
	const text = refusedByTypeScript.get(file) ?? texts.get(file.split(".")[0]);
	if (status !== 1) {
		failures.push(`${file}: exit code ${status}, not 1\n${output}`);
	} else if (text !== undefined && !output.includes(text)) {
		failures.push(`${file}: not the error "${text}"\n${output}`);
	}
}

const waiting = [...files];
await Promise.all(
	Array.from({ length: Math.min(8, availableParallelism()) }, async (_, worker) => {
		for (let file = waiting.shift(); file !== undefined; file = waiting.shift()) {
			await refuse(file, worker);
		}
	}),
);
console.log(`${files.length - failures.length} of ${files.length} files refused as in roblox-ts`);
for (const failure of failures) {
	console.error(`\n${failure}`);
}
process.exitCode = failures.length === 0 ? 0 : 1;
