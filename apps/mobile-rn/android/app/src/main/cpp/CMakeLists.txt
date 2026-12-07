cmake_minimum_required(VERSION 3.22)

# 必须保留 RN 的默认 appmodules：它注册 PlatformConstants 等核心 TurboModule。
project(appmodules CXX)

include(${REACT_ANDROID_DIR}/cmake-utils/ReactNative-application.cmake)

# 单独的 gfsbridge.so 承载 Rust C ABI 的 JNI shim，避免覆盖默认 OnLoad.cpp。
add_subdirectory(gfsbridge)
