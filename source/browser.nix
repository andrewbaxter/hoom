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
  safariAppIconContents = pkgs.writeText "Contents.json" (
    builtins.toJSON {
      images =
        map
          (e: {
            idiom = "mac";
            size = "${toString e.size}x${toString e.size}";
            scale = "${toString e.scale}x";
            filename = "mac_${toString (e.size * e.scale)}.png";
          })
          [
            { size = 16; scale = 1; }
            { size = 16; scale = 2; }
            { size = 32; scale = 1; }
            { size = 32; scale = 2; }
            { size = 128; scale = 1; }
            { size = 128; scale = 2; }
            { size = 256; scale = 1; }
            { size = 256; scale = 2; }
            { size = 512; scale = 1; }
            { size = 512; scale = 2; }
          ]
        ++ [
          {
            idiom = "universal";
            platform = "ios";
            size = "1024x1024";
            filename = "ios_1024.png";
          }
        ];
      info = {
        author = "xcode";
        version = 1;
      };
    }
  );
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
  (cd src/wasm/prestatic && hoj_cp background.js compat.js content.js main_init.js style.js style_reset.css popup.html options.html blocked.html _locales ../../../static/)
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

  hoj_cp static $out/safari
  hoj_merge manifest_base.json src/wasm/prestatic/manifest_safari.json > $out/safari/manifest.json

  PATH=${pkgs.resvg}/bin:$PATH ${pkgs.python3}/bin/python3 ${./gen_icons.py} ${./logo.svg} app_icon 1024
  ${pkgs.imagemagick}/bin/magick app_icon/active1024.png -resize 70% -background white -gravity center -extent 1024x1024 -alpha remove -alpha off app_icon.png
  ${pkgs.coreutils}/bin/mkdir -p $out/safari_app_icon
  for px in 16 32 64 128 256 512 1024; do
    ${pkgs.imagemagick}/bin/magick app_icon.png -resize "$px"x"$px" "PNG24:$out/safari_app_icon/mac_$px.png"
  done
  ${pkgs.imagemagick}/bin/magick app_icon.png "PNG24:$out/safari_app_icon/ios_1024.png"
  hoj_cp ${safariAppIconContents} $out/safari_app_icon/Contents.json
''
