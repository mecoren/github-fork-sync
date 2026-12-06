#!/usr/bin/env bash
# 为 iOS 构建 Rust 静态库（需在 macOS + Xcode 环境执行）。
#
#   ./scripts/build-ios-rust.sh [aarch64-apple-ios|aarch64-apple-ios-sim|x86_64-apple-ios]
#
# 产物：ios/Frameworks/libgfs_ffi.a
# 在 Xcode 的 Build Settings 中把 ios/Frameworks 加入 Library Search Paths，
# 并在 Other Linker Flags 中加入 -lgfs_ffi，即可以 ExternalLibrary.process 加载。
set -euo pipefail

cd "$(dirname "$0")/.."
TARGET="${1:-aarch64-apple-ios}"
PROFILE="${GFS_IOS_PROFILE:-mobile}"
OUT="ios/Frameworks"

rustup target add "$TARGET"
cargo build -p gfs-ffi --profile "$PROFILE" --target "$TARGET" --target-dir target/ios

mkdir -p "$OUT"
cp "target/ios/$TARGET/$PROFILE/libgfs_ffi.a" "$OUT/libgfs_ffi.a"
echo "-> $OUT/libgfs_ffi.a ($TARGET)"
