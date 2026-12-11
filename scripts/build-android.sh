#!/usr/bin/env bash
# Builds libopen_vodozemac.so for arm64-v8a, armeabi-v7a and x86_64 into
# dist/open-vodozemac-android-<version>.zip. Needs cargo-ndk, an Android NDK in
# ANDROID_NDK_HOME and the three Android Rust targets.
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' rust/Cargo.toml | head -n 1)
out=build/android
rm -rf "$out"
mkdir -p "$out" dist

(cd rust && cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 --platform 21 \
  -o "../$out/jniLibs" build --release --features dart)

# Google Play requires 16 KB page alignment for 64-bit libraries.
readelf=$(ls "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*/bin/llvm-readelf | head -n 1)
for abi in arm64-v8a x86_64; do
  while read -r align; do
    if (( align < 16384 )); then
      echo "$abi: a LOAD segment is aligned to $align bytes, not 16 KB" >&2
      exit 1
    fi
  done < <("$readelf" -lW "$out/jniLibs/$abi/libopen_vodozemac.so" | awk '$1 == "LOAD" { print $NF }')
done

(cd "$out" && zip -qr "../../dist/open-vodozemac-android-$version.zip" jniLibs)
echo "dist/open-vodozemac-android-$version.zip"
