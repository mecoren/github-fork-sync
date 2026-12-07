// JNI shim: Kotlin TurboModule -> Rust C ABI.
//
// 这里只负责字符串/指针搬运，不实现任何业务规则。UTF-8 与 Java UTF-16
// 之间手动转换，避免 NewStringUTF 对 4 字节 emoji 使用 Modified UTF-8 的歧义。

#include <jni.h>

#include <cstdint>
#include <string>
#include <vector>

#include "gfs_rn.h"

namespace {

void AppendUtf8(std::string& out, std::uint32_t cp) {
  if (cp <= 0x7F) {
    out.push_back(static_cast<char>(cp));
  } else if (cp <= 0x7FF) {
    out.push_back(static_cast<char>(0xC0 | (cp >> 6)));
    out.push_back(static_cast<char>(0x80 | (cp & 0x3F)));
  } else if (cp <= 0xFFFF) {
    out.push_back(static_cast<char>(0xE0 | (cp >> 12)));
    out.push_back(static_cast<char>(0x80 | ((cp >> 6) & 0x3F)));
    out.push_back(static_cast<char>(0x80 | (cp & 0x3F)));
  } else {
    out.push_back(static_cast<char>(0xF0 | (cp >> 18)));
    out.push_back(static_cast<char>(0x80 | ((cp >> 12) & 0x3F)));
    out.push_back(static_cast<char>(0x80 | ((cp >> 6) & 0x3F)));
    out.push_back(static_cast<char>(0x80 | (cp & 0x3F)));
  }
}

std::string JStringToUtf8(JNIEnv* env, jstring value) {
  if (value == nullptr) {
    return {};
  }
  const jsize length = env->GetStringLength(value);
  const jchar* chars = env->GetStringChars(value, nullptr);
  if (chars == nullptr) {
    return {};
  }
  std::string out;
  out.reserve(static_cast<std::size_t>(length) * 3);
  for (jsize index = 0; index < length; ++index) {
    std::uint32_t cp = chars[index];
    if (cp >= 0xD800 && cp <= 0xDBFF && index + 1 < length) {
      const std::uint32_t low = chars[index + 1];
      if (low >= 0xDC00 && low <= 0xDFFF) {
        cp = 0x10000 + ((cp - 0xD800) << 10) + (low - 0xDC00);
        ++index;
      }
    }
    if (cp >= 0xD800 && cp <= 0xDFFF) {
      cp = 0xFFFD;
    }
    AppendUtf8(out, cp);
  }
  env->ReleaseStringChars(value, chars);
  return out;
}

jstring Utf8ToJString(JNIEnv* env, const std::string& text) {
  std::vector<jchar> units;
  units.reserve(text.size());
  std::size_t index = 0;
  while (index < text.size()) {
    const auto lead = static_cast<unsigned char>(text[index]);
    if (lead < 0x80) {
      units.push_back(static_cast<jchar>(lead));
      ++index;
      continue;
    }

    std::uint32_t cp = 0xFFFD;
    std::size_t extra = 0;
    if ((lead & 0xE0) == 0xC0) {
      cp = lead & 0x1F;
      extra = 1;
    } else if ((lead & 0xF0) == 0xE0) {
      cp = lead & 0x0F;
      extra = 2;
    } else if ((lead & 0xF8) == 0xF0) {
      cp = lead & 0x07;
      extra = 3;
    }

    bool valid = extra > 0 && index + extra < text.size();
    if (valid) {
      for (std::size_t offset = 1; offset <= extra; ++offset) {
        const auto byte = static_cast<unsigned char>(text[index + offset]);
        if ((byte & 0xC0) != 0x80) {
          valid = false;
          break;
        }
        cp = (cp << 6) | (byte & 0x3F);
      }
    }
    if (!valid) {
      cp = 0xFFFD;
      index += 1;
    } else {
      index += extra + 1;
    }

    if (cp <= 0xFFFF) {
      units.push_back(static_cast<jchar>(cp));
    } else {
      cp -= 0x10000;
      units.push_back(static_cast<jchar>(0xD800 + (cp >> 10)));
      units.push_back(static_cast<jchar>(0xDC00 + (cp & 0x3FF)));
    }
  }
  return env->NewString(units.data(), static_cast<jsize>(units.size()));
}

std::string TakeRustString(char* text) {
  if (text == nullptr) {
    return "{\"ok\":false,\"error\":\"Rust 返回了空字符串\"}";
  }
  std::string value(text);
  gfs_app_free_string(text);
  return value;
}

jstring ReturnOwned(JNIEnv* env, char* text) {
  const std::string value = TakeRustString(text);
  return Utf8ToJString(env, value);
}

jstring ErrorJson(JNIEnv* env, const char* message) {
  const std::string json =
      std::string("{\"ok\":false,\"error\":\"") + message + "\"}";
  return Utf8ToJString(env, json);
}

void ThrowLastError(JNIEnv* env) {
  const std::string message = TakeRustString(gfs_app_last_error());
  jclass type = env->FindClass("java/lang/IllegalStateException");
  if (type != nullptr) {
    env->ThrowNew(type, message.c_str());
  }
}

}  // namespace

