# Building and layout

```sh
cd source
./build_ext_release.sh    # or ./build_ext_debug.sh
```

This evaluates `source/browser.nix` and symlinks the result to `source/built_ext` (`built_ext_debug` for debug), containing:

- `chrome/` and `firefox/`: unpacked extensions
- `hoom_chrome.zip`: upload to the Chrome Web Store, or `chromium --pack-extension=chrome` for a `.crx`
- `hoom_firefox.zip`: upload to addons.mozilla.org, which signs it into an `.xpi`. Unsigned zips install directly only on Firefox builds that allow it (Developer Edition / Nightly with `xpinstall.signatures.required=false`).
- `style_test/popup_test.html`: every presentation component in every state with fake data, against the built assets (including the subset icon font), for checking styles without the extension.

The manifest is assembled from `source/wasm/prestatic/manifest.json` (common) merged with `manifest_chrome.json` / `manifest_firefox.json`, with the version taken from `source/wasm/Cargo.toml` (override with `--arg version '"1.2.3"'`). The Firefox build is checked with `web-ext lint`.

## Icon font

UI icons are from Google's [Material Icons](https://github.com/google/material-design-icons) (Apache 2.0; the license ships with the extension as `fonts/LICENSE.icons.txt`). The font and license are pinned by commit, URL and hash in `source/icon_font.json`. The icons used are listed once, in `ICONS` in `source/wasm/build.rs` (names and codepoints from `font/MaterialIcons-Regular.codepoints` in that repo), which generates `source/generated/icons.js` (the glyph table `style.js` reads), the `hoomIcons` declaration in `source/generated/style_export.d.ts`, and `source/generated/icons_unicodes.txt`, which the build feeds to `pyftsubset` so the shipped `fonts/icons.ttf` contains exactly those glyphs. Add an icon by adding it to `ICONS`; `tsc` catches a `style.js` that uses one that isn't there.

## Loading an unpacked build

- Firefox: `about:debugging` → This Firefox → Load Temporary Add-on → `.../firefox/manifest.json`. Firefox treats MV3 host permissions as optional; if the badge never lights up or the popup says it can't see the tab, open the extension in `about:addons` → Permissions and enable access to websites.
- Chromium/Chrome: `chrome://extensions` → Developer mode → Load unpacked → `.../chrome/`.

## Linting

Commits go through `.githooks/pre-commit`; enable it once per clone with `git config core.hooksPath .githooks`. It runs, on the staged files:

- `.githooks/strip_comments.py`, which removes all comments from YAML and TOML files (TOML output is checked to parse the same as the input);
- [rust-ai-lint](https://github.com/andrewbaxter/rust-ai-lint), which formats Rust, reverts comments and doc comments added or changed since the last commit, reverts Markdown edits outside documentation-only commits, and reports structural problems (single-use functions, closures without `return`, naming and the like). Install it with its `./build.sh` (needs nix); the hook looks for it on `PATH` or at `~/.local/bin/rust-ai-lint`.

Both fix files in place. CI runs them over the changes in a push or pull request (rust-ai-lint pinned to the commit in `.github/workflows/ci.yml`) and fails if either reports a problem or changes anything.

## Layout

- `source/wasm/static/` is shipped verbatim (pages, scripts, stylesheet).
- `source/wasm/prestatic/` holds hand-written files that aren't shipped as-is: the manifest parts, the TypeScript config and declarations (`webext.d.ts`, `style_export2.d.ts`), and the style test page.
- `source/generated/` holds everything generated, committed so `tsc` and the nix build can read it (CI checks it's current): the JSON schemas (`schema/`, from `cargo run --bin gen_schemas` in `source/protocol`), `style_export.d.ts`, `icons.js` and `icons_unicodes.txt` (from `source/wasm/build.rs` on every cargo build). `icons.js` ships with the extension. The toolbar icons aren't committed: the nix build runs `source/gen_icons.py` to render the group labelled `icon` in `source/logo.svg` into `icons/active*.png` (pages where you can sign in or register) and `icons/inactive*.png`.

`source/wasm/build.rs` holds the list of presentation components (name, arguments, returned elements) and the list of icons. From it it generates `style_export.rs` (Rust wrappers that call `window.hoomPresentation.<name>(args)`), `source/generated/style_export.d.ts` (the TypeScript interface `style.js` implements) and the icon files described above. Add a component by adding it to the list, implementing it in `style.js`, and exercising it in `prestatic/style_test.js`.

One wasm serves both extension pages: `popup.html` (the toolbar popup) and `options.html` (registered via `options_ui`, holds the account manager); `lib.rs` picks the page by path.

Extension APIs are reached through `Reflect` in `source/wasm/src/ext.rs`; `compat.js` aliases `browser` to `chrome` where needed.
