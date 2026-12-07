cmake_minimum_required(VERSION 3.22)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

set(RUST_LIB
    "${CMAKE_CURRENT_SOURCE_DIR}/../../rust/${ANDROID_ABI}/libgfs_ffi.a")

if(NOT EXISTS "${RUST_LIB}")
  message(FATAL_ERROR "Rust static library missing: ${RUST_LIB}")
endif()

add_library(gfs_ffi STATIC IMPORTED)
set_target_properties(gfs_ffi PROPERTIES IMPORTED_LOCATION "${RUST_LIB}")

add_library(gfsbridge SHARED gfs_jni.cpp)

find_library(LOG_LIB log)
find_library(ANDROID_LIB android)
find_library(Z_LIB z)

target_include_directories(gfsbridge PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/..)
target_compile_options(gfsbridge PRIVATE -Wall -Wextra -fexceptions)
target_link_libraries(
  gfsbridge
  gfs_ffi
  ${LOG_LIB}
  ${ANDROID_LIB}
  ${Z_LIB}
  m
  dl
  c++_shared)

# Android 15+ 16 KB page-size devices.
target_link_options(gfsbridge PRIVATE "-Wl,-z,max-page-size=16384")