extern "C" JNIEXPORT jlong JNICALL
Java_ai_githubforksync_rn_NativeGfsCoreModule_nativeCreate(JNIEnv* env,
                                                          jobject /*thiz*/,
                                                          jstring config) {
  const std::string json = JStringToUtf8(env, config);
  GfsRnApp* app = gfs_app_create(json.c_str());
  if (app == nullptr) {
    ThrowLastError(env);
    return 0;
  }
  return reinterpret_cast<jlong>(app);
}

extern "C" JNIEXPORT jstring JNICALL
Java_ai_githubforksync_rn_NativeGfsCoreModule_nativeLastError(
    JNIEnv* env, jobject /*thiz*/) {
  return ReturnOwned(env, gfs_app_last_error());
}

extern "C" JNIEXPORT jstring JNICALL
Java_ai_githubforksync_rn_NativeGfsCoreModule_nativeInitial(JNIEnv* env,
                                                           jobject /*thiz*/,
                                                           jlong handle) {
  if (handle == 0) {
    return ErrorJson(env, "应用尚未初始化");
  }
  return ReturnOwned(
      env, gfs_app_initial(reinterpret_cast<const GfsRnApp*>(handle)));
}

extern "C" JNIEXPORT jstring JNICALL
Java_ai_githubforksync_rn_NativeGfsCoreModule_nativeCall(JNIEnv* env,
                                                        jobject /*thiz*/,
                                                        jlong handle,
                                                        jstring method,
                                                        jstring args) {
  if (handle == 0) {
    return ErrorJson(env, "应用尚未初始化");
  }
  const std::string methodText = JStringToUtf8(env, method);
  const std::string argsText = JStringToUtf8(env, args);
  return ReturnOwned(env, gfs_app_call(reinterpret_cast<const GfsRnApp*>(handle),
                                      methodText.c_str(), argsText.c_str()));
}

extern "C" JNIEXPORT jstring JNICALL
Java_ai_githubforksync_rn_NativeGfsCoreModule_nativeMeta(JNIEnv* env,
                                                        jobject /*thiz*/,
                                                        jlong handle) {
  if (handle == 0) {
    return ErrorJson(env, "应用尚未初始化");
  }
  return ReturnOwned(env,
                     gfs_app_meta(reinterpret_cast<const GfsRnApp*>(handle)));
}

extern "C" JNIEXPORT jstring JNICALL
Java_ai_githubforksync_rn_NativeGfsCoreModule_nativeRows(JNIEnv* env,
                                                        jobject /*thiz*/,
                                                        jlong handle) {
  if (handle == 0) {
    return ErrorJson(env, "应用尚未初始化");
  }
  return ReturnOwned(env,
                     gfs_app_rows(reinterpret_cast<const GfsRnApp*>(handle)));
}

extern "C" JNIEXPORT jboolean JNICALL
Java_ai_githubforksync_rn_NativeGfsCoreModule_nativePump(JNIEnv* /*env*/,
                                                        jobject /*thiz*/,
                                                        jlong handle) {
  if (handle == 0) {
    return JNI_FALSE;
  }
  return gfs_app_pump(reinterpret_cast<const GfsRnApp*>(handle)) ? JNI_TRUE
                                                                 : JNI_FALSE;
}

extern "C" JNIEXPORT jstring JNICALL
Java_ai_githubforksync_rn_NativeGfsCoreModule_nativeEffects(JNIEnv* env,
                                                           jobject /*thiz*/,
                                                           jlong handle) {
  if (handle == 0) {
    return ErrorJson(env, "应用尚未初始化");
  }
  return ReturnOwned(
      env, gfs_app_effects(reinterpret_cast<const GfsRnApp*>(handle)));
}

extern "C" JNIEXPORT jlong JNICALL
Java_ai_githubforksync_rn_NativeGfsCoreModule_nativeScrollTarget(
    JNIEnv* /*env*/, jobject /*thiz*/, jlong handle) {
  if (handle == 0) {
    return -1;
  }
  return static_cast<jlong>(
      gfs_app_scroll_target(reinterpret_cast<const GfsRnApp*>(handle)));
}

extern "C" JNIEXPORT void JNICALL
Java_ai_githubforksync_rn_NativeGfsCoreModule_nativeDestroy(JNIEnv* /*env*/,
                                                           jobject /*thiz*/,
                                                           jlong handle) {
  if (handle != 0) {
    gfs_app_destroy(reinterpret_cast<GfsRnApp*>(handle));
  }
}

extern "C" JNIEXPORT jstring JNICALL
Java_ai_githubforksync_rn_NativeGfsCoreModule_nativeVersion(JNIEnv* env,
                                                           jobject /*thiz*/) {
  return ReturnOwned(env, gfs_app_version());
}

extern "C" JNIEXPORT jstring JNICALL
Java_ai_githubforksync_rn_NativeGfsCoreModule_nativeNavPages(
    JNIEnv* env, jobject /*thiz*/) {
  return ReturnOwned(env, gfs_app_nav_pages());
}
