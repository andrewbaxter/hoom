{
  debug ? true,
  version ? null,
}:
let
  pkgs = import <nixpkgs> { };
  lib = import (<nixpkgs> + "/lib");
  hoj =
    import
      (
        (fetchTarball "https://github.com/andrewbaxter/hammer-of-json/archive/4622456e0eeffd62380dbd88d648c28c8a3359d9.zip")
        + "/source/package.nix"
      )
      {
        pkgs = pkgs;
        lib = lib;
      };
  shared = import ./nixbuild/shared.nix {
    pkgs = pkgs;
    lib = lib;
  };
  wasmUnbound = shared.naersk.buildPackage {
    pname = "hoom-wasm";
    name = "hoom-wasm";
    root = shared.stageWorkspace "hoom-wasm-workspace" [
      ./wasm
      ./wasm/Cargo.lock
      ./wasm/.cargo
      ./protocol
      (pkgs.writeText "Cargo.toml" ''
        [workspace]
        resolver = "2"
        members = ["wasm", "protocol"]

        [profile.release]
        lto = true
        codegen-units = 1
        opt-level = "s"
        strip = true
      '')
    ];
    release = !debug;
    CARGO_BUILD_TARGET = "wasm32-unknown-unknown";
  };
  extensionIdFirefox = "hoom@isandrew.me";
in
pkgs.runCommand "hoom-browser" { } ''
  hoj_cp () {
    ${pkgs.coreutils}/bin/cp -r --no-preserve=all "$@"
  }
  hoj_merge () {
    ${hoj}/bin/hoj "f:$1" merge "f:$2"
  }
  hoj_set () {
    ${hoj}/bin/hoj --in-place "f:$1" search-set "\"$2\"" "\"$3\""
  }

  ${pkgs.coreutils}/bin/mkdir -p $out

  ${pkgs.coreutils}/bin/mkdir -p wasm_out
  ${shared.bindgen}/bin/bindgen --in-wasm ${wasmUnbound}/bin/main.wasm --out-name main --out-dir wasm_out
  ${shared.bindgen}/bin/bindgen --in-wasm ${wasmUnbound}/bin/background.wasm --no-modules-global hoom_background --out-name background_wasm --out-dir wasm_out
  ${shared.bindgen}/bin/bindgen --in-wasm ${wasmUnbound}/bin/content.wasm --no-modules-global hoom_content --out-name content_wasm --out-dir wasm_out
  (
    ${pkgs.coreutils}/bin/printf 'const hoomContentWasmBase64 = "'
    ${pkgs.coreutils}/bin/base64 -w0 wasm_out/content_wasm_bg.wasm
    ${pkgs.coreutils}/bin/printf '";\n'
  ) > wasm_out/content_wasm_bytes.js

  ${pkgs.coreutils}/bin/mkdir -p src/wasm
  hoj_cp ${./wasm/prestatic} src/wasm/prestatic
  hoj_cp ${./generated} src/generated
  (cd src/wasm/prestatic && ${pkgs.typescript}/bin/tsc -p .)

  ${pkgs.coreutils}/bin/mkdir -p static/fonts
  (cd src/wasm/prestatic && hoj_cp background.js compat.js content.js style.js style_reset.css popup.html options.html _locales ../../../static/)
  for dir in static/_locales/*; do
    locale=$(${pkgs.coreutils}/bin/basename "$dir" | ${pkgs.coreutils}/bin/tr _ -)
    ${pkgs.coreutils}/bin/printf '{"locale": {"message": "%s"}}' "$locale" > locale.json
    hoj_merge "$dir/messages.json" locale.json > messages.json
    ${pkgs.coreutils}/bin/mv messages.json "$dir/messages.json"
  done
  hoj_cp src/wasm/prestatic/fonts/LICENSE.icons.txt static/fonts/
  ${pkgs.python3Packages.fonttools}/bin/pyftsubset src/wasm/prestatic/fonts/icons.ttf --unicodes-file=src/generated/icons_unicodes.txt --output-file=static/fonts/icons.ttf --name-IDs='*'
  hoj_cp src/generated/icons.js static/
  PATH=${pkgs.resvg}/bin:$PATH ${pkgs.python3}/bin/python3 ${./gen_icons.py} ${./logo.svg} static/icons
  hoj_cp wasm_out/main.js wasm_out/main_bg.wasm wasm_out/background_wasm.js wasm_out/background_wasm_bg.wasm wasm_out/content_wasm.js wasm_out/content_wasm_bytes.js static/

  ${if version != null then ''
    version="${version}"
  '' else ''
    version=$(${pkgs.gnugrep}/bin/grep "^version =" ${./wasm/Cargo.toml} | ${pkgs.gnused}/bin/sed -e "s/.*\"\(.*\)\".*/\1/")
  ''}
  hoj_cp src/wasm/prestatic/manifest.json manifest_base.json
  hoj_set manifest_base.json _PLACEHOLDER_VERSION "$version"

  hoj_cp static $out/chrome
  hoj_merge manifest_base.json src/wasm/prestatic/manifest_chrome.json > $out/chrome/manifest.json
  (cd $out/chrome && ${pkgs.zip}/bin/zip -q $out/hoom_chrome.zip --recurse-paths *)

  hoj_cp static $out/firefox
  hoj_merge manifest_base.json src/wasm/prestatic/manifest_firefox.json > $out/firefox/manifest.json
  hoj_set $out/firefox/manifest.json _PLACEHOLDER_BROWSERID '${extensionIdFirefox}'
  HOME=$(${pkgs.coreutils}/bin/mktemp -d) ${pkgs.web-ext}/bin/web-ext lint --output json --pretty --self-hosted --source-dir $out/firefox
  (cd $out/firefox && ${pkgs.zip}/bin/zip -q $out/hoom_firefox.zip --recurse-paths *)
''
