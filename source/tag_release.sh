#!/usr/bin/env bash
set -euo pipefail

usage() {
  echo "Usage: $0 --major|--minor|--patch" >&2
  exit 1
}

[ $# -eq 1 ] || usage
case "$1" in
  --major) part="major" ;;
  --minor) part="minor" ;;
  --patch) part="patch" ;;
  *) usage ;;
esac

if [ -n "$(git status --porcelain --untracked-files=no)" ]; then
  echo "Working tree has uncommitted changes" >&2
  exit 1
fi

git fetch --quiet --tags origin
latest=$(git tag --list 'v[0-9]*.[0-9]*.[0-9]*' --sort=-version:refname | grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' | head -n 1 || true)
IFS=. read -r major minor patch <<< "${latest:-v0.0.0}"
major=${major#v}
case "$part" in
  major) major=$((major + 1)) minor=0 patch=0 ;;
  minor) minor=$((minor + 1)) patch=0 ;;
  patch) patch=$((patch + 1)) ;;
esac
next="v$major.$minor.$patch"

echo "${latest:-(no tags)} -> $next at $(git rev-parse --short HEAD)"
git tag --annotate "$next" --message "hoom $next"
git push origin "$next"
