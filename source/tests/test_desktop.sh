#!/usr/bin/env bash
set -xeuo pipefail
cd "$(dirname "$0")"
env=$(nix-build env_desktop.nix --no-out-link)
ext=$(nix-build ../browser.nix --no-out-link --arg debug false)/firefox
"$env/bin/python3" -I test.py "$ext" desktop --firefox "$env/bin/firefox"
