// A bun / pnpm isolated workspace (tests/fixtures.rs, `junction_workspace`): `game` and its sibling `core` both link
// `@rbxts/services` from the workspace's `node_modules/.store`. Imports go through game's
// own link.
import { Workspace } from "@rbxts/services";
import { core } from "@rbxts/core";

export const x = core(Workspace);
