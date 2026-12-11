#!/usr/bin/env bash
# Builds ChatCrypto.xcframework, static libraries for iOS devices and the
# simulator holding both the Dart and the Swift entry points, into
# dist/chat-crypto-ios-<version>.zip. Runs on macOS with Xcode and the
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
  rust/target/aarch64-apple-ios-sim/release/libchat_crypto.a \
  rust/target/x86_64-apple-ios/release/libchat_crypto.a \
  -output "$out/simulator/libchat_crypto.a"
xcodebuild -create-xcframework \
  -library rust/target/aarch64-apple-ios/release/libchat_crypto.a \
  -library "$out/simulator/libchat_crypto.a" \
  -output "$out/ChatCrypto.xcframework"

# flutter/ios/chat_crypto.podspec links these two paths.
for slice in ios-arm64 ios-arm64_x86_64-simulator; do
  test -f "$out/ChatCrypto.xcframework/$slice/libchat_crypto.a"
done

(cd "$out" && zip -qry "../../dist/chat-crypto-ios-$version.zip" ChatCrypto.xcframework)
echo "dist/chat-crypto-ios-$version.zip"
