# Submitting zed-silk to the Zed extension registry

Target repo: <https://github.com/zed-industries/extensions> (`silk` is currently unused there).

## 1. Add the submodule

From the root of a clone of `zed-industries/extensions`:

```sh
git submodule add https://github.com/onyedikachi-david/zed-silk.git extensions/zed-silk
```

That appends this to `.gitmodules`:

```ini
[submodule "extensions/zed-silk"]
	path = extensions/zed-silk
	url = https://github.com/onyedikachi-david/zed-silk.git
```

## 2. Add the entry to `extensions.toml`

Keep entries alphabetical. Append:

```toml
[silk]
submodule = "extensions/zed-silk"
version = "0.1.0"
```

## 3. Commit, push, and open the PR

```sh
git checkout -b add-silk
git add .gitmodules extensions.toml extensions/zed-silk
git commit -m "Add silk extension"
git push origin add-silk
gh pr create --repo zed-industries/extensions \
  --title "Add silk extension" \
  --body "Adds the Silk language extension.

- Grammar: https://github.com/silk-lang/tree-sitter-silk (pinned rev in extension.toml)
- Language server: \`silk lsp\`, launched by the extension; the project's silk.toml selects the toolchain
- Features: highlighting, brackets, indents, folds, outline, text objects, snippets, runnables

Repo: https://github.com/onyedikachi-david/zed-silk"
```

## Checklist before opening

- [ ] `repository` in `extension.toml` matches the pushed repo URL.
- [ ] `version` here matches `version` in `extension.toml` (`0.1.0`).
- [ ] CI on the extension repo is green.
- [ ] The grammar `rev` is a full 40-character SHA.
