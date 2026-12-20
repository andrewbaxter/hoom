let
  pkgs = import <nixpkgs> {
    config = {
      android_sdk.accept_license = true;
      allowUnfree = true;
    };
  };
  firefoxVersion = "162.0.1";
  sdk = pkgs.androidenv.composeAndroidPackages {
    platformVersions = [ "34" ];
    includeEmulator = true;
    includeSystemImages = true;
    systemImageTypes = [ "default" ];
    abiVersions = [ "x86_64" ];
    includeNDK = false;
  };
  emulator = sdk.emulator.overrideAttrs (old: {
    postFixup = (old.postFixup or "") + ''
      emulator=$out/libexec/android-sdk/emulator
      ln -s gles_angle $emulator/lib64/gles_swangle
      sed -i "/^exec /i export LD_LIBRARY_PATH=$emulator/lib64/gles_angle:\$LD_LIBRARY_PATH" $emulator/emulator
    '';
  });
  firefoxApk = pkgs.fetchurl {
    url = "https://archive.mozilla.org/pub/fenix/releases/${firefoxVersion}/android/fenix-${firefoxVersion}-android-x86_64/fenix-${firefoxVersion}.multi.android-x86_64.apk";
    sha256 = "0fnkh5h0icwq1zy2gkpavlix8wkvanwaiv0wxc8160bsf2i00zia";
  };
in
pkgs.buildEnv {
  name = "hoom-test-android";
  paths = [
    sdk.androidsdk
    pkgs.python3
    pkgs.xvfb-run
    (pkgs.runCommand "hoom-test-firefox-apk" { } ''
      mkdir -p $out/share/hoom-test
      ln -s ${firefoxApk} $out/share/hoom-test/firefox.apk
      ln -s ${emulator}/libexec/android-sdk/emulator/emulator $out/share/hoom-test/emulator
    '')
  ];
}
