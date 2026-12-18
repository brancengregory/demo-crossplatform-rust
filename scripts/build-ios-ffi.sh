#!/usr/bin/env bash
# Build the Swift-facing DemoFFI.xcframework for the native iOS stubs
# (Intents and WatchApp). Run on macOS with Xcode and the iOS Rust targets
# installed (nix develop .#mobile provides them via rust-overlay).
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [ "$(uname -s)" != "Darwin" ]; then
  echo "build-ios-ffi.sh needs macOS with Xcode" >&2
  exit 1
fi

case "${1:-debug}" in
  debug|Debug) cargo_args=(); profile_dir=debug ;;
  release|Release) cargo_args=(--release); profile_dir=release ;;
  *)
    echo "usage: $0 [debug|release]" >&2
    exit 1
    ;;
esac

out="$root/build/ios"
target_dir="$out/target"
cd "$root"

for target in aarch64-apple-ios aarch64-apple-ios-sim; do
  env -i HOME="$HOME" PATH="$PATH" IPHONEOS_DEPLOYMENT_TARGET=16.0 \
    cargo build --manifest-path "$root/Cargo.toml" -p ffi --lib \
    --target "$target" --target-dir "$target_dir" "${cargo_args[@]}"
done

bindings="$out/bindings"
rm -rf "$bindings" "$out/DemoFFI.xcframework" "$out/headers"
mkdir -p "$bindings" "$out/headers"
cargo run --quiet -p ffi --features cli --bin uniffi-bindgen -- \
  generate --library "$target_dir/aarch64-apple-ios/$profile_dir/libdemo_ffi.a" \
  --language swift --out-dir "$bindings"

# XCFramework requires the C module map to be named module.modulemap.
cp "$bindings/DemoFFIFFI.h" "$out/headers/DemoFFIFFI.h"
cp "$bindings/DemoFFIFFI.modulemap" "$out/headers/module.modulemap"

xcodebuild -create-xcframework \
  -library "$target_dir/aarch64-apple-ios/$profile_dir/libdemo_ffi.a" -headers "$out/headers" \
  -library "$target_dir/aarch64-apple-ios-sim/$profile_dir/libdemo_ffi.a" -headers "$out/headers" \
  -output "$out/DemoFFI.xcframework"

echo "XCFramework: $out/DemoFFI.xcframework"
echo "Swift bindings: $bindings"
