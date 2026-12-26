#!/usr/bin/env bash
# Test APK: cargo + javac + aapt2, no Gradle. Signed with the local debug key, written to dist/.
#   ./scripts/build-apk.sh             arm64
#   ./scripts/build-apk.sh --arm32     arm64 and 32-bit arm (for older phones)
set -euo pipefail
cd "$(dirname "$0")/.."

SDK="${ANDROID_HOME:-$HOME/Android/Sdk}"
newest() { ls -d "$SDK/$1"/* 2>/dev/null | sort -V | tail -1; }
NDK="${ANDROID_NDK_ROOT:-$(newest ndk)}"; BT="$(newest build-tools)"; JAR="$(newest platforms)/android.jar"
[[ -d "$NDK" && -d "$BT" && -f "$JAR" ]] || { echo "Android SDK/NDK incomplete in $SDK"; exit 1; }
BIN="$(echo "$NDK"/toolchains/llvm/prebuilt/*/bin)"

meta() { sed -n '/^\[package.metadata.apk\]/,$s/^'"$1"' *= *//p' Cargo.toml | tr -d '"'; }
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
PKG="$(meta package)"; CODE="$(meta version_code)"; MIN="$(meta min_sdk)"; TARGET="$(meta target_sdk)"
echo "▶ $PKG $VERSION ($CODE) · min $MIN, target $TARGET"

OUT=target/apk; rm -rf target/apk; mkdir -p "$OUT/lib" "$OUT/classes" "$OUT/assets/music" dist
cp assets/music/*.ogg "$OUT/assets/music/"; cp -r assets/licenses "$OUT/assets/"; cp LICENSE "$OUT/assets/licenses/Orbix-LICENSE.txt"
ABIS=("aarch64-linux-android:aarch64-linux-android:arm64-v8a")
[[ "${1:-}" == --arm32 ]] && ABIS+=("armv7-linux-androideabi:armv7a-linux-androideabi:armeabi-v7a")
for abi in "${ABIS[@]}"; do
  IFS=: read -r triple clang dir <<< "$abi"
  rustup target list --installed | grep -q "$triple" || rustup target add "$triple"
  up="$(echo "$triple" | tr 'a-z-' 'A-Z_')"
  # 16 KB segments: required on Android 15+ phones with 16 KB pages
  env "CARGO_TARGET_${up}_LINKER=$BIN/$clang$MIN-clang" \
      "CARGO_TARGET_${up}_RUSTFLAGS=-Clink-arg=-Wl,-z,max-page-size=16384 -Clink-arg=-Wl,-z,common-page-size=16384" \
      cargo build -j2 --lib --release --target "$triple"
  mkdir -p "$OUT/lib/$dir"; cp "target/$triple/release/liborbix.so" "$OUT/lib/$dir/"
done

javac -nowarn -source 11 -target 11 -classpath "$JAR" -d "$OUT/classes" android/java/*.java android/java/quad_native/*.java 2>&1 | grep -v '^warning\|^[0-9]* warning\|^Note' || true
"$BT/d8" --release --lib "$JAR" --min-api "$MIN" --output "$OUT" $(find "$OUT/classes" -name '*.class')
"$BT/aapt2" compile --dir res -o "$OUT/res.zip"
"$BT/aapt2" link -I "$JAR" --manifest android/AndroidManifest.xml -A target/apk/assets --rename-manifest-package "$PKG" --debug-mode \
  --min-sdk-version "$MIN" --target-sdk-version "$TARGET" --version-code "$CODE" --version-name "$VERSION" -o "$OUT/app.apk" "$OUT/res.zip"
(cd "$OUT" && jar uMf app.apk classes.dex lib)

APK="dist/Orbix-$VERSION.apk"; rm -f "$APK"
"$BT/zipalign" -P 16 4 "$OUT/app.apk" "$APK"
"$BT/apksigner" sign --ks "$HOME/.android/debug.keystore" --ks-pass pass:android "$APK"
"$BT/apksigner" verify --min-sdk-version "$MIN" "$APK"
rm -f "$APK.idsig"
echo "✔ $APK ($(du -h "$APK" | cut -f1))"
