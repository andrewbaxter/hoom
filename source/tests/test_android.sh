#!/usr/bin/env bash
set -xeuo pipefail
cd "$(dirname "$0")"
env=$(nix-build env_android.nix --no-out-link)
ext=$(nix-build ../browser.nix --no-out-link --arg debug false)/firefox
state=${HOOM_TEST_ANDROID_STATE:-${XDG_CACHE_HOME:-$HOME/.cache}/hoom-test-android}
mkdir -p "$state/avd" "$state/user" "$state/run"
export ANDROID_SDK_ROOT=$env/libexec/android-sdk ANDROID_AVD_HOME=$state/avd ANDROID_USER_HOME=$state/user XDG_RUNTIME_DIR=$state/run TMPDIR=$state/run
port=5554
serial=emulator-$port
adb="$env/bin/adb -s $serial"
if [ ! -e "$state/avd/hoom-test.ini" ]; then
  echo no | "$env/bin/avdmanager" create avd -n hoom-test -k "system-images;android-34;default;x86_64" -d pixel_6
fi
"$env/bin/xvfb-run" -a -s "-screen 0 1280x1024x24" "$env/share/hoom-test/emulator" -avd hoom-test -port $port -no-window -no-audio -no-snapshot -gpu swangle_indirect -memory 4096 > "$state/emulator.log" 2>&1 &
emulator_pid=$!
trap '$adb emu kill || kill $emulator_pid' EXIT
timeout 300 $adb wait-for-device
timeout 300 bash -c "until [ \"\$($adb shell getprop sys.boot_completed | tr -d '\r')\" = 1 ]; do sleep 2; done"
$adb install -r "$env/share/hoom-test/firefox.apk"
"$env/bin/python3" -I test.py "$ext" android --adb "$env/bin/adb" --serial $serial
