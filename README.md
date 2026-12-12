# zed-silk

Zed language support for [Silk](https://silklang.org): syntax highlighting, outline, brackets,
indentation, folding, snippets, and the `silk lsp` language server.

## Layout

```
zed-silk/
  extension.toml              manifest: grammar pin, language server registration
  Cargo.toml                  wasm extension crate
  src/lib.rs                  launches `silk lsp`
  snippets/snippets.json      effect, service, impl, provide, import, struct snippets
  .github/workflows/ci.yml    build + grammar-pin freshness check
  languages/silk/
    config.toml               language metadata (.silk files, comments, tab size, brackets)
    highlights.scm            syntax highlighting
    brackets.scm              bracket matching
    indents.scm               auto-indent
    outline.scm               code outline / symbol navigation
    folds.scm                 code folding
    textobjects.scm           Vim text objects
    runnables.scm             "run" gutter for `main`
```

## Build

From the Silk package (`silk.toml` is the nearest manifest):

```
silk task zed
```

That runs `cargo build --release --target wasm32-wasip2 --manifest-path zed-silk/Cargo.toml`.
The task fails with cargo's exit status. `silk pack` archives only `silk.toml` and `src/`, so
this directory never ends up in a release archive.

The command resolution (settings precedence, `SILK_AUTO_INSTALL`, PATH lookup) is covered by
host tests:

```
cd zed-silk && cargo test
```

CI (`.github/workflows/ci.yml`) runs `cargo test` and the release build on every push, and warns
when the pinned grammar `rev` is behind `silk-lang/tree-sitter-silk` HEAD.

## Install locally

1. `rustup target add wasm32-wasip2` (Zed does this itself when Rust comes from rustup).
2. In Zed, run `zed: install dev extension` and select **this directory** (`zed-silk`, the one
   containing `extension.toml`).
3. Open a Silk project. The language server uses the toolchain the project pins in `silk.toml`
   and installs it on first use.

Zed does not hot-rebuild dev extensions: after changing `src/lib.rs` or any `.scm`/`.json` file,
rerun `zed: install dev extension` on this directory.

## Snippets

`snip`-style prefixes in `.silk` files (Zed's snippet completion):

| Prefix | Expands to |
| --- | --- |
| `efn` | effect function with return type and error row |
| `fmain` | `pub effect fn main()` entry point |
| `svc` | `pub service` with one operation |
| `impl` | `impl Service for Provider` |
| `provide` | `run program() \|> Effect.provideMut<…>` |
| `use` | `import silk.core.module { Name }` |
| `struct` | public struct with one field |

Snippets are indented with two spaces to match `tab_size = 2`, `hard_tabs = false` in
`languages/silk/config.toml`. There is no manifest key for snippets — Zed discovers
`snippets/snippets.json` and keys the entries by the language name (`"Silk"`).

## Runnables

`languages/silk/runnables.scm` marks a `main` function as runnable (the run glyph in the gutter).
Zed's extension API has **no task-template hook**, so the `silk-run` tag must be bound by a
`tasks.json` in the worktree. This repo ships a sample at `hello/.zed/tasks.json`:

```json
[
  {
    "label": "silk: run package",
    "command": "silk",
    "args": ["run"],
    "tags": ["silk-run"],
    "reveal": "always"
  }
]
```

Precedence is: workspace `tasks.json` > global `tasks.json` > language-provided tag bindings.
Add the same block to your own project's `.zed/tasks.json` to enable the gutter run button.

## Publish

The registry (`zed-industries/extensions`) requires the manifest at the root of its own Git
repository, added as a submodule. `zed-silk/` is already repo-shaped, so nothing in the code has
to change:

```
mv hello/zed-silk ../zed-silk
cd ../zed-silk && git init
```

Then repoint the `Zed` task in `hello/src/tasks.silk` at the new location (it currently uses
`--manifest-path zed-silk/Cargo.toml`), or leave the extension where it is — it is already
repo-shaped and the package archive ignores it.

Before submitting:

- `extension.toml` `repository` must be the URL of that new repo (currently a placeholder:
  `https://github.com/davidanyatonwu/zed-silk`).
- `authors` is set to `David Anyatonwu <davidanyatonwu@gmail.com>` (from `git config`); change it
  if you publish under a different identity.
- Open a PR against `zed-industries/extensions` that adds the submodule and an `extensions.toml`
  entry.

## Settings

```json
{
  "lsp": {
    "silk": {
      "binary": {
        "path": "/Users/you/.silk/bin/silk",
        "arguments": ["lsp"],
        "env": { "SILK_HOME": "/Users/you/.silk" }
      },
      "settings": {
        "auto_install": true
      }
    }
  }
}
```

- `binary.path` skips the `PATH` lookup (useful when Zed cannot see a shell-configured `PATH`).
- `settings.auto_install` sets `SILK_AUTO_INSTALL`; it defaults to `1`, so a project pin that is
  not installed yet is downloaded instead of failing.

## Notes

- `grammars.silk.rev` must be a full commit SHA. Bump it whenever the grammar changes in
  [`silk-lang/tree-sitter-silk`](https://github.com/silk-lang/tree-sitter-silk).
- Zed starts language servers with the worktree root as the working directory, so `silk lsp`
  resolves `silk.toml` and its `silk-version` pin without extra arguments.
- A Zed worktree gets one server, unlike the VS Code extension which starts one per folder.

## Troubleshooting

Reinstalling a dev extension reloads it, and Zed **stops the extension's language server on
reload without always restarting it**. Symptoms: `cmd`-click, hover, go-to-definition and
diagnostics stop working, and `silk lsp` is not running (`pgrep -fl 'silk lsp'`).

Fix: focus a `.silk` file, open the command palette and run **`editor: restart language
server`** (or quit and reopen Zed). Zed's log (`~/Library/Logs/Zed/Zed.log`) should then show:

```
[lsp] starting language server process. binary path: "/Users/you/.silk/bin/silk" ... args: ["lsp"]
```

If it still does not start, make sure `silk` resolves without a shell (`which silk`) or set
`lsp.silk.binary.path` explicitly — see Settings.
