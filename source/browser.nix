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
      '')
    ];
    release = !debug;
    CARGO_BUILD_TARGET = "wasm32-unknown-unknown";
  };
  extensionIdFirefox = "hoom@isandrew.me";
  iconFont = builtins.fromJSON (builtins.readFile ./icon_font.json);
  iconFontTtf = pkgs.fetchurl {
    url = iconFont.ttf.url;
    sha256 = iconFont.ttf.sha256;
  };
  iconFontLicense = pkgs.fetchurl {
    url = iconFont.license.url;
    sha256 = iconFont.license.sha256;
  };
  fonttools = pkgs.python3.withPackages (ps: [ ps.fonttools ]);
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

  ${pkgs.coreutils}/bin/mkdir -p $out stage

  ${pkgs.coreutils}/bin/mkdir -p wasm_out
  ${shared.bindgen}/bin/bindgen --in-wasm ${wasmUnbound}/bin/main.wasm --out-name main --out-dir wasm_out

  ${pkgs.coreutils}/bin/mkdir -p src/wasm
  hoj_cp ${./wasm/static} src/wasm/static
  hoj_cp ${./wasm/prestatic} src/wasm/prestatic
  hoj_cp ${./generated} src/generated
  (cd src/wasm/prestatic && ${pkgs.typescript}/bin/tsc -p .)
  hoj_cp src/wasm/static stage/common
  hoj_cp src/generated/icons.js src/generated/icons stage/common/
  hoj_cp ${./protocol/known_providers.json} stage/common/known_providers.json
  hoj_cp wasm_out/main.js wasm_out/main_bg.wasm stage/common/

  ${pkgs.coreutils}/bin/mkdir -p stage/common/fonts
  ${fonttools}/bin/pyftsubset ${iconFontTtf} \
    --unicodes-file=src/generated/icons_unicodes.txt \
    --output-file=stage/common/fonts/icons.ttf \
    --name-IDs='*'
  hoj_cp ${iconFontLicense} stage/common/fonts/LICENSE.icons.txt

  ${if version != null then ''
    version="${version}"
  '' else ''
    version=$(${pkgs.gnugrep}/bin/grep "^version =" ${./wasm/Cargo.toml} | ${pkgs.gnused}/bin/sed -e "s/.*\"\(.*\)\".*/\1/")
  ''}
  hoj_cp src/wasm/prestatic/manifest.json manifest_base.json
  hoj_set manifest_base.json _PLACEHOLDER_VERSION "$version"

  hoj_cp stage/common $out/chrome
  hoj_merge manifest_base.json src/wasm/prestatic/manifest_chrome.json > $out/chrome/manifest.json
  (cd $out/chrome && ${pkgs.zip}/bin/zip -q $out/hoom_chrome.zip --recurse-paths *)

  hoj_cp stage/common $out/firefox
  hoj_merge manifest_base.json src/wasm/prestatic/manifest_firefox.json > $out/firefox/manifest.json
  hoj_set $out/firefox/manifest.json _PLACEHOLDER_BROWSERID '${extensionIdFirefox}'
  HOME=$(${pkgs.coreutils}/bin/mktemp -d) ${pkgs.web-ext}/bin/web-ext lint --output json --pretty --self-hosted --source-dir $out/firefox
  (cd $out/firefox && ${pkgs.zip}/bin/zip -q $out/hoom_firefox.zip --recurse-paths *)

  ${pkgs.coreutils}/bin/mkdir -p $out/style_test
  hoj_cp stage/common/compat.js stage/common/icons.js stage/common/style.js stage/common/style_reset.css stage/common/fonts $out/style_test/
  hoj_cp src/wasm/prestatic/popup_test.html src/wasm/prestatic/style_test.js $out/style_test/
''
