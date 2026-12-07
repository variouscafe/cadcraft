#!/bin/bash
# Android build: Rust (.so) -> Gradle (APK/AAB). Usage: tools/android-build.sh [debug|release|bundle] [--install]
#   debug = arm64 only (emulator on Apple silicon and phones), release/bundle = arm64 + x86_64
set -euo pipefail
cd "$(dirname "$0")/.."
MODE=${1:-debug}
export ANDROID_HOME=${ANDROID_HOME:-$HOME/Library/Android/sdk}
export ANDROID_NDK_HOME=${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/29.0.13113456}
export JAVA_HOME=${JAVA_HOME:-/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home}
# Korean UI font: a subset of craft-fonts' NanumGothic, embedded by crates/fonts/build.rs.
[ -f target-fonts/fonts/manifest.txt ] || tools/fonts-subset/build.sh >/dev/null
export CRAFT_FONTS_DIR=${CRAFT_FONTS_DIR:-$PWD/target-fonts}
# CRAFT_I18N_DIR (engine messages in Korean) is not set: see DECISIONS.md (M1).
# The About sheet shows the Android versionName (single source: android/app/build.gradle.kts).
export NAMSAN_VERSION=$(grep -m1 'versionName' android/app/build.gradle.kts | sed -E 's/.*"(.*)".*/\1/')
rm -rf android/app/src/main/jniLibs
ABIS=(-t arm64-v8a)
[ "$MODE" != debug ] && ABIS=(-t arm64-v8a -t x86_64)
cargo ndk "${ABIS[@]}" -P 28 -o android/app/src/main/jniLibs build --release -p namsan-cad --lib --bin namsan-dwg-worker
# The DWG worker is an executable; Gradle only packages lib*.so, so it ships under that name.
for abi in arm64-v8a x86_64; do
  case $abi in arm64-v8a) triple=aarch64-linux-android ;; x86_64) triple=x86_64-linux-android ;; esac
  [ -d "android/app/src/main/jniLibs/$abi" ] && cp "../../target/$triple/release/namsan-dwg-worker" "android/app/src/main/jniLibs/$abi/libdwgworker.so"
done
cd android
[ -f local.properties ] || echo "sdk.dir=$ANDROID_HOME" > local.properties
case "$MODE" in
  debug) ./gradlew -q assembleDebug; OUT=app/build/outputs/apk/debug/app-debug.apk ;;
  release) ./gradlew -q assembleRelease; OUT=app/build/outputs/apk/release/app-release.apk ;;
  bundle) ./gradlew -q bundleRelease; OUT=app/build/outputs/bundle/release/app-release.aab ;;
esac
# Release file name: namsan-cad-<versionName>.apk in out/
VER=$(grep -m1 'versionName' app/build.gradle.kts | sed -E 's/.*"(.*)".*/\1/')
EXT=${OUT##*.}
mkdir -p ../out
cp "$OUT" "../out/namsan-cad-$VER.$EXT"
ls -la "../out/namsan-cad-$VER.$EXT"
if [ "${2:-}" = "--install" ] && [ "$MODE" != bundle ]; then
  "$ANDROID_HOME/platform-tools/adb" ${ANDROID_SERIAL:+-s $ANDROID_SERIAL} install -r "$OUT" | tail -1
fi
