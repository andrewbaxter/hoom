let
  pkgs = import <nixpkgs> { };
in
pkgs.buildEnv {
  name = "hoom-test-desktop";
  paths = [
    pkgs.firefox
    pkgs.python3
  ];
}
