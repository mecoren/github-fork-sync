#!/usr/bin/env bash
# Build gfs-ffi static libraries for iOS and assemble GfsFFI.xcframework.
# macOS + Xcode only. Run from apps/mobile-rn.
set -euo pipefail

APP_DIR="$(cd "$(dirname "$0")/.." && pwd)"
REPO_ROOT="${GFS_REPO_ROOT:-$(cd "$APP_DIR/../.." && pwd)}"
TARGET_DIR="$REPO_ROOT/target/mobile-rn-ios"
PROFILE="mobile"
OUT_DIR="$APP_DIR/ios/Rust"
BUILD_DIR="$OUT_DIR/build"

mkdir -p "$BUILD_DIR"

build_target() {
  local target="$1"
  local output="$2"
  echo "==> building $target"
  cargo build \
    --manifest-path "$REPO_ROOT/Cargo.toml" \
    -p gfs-ffi \
    --profile "$PROFILE" \
    --target "$target" \
    --target-dir "$TARGET_DIR"
  cp "$TARGET_DIR/$target/$PROFILE/libgfs_ffi.a" "$output"
}

build_target aarch64-apple-ios "$BUILD_DIR/libgfs_ffi_device.a"
build_target aarch64-apple-ios-sim "$BUILD_DIR/libgfs_ffi_sim_arm64.a"
build_target x86_64-apple-ios "$BUILD_DIR/libgfs_ffi_sim_x86_64.a"

lipo -create \
  "$BUILD_DIR/libgfs_ffi_sim_arm64.a" \
  "$BUILD_DIR/libgfs_ffi_sim_x86_64.a" \
  -output "$BUILD_DIR/libgfs_ffi_sim.a"

rm -rf "$OUT_DIR/GfsFFI.xcframework"
xcodebuild -create-xcframework \
  -library "$BUILD_DIR/libgfs_ffi_device.a" \
  -library "$BUILD_DIR/libgfs_ffi_sim.a" \
  -output "$OUT_DIR/GfsFFI.xcframework"

echo "done: $OUT_DIR/GfsFFI.xcframework"
