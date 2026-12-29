// A workspace that keeps its packages at the root (tests/fixtures.rs, `hoisted_workspace`), as bun and npm install
// them. The game's typeRoots and Rojo project name the root's `node_modules`.
import { Workspace } from "@rbxts/services";
import { core } from "@rbxts/core";

function find(): LuaTuple<[Instance | undefined]> {
	return [Workspace.FindFirstChild("a")] as unknown as LuaTuple<[Instance | undefined]>;
}

export const x = core(Workspace);
export const name = tostring(find()[0]);
