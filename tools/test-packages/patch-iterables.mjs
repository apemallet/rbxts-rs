// TypeScript 7 needs iterables with three type parameters, which the published compiler-types don't have yet
// (docs/upgrading.md). This gives them those.
import { readFileSync, writeFileSync } from "node:fs";

const file = "node_modules/@rbxts/compiler-types/types/Iterable.d.ts";
const before = readFileSync(file, "utf8");
const after = before
	.replace(/interface (Iterable|IterableIterator|AsyncIterable|AsyncIterableIterator)<T>/g, "interface $1<T, TReturn = any, TNext = any>")
	.replace(/\b((?:Async)?(?:IterableIterator|Iterator))<T>/g, "$1<T, TReturn, TNext>");
if (after !== before) writeFileSync(file, after);
