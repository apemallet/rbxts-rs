# Where rbxts-rs differs from roblox-ts

The output is compared with roblox-ts's `master` branch, which is newer than its last release. Everything else is the
same, letter for letter.

## Bugs that are fixed here

| | roblox-ts | rbxts-rs |
| --- | --- | --- |
| `continue` inside a `switch` | leaves the switch, and the rest of the loop still runs | continues the loop |
| `default` before other cases | the cases after it are lost | every case is there |
| `[, b] = pair()` with a `LuaTuple` | writes a global named `_` | the unused value is a local |
| Conditional expression left of <code>\|\|</code> in a loop's bounds | <code>\|\|</code> only counts for its `else` side | the whole expression is in parentheses |
| `list?.join()` on a list of other values than strings | an error, because the values aren't converted | converted, as without `?.` |
| Tagged templates | a backslash is written unescaped, so the string changes | the exact text |
| Strings with a NUL or a carriage return | can be read differently by Luau | escaped |
| Names of temporary variables | can collide with names in your code | never |
| `<_Component />` | a host element named `_Component` | the component, as TypeScript checks it |
| JSX entity that is no character (`&#x110000;`) | the compiler crashes | an error at its place |
| Packages behind a link (pnpm, Bun, workspaces) | Roblox's types aren't recognised, which changes the output | the same output as without links |
| Error for a `@ts-ignore` comment | underlines everything after it too | underlines the comment |

## Clearer errors

Errors about the project say which file and folder they are about, and what to change. This is what a missing runtime
folder looks like in roblox-ts and here:

```
Rojo project contained no data for include folder!
```

```
The Rojo project "…/default.project.json" is missing the folder "…/include", which holds the runtime library.
Suggestion: Add "include": { "$path": "include" } to ReplicatedStorage, or change the folder with --includePath.
```

## Less work at runtime

- `React.createElement` and functions like `math.max` are called directly. roblox-ts first stores them in a variable
  when a later argument could have a side effect, although nothing replaces them.
- Roblox's constructors and constants (`UDim2.fromScale`, `Vector2.zero`, `Enum` items) don't put JSX attributes in
  temporary variables, because they have no side effects.

## TypeScript 7

Type checking follows TypeScript 7 instead of TypeScript 5. [Upgrading](upgrading.md) lists what that changes.
