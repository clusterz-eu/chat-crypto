#!/usr/bin/env bash
# Builds OpenVodozemac.xcframework, static libraries for iOS devices and the
# simulator holding both the Dart and the Swift entry points, into
# dist/open-vodozemac-ios-<version>.zip. Runs on macOS with Xcode and the
# aarch64-apple-ios, aarch64-apple-ios-sim and x86_64-apple-ios Rust targets.
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(sed -n 's/^version = "\(.*\)"$/\1/p' rust/Cargo.toml | head -n 1)
out=build/ios
rm -rf "$out"
mkdir -p "$out/simulator" dist

export IPHONEOS_DEPLOYMENT_TARGET=13.0
for target in aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios; do
  cargo build --manifest-path rust/Cargo.toml --release --target "$target" --features dart,swift
done

lipo -create \
  rust/target/aarch64-apple-ios-sim/release/libopen_vodozemac.a \
  rust/target/x86_64-apple-ios/release/libopen_vodozemac.a \
  -output "$out/simulator/libopen_vodozemac.a"
xcodebuild -create-xcframework \
  -library rust/target/aarch64-apple-ios/release/libopen_vodozemac.a \
  -library "$out/simulator/libopen_vodozemac.a" \
  -output "$out/OpenVodozemac.xcframework"

# flutter/ios/open_vodozemac.podspec links these two paths.
for slice in ios-arm64 ios-arm64_x86_64-simulator; do
  test -f "$out/OpenVodozemac.xcframework/$slice/libopen_vodozemac.a"
done

(cd "$out" && zip -qry "../../dist/open-vodozemac-ios-$version.zip" OpenVodozemac.xcframework)
echo "dist/open-vodozemac-ios-$version.zip"
