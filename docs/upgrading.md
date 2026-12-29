# Moving a roblox-ts project to rbxts-rs

rbxts-rs reads a tsconfig as TypeScript 7.1 does and does not emulate TypeScript 5's rules (`tsrs.md`, "rbxts-rs
follows TypeScript 7.1"). A project made by `npx rbxtsc init` needs these changes to its tsconfig's
`compilerOptions`:

- **`types`:** add `"types": ["types", "compiler-types"]`, plus any other package of `typeRoots` whose globals the
  project uses. TypeScript 7 no longer loads the type-root packages by itself; without `types`, rbxtsc warns with this
  line and the build fails (`MacroManager could not find symbol for Promise`). The names are relative to `typeRoots`,
  as roblox-ts checks them. `"types": ["*"]` loads every type-root package, as TypeScript 5 did.
- **`baseUrl`:** remove it (TS5102). For `"baseUrl": "src"`, write `"paths": { "*": ["./src/*"] }`; `paths` entries
  are relative to the tsconfig.
- **`module` / `moduleResolution`:** `"module": "preserve"` and `"moduleResolution": "bundler"`. `node` / `node10`
  is removed (TS5108); roblox-ts accepts `commonjs` only with it.
- **`rootDir`:** set it. Without it, TypeScript 7 lays the outputs out under the tsconfig's folder and refuses sources
  with another common folder (TS5011), which a `rootDirs` project meets.
- **Removed options:** delete `downlevelIteration` (TS5102) and any other option TypeScript 7 reports as removed.
- **`@rbxts/compiler-types`:** TypeScript 7 needs the 3-parameter iterables (design.md §5). The published
  package has 1-parameter `Iterable`, `IterableIterator`, `AsyncIterable` and `AsyncIterableIterator`, and with them
  `for…of` and spread over anything but an array do not type-check. Until a fixed package is published, patch
  `node_modules/@rbxts/compiler-types/types/Iterable.d.ts` as `tools/test-packages/patch-iterables.mjs` does.

rbxtsc prints errors in TypeScript 7's layout: pretty (colours, code frames, a summary) on a terminal, and plain
`file(line,col): error TSnnnn: message` lines when piped or with `NO_COLOR` (`FORCE_COLOR` overrides), as `tsc` does.
As in `tsc` 7.1, the tsconfig's `"pretty"` decides only the summary and the colour of the watch status lines:
`true` adds the summary to plain errors, `false` leaves it out of pretty ones.

The template's tsconfig, adapted (it builds with `@rbxts/services`, `@rbxts/t`, `@rbxts/react` and
`@rbxts/react-roblox` imported):

```jsonc
{
	"compilerOptions": {
		// required
		"allowSyntheticDefaultImports": true,
		"jsx": "react",
		"jsxFactory": "React.createElement",
		"jsxFragmentFactory": "React.Fragment",
		"module": "preserve",
		"moduleResolution": "bundler",
		"noLib": true,
		"resolveJsonModule": true,
		"experimentalDecorators": true,
		"forceConsistentCasingInFileNames": true,
		"moduleDetection": "force",
		"strict": true,
		"target": "ESNext",
		"typeRoots": ["node_modules/@rbxts"],
		"types": ["types", "compiler-types"],

		// configurable
		"rootDir": "src",
		"outDir": "out",
		"paths": { "*": ["./src/*"] },
		"incremental": true,
		"tsBuildInfoFile": "out/tsconfig.tsbuildinfo"
	}
}
```
