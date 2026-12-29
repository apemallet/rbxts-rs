// Two links to one package (tests/fixtures.rs, `junction_two_links`): each import goes through the link
// that it names.
import { greet } from "@rbxts/zeta";
import { greet as g2 } from "@rbxts/alpha";

export const x = greet("z") + g2("a");
