#!/usr/bin/env bash
# Cross-compile gfs-ffi for Android (macOS/Linux hosts).
# Usage: scripts/build-android-rust.sh -a arm64-v8a x86_64
set -euo pipefail

ABIS=("arm64-v8a" "x86_64")
PROFILE="mobile"
while getopts "a:p:" opt; do
  case "$opt" in
    a) IFS=',' read -r -a ABIS <<< "$OPTARG" ;;
    p) PROFILE="$OPTARG" ;;
    *) exit 2 ;;
  esac
done
# Support positional ABI names too (`-a arm64-v8a x86_64`).
shift $((OPTIND - 1))
if [[ $# -gt 0 ]]; then
  ABIS+=("$@")
fi

APP_DIR="$(cd "$(dirname "$0")/.." && pwd)"
REPO_ROOT="${GFS_REPO_ROOT:-$(cd "$APP_DIR/../.." && pwd)}"
SDK="${ANDROID_SDK_ROOT:-${ANDROID_HOME:-$HOME/Library/Android/sdk}}"
NDK="${ANDROID_NDK_HOME:-$(find "$SDK/ndk" -maxdepth 1 -mindepth 1 -type d | sort -V | tail -1)}"
TOOLCHAIN="$NDK/toolchains/llvm/prebuilt/$(uname -s | tr '[:upper:]' '[:lower:]')-x86_64/bin"
RUST_ROOT="$APP_DIR/android/app/src/main/rust"
TARGET_DIR="$REPO_ROOT/target/mobile-rn"

declare -A RUST_TARGET=(
  [arm64-v8a]="aarch64-linux-android"
  [armeabi-v7a]="armv7-linux-androideabi"
  [x86_64]="x86_64-linux-android"
)
declare -A CLANG=(
  [arm64-v8a]="aarch64-linux-android24-clang"
  [armeabi-v7a]="armv7a-linux-androideabi24-clang"
  [x86_64]="x86_64-linux-android24-clang"
)

for abi in "${ABIS[@]}"; do
  target="${RUST_TARGET[$abi]:-}"
  clang="${CLANG[$abi]:-}"
  if [[ -z "$target" || -z "$clang" ]]; then
    echo "Unknown ABI: $abi" >&2
    exit 2
  fi
  export "CARGO_TARGET_$(echo "$target" | tr '[:lower:]-' '[:upper:]_')_LINKER=$TOOLCHAIN/$clang"
  export "CC_${target//-/_}=$TOOLCHAIN/$clang"
  export "AR_${target//-/_}=$TOOLCHAIN/llvm-ar"
  export "CARGO_TARGET_$(echo "$target" | tr '[:lower:]-' '[:upper:]_')_RUSTFLAGS=-C link-arg=-Wl,-z,max-page-size=16384"
  echo "==> building $abi ($target)"
  cargo build -p gfs-ffi --profile "$PROFILE" --target "$target" --target-dir "$TARGET_DIR"
  mkdir -p "$RUST_ROOT/$abi"
  cp "$TARGET_DIR/$target/$PROFILE/libgfs_ffi.a" "$RUST_ROOT/$abi/libgfs_ffi.a"
done
