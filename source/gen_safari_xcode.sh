#!/usr/bin/env bash
set -xeuo pipefail

if [ $# -ne 4 ]; then
  echo "Usage: $0 SAFARI_EXTENSION_DIR SAFARI_APP_ICON_DIR PROJECT_LOCATION BUNDLE_ID" >&2
  exit 1
fi
extension=$1
app_icon=$2
location=$3
bundle_id=$4

if xcrun --find safari-web-extension-packager > /dev/null 2>&1; then
  packager=safari-web-extension-packager
else
  packager=safari-web-extension-converter
fi
xcrun "$packager" \
  --project-location "$location" \
  --app-name hoom \
  --bundle-identifier "$bundle_id" \
  --swift \
  --copy-resources \
  --no-open \
  --no-prompt \
  --force \
  "$extension" >&2

project=$(find "$location" -maxdepth 3 -name hoom.xcodeproj -type d | head -n 1)
if [ -z "$project" ]; then
  echo "The packager didn't create hoom.xcodeproj under $location" >&2
  exit 1
fi

icon_sets=$(find "$location" -name AppIcon.appiconset -type d)
if [ -z "$icon_sets" ]; then
  echo "The generated project has no AppIcon.appiconset" >&2
  exit 1
fi
while IFS= read -r icon_set; do
  rm -rf "$icon_set"
  mkdir "$icon_set"
  cp "$app_icon"/* "$icon_set/"
done <<< "$icon_sets"

xcodebuild -list -project "$project" >&2
echo "$project"
