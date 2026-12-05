#!/usr/bin/env bash
set -xeuo pipefail
cd "$(dirname "$0")"
nix-build browser.nix -o ./built_ext_debug --arg debug true
