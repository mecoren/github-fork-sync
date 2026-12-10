#!/usr/bin/env bash
# macOS / Linux 上的 Android Rust 交叉编译（Windows 用 build-android-rust.ps1）。
# 用法：./scripts/build-android-rust.sh -a arm64-v8a -a x86_64
set -euo pipefail

cd "$(dirname "$0")/.."
REPO_ROOT="$(cd ../.. && pwd)"
PROFILE="${GFS_RUST_PROFILE:-mobile}"

ABIS=()
while getopts "a:" opt; do
  case "$opt" in
    a)
      IFS=',' read -r -a abis <<< "$OPTARG"
      ABIS+=("${abis[@]}")
      ;;
    *) echo "未知参数" >&2; exit 1 ;;
  esac
done
if [ ${#ABIS[@]} -eq 0 ]; then
  ABIS=(arm64-v8a armeabi-v7a x86_64)
fi

SDK="${ANDROID_SDK_ROOT:-${ANDROID_HOME:-$HOME/Library/Android/sdk}}"
NDK="${ANDROID_NDK_HOME:-$(ls -d "$SDK"/ndk/* 2>/dev/null | sort -V | tail -1)}"
if [ -z "${NDK:-}" ] || [ ! -d "$NDK" ]; then
  echo "未找到 Android NDK，请设置 ANDROID_NDK_HOME" >&2
  exit 1
fi

case "$(uname -s)" in
  Darwin) HOST=darwin-x86_64 ;;
  *) HOST=linux-x86_64 ;;
esac
TOOLCHAIN="$NDK/toolchains/llvm/prebuilt/$HOST/bin"

declare -A RUST=(
  [arm64-v8a]=aarch64-linux-android
  [armeabi-v7a]=armv7-linux-androideabi
  [x86_64]=x86_64-linux-android
)
declare -A CLANG=(
  [arm64-v8a]=aarch64-linux-android24-clang
  [armeabi-v7a]=armv7a-linux-androideabi24-clang
  [x86_64]=x86_64-linux-android24-clang
)

for abi in "${ABIS[@]}"; do
  triple="${RUST[$abi]:-}"
  if [ -z "$triple" ]; then
    echo "未知 ABI：$abi" >&2
    exit 1
  fi
  export "CARGO_TARGET_$(echo "$triple" | tr 'a-z-' 'A-Z_')_LINKER=$TOOLCHAIN/${CLANG[$abi]}"
  export "CC_$(echo "$triple" | tr '-' '_')=$TOOLCHAIN/${CLANG[$abi]}"
  export "AR_$(echo "$triple" | tr '-' '_')=$TOOLCHAIN/llvm-ar"

  echo "==> 构建 $abi ($triple)"
  cargo build -p gfs-ffi --profile "$PROFILE" --target "$triple" \
    --target-dir "$REPO_ROOT/target/android"
  dest="android/app/src/main/jniLibs/$abi"
  mkdir -p "$dest"
  cp "$REPO_ROOT/target/android/$triple/$PROFILE/libgfs_ffi.so" "$dest/libgfs_ffi.so"
  echo "    -> $dest/libgfs_ffi.so"
done
