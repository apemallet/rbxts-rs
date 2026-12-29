// A workspace built with `preserveSymlinks` (tests/fixtures.rs, `preserved_links_workspace`). `core` links the same
// `@rbxts/services` in its own `node_modules`, and TypeScript meets that link first and keeps to it.
import { core } from "@rbxts/core";
import { Workspace } from "@rbxts/services";

export const x = core(Workspace);
