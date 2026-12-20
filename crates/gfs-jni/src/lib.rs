//! `gfs-bridge` 的 JNI 导出。
//!
//! 桌面 JVM 与 Android 共用同一份动态库；Kotlin 侧只做字符串/句柄传递，
//! 所有状态与业务规则仍在 `gfs-state` 中。

use gfs_bridge::{AppHandle, create_app_from_json};
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use jni::sys::{jboolean, jlong, jstring};

fn rust_string(env: &mut JNIEnv, value: &JString) -> Option<String> {
    env.get_string(value).ok().map(Into::into)
}

fn java_string(env: &mut JNIEnv, value: &str) -> jstring {
    env.new_string(value)
        .map(|value| value.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

fn throw(env: &mut JNIEnv, class: &str, message: &str) {
    let _ = env.throw_new(class, message);
}

fn app<'a>(handle: jlong) -> Option<&'a AppHandle> {
    if handle == 0 {
        None
    } else {
        // 句柄由 Kotlin 侧保证在 destroy 前一直有效；这里只做只读借用。
        Some(unsafe { &*(handle as *const AppHandle) })
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_compose_core_NativeBridge_nativeCreate(
    mut env: JNIEnv,
    _this: JObject,
    config: JString,
) -> jlong {
    let Some(config) = rust_string(&mut env, &config) else {
        throw(
            &mut env,
            "java/lang/IllegalArgumentException",
            "配置不是有效字符串",
        );
        return 0;
    };
    match create_app_from_json(&config) {
        Ok(handle) => Box::into_raw(Box::new(handle)) as jlong,
        Err(error) => {
            throw(
                &mut env,
                "java/lang/IllegalStateException",
                &error.to_string(),
            );
            0
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_compose_core_NativeBridge_nativeDestroy(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) {
    if handle != 0 {
        drop(unsafe { Box::from_raw(handle as *mut AppHandle) });
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_compose_core_NativeBridge_nativeAppConfig(
    mut env: JNIEnv,
    _this: JObject,
) -> jstring {
    java_string(&mut env, &gfs_bridge::api::app_config_json())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_compose_core_NativeBridge_nativeAppVersion(
    mut env: JNIEnv,
    _this: JObject,
) -> jstring {
    java_string(&mut env, gfs_bridge::api::app_version())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_compose_core_NativeBridge_nativeMeta(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jstring {
    let Some(app) = app(handle) else {
        throw(
            &mut env,
            "java/lang/IllegalStateException",
            "应用句柄已释放",
        );
        return std::ptr::null_mut();
    };
    java_string(&mut env, &app.meta_json())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_compose_core_NativeBridge_nativeRows(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jstring {
    let Some(app) = app(handle) else {
        throw(
            &mut env,
            "java/lang/IllegalStateException",
            "应用句柄已释放",
        );
        return std::ptr::null_mut();
    };
    java_string(&mut env, &app.rows_json())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_compose_core_NativeBridge_nativeTableRevision(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jlong {
    app(handle).map_or(-1, AppHandle::table_revision)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_compose_core_NativeBridge_nativePump(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jboolean {
    app(handle).is_some_and(AppHandle::pump) as jboolean
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_compose_core_NativeBridge_nativeTakeEffects(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jstring {
    let Some(app) = app(handle) else {
        throw(
            &mut env,
            "java/lang/IllegalStateException",
            "应用句柄已释放",
        );
        return std::ptr::null_mut();
    };
    java_string(&mut env, &app.effects_json())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_compose_core_NativeBridge_nativeTakeScrollTarget(
    _env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jlong {
    app(handle)
        .and_then(AppHandle::take_scroll_target)
        .unwrap_or(-1)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_compose_core_NativeBridge_nativeWindowBounds(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
) -> jstring {
    let Some(app) = app(handle) else {
        return std::ptr::null_mut();
    };
    match app.window_bounds_json() {
        Some(value) => java_string(&mut env, &value),
        None => std::ptr::null_mut(),
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_compose_core_NativeBridge_nativeCommand(
    mut env: JNIEnv,
    _this: JObject,
    handle: jlong,
    command: JString,
) -> jstring {
    let Some(app) = app(handle) else {
        throw(
            &mut env,
            "java/lang/IllegalStateException",
            "应用句柄已释放",
        );
        return std::ptr::null_mut();
    };
    let Some(command) = rust_string(&mut env, &command) else {
        throw(
            &mut env,
            "java/lang/IllegalArgumentException",
            "命令不是有效字符串",
        );
        return std::ptr::null_mut();
    };
    match app.command_json(&command) {
        Ok(Some(value)) => java_string(&mut env, &value),
        Ok(None) => std::ptr::null_mut(),
        Err(error) => {
            throw(
                &mut env,
                "java/lang/IllegalStateException",
                &error.to_string(),
            );
            std::ptr::null_mut()
        }
    }
}

// mobile-cmp 使用独立 Kotlin 包 `ai.githubforksync.mobile`；以下为兼容旧调用方而保留的同名 JNI 别名。
#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_mobile_core_NativeBridge_nativeCreate(
    env: JNIEnv,
    this: JObject,
    config: JString,
) -> jlong {
    Java_ai_githubforksync_compose_core_NativeBridge_nativeCreate(env, this, config)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_mobile_core_NativeBridge_nativeDestroy(
    env: JNIEnv,
    this: JObject,
    handle: jlong,
) {
    Java_ai_githubforksync_compose_core_NativeBridge_nativeDestroy(env, this, handle)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_mobile_core_NativeBridge_nativeAppConfig(
    env: JNIEnv,
    this: JObject,
) -> jstring {
    Java_ai_githubforksync_compose_core_NativeBridge_nativeAppConfig(env, this)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_mobile_core_NativeBridge_nativeAppVersion(
    env: JNIEnv,
    this: JObject,
) -> jstring {
    Java_ai_githubforksync_compose_core_NativeBridge_nativeAppVersion(env, this)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_mobile_core_NativeBridge_nativeMeta(
    env: JNIEnv,
    this: JObject,
    handle: jlong,
) -> jstring {
    Java_ai_githubforksync_compose_core_NativeBridge_nativeMeta(env, this, handle)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_mobile_core_NativeBridge_nativeRows(
    env: JNIEnv,
    this: JObject,
    handle: jlong,
) -> jstring {
    Java_ai_githubforksync_compose_core_NativeBridge_nativeRows(env, this, handle)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_mobile_core_NativeBridge_nativeTableRevision(
    env: JNIEnv,
    this: JObject,
    handle: jlong,
) -> jlong {
    Java_ai_githubforksync_compose_core_NativeBridge_nativeTableRevision(env, this, handle)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_mobile_core_NativeBridge_nativePump(
    env: JNIEnv,
    this: JObject,
    handle: jlong,
) -> jboolean {
    Java_ai_githubforksync_compose_core_NativeBridge_nativePump(env, this, handle)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_mobile_core_NativeBridge_nativeTakeEffects(
    env: JNIEnv,
    this: JObject,
    handle: jlong,
) -> jstring {
    Java_ai_githubforksync_compose_core_NativeBridge_nativeTakeEffects(env, this, handle)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_mobile_core_NativeBridge_nativeTakeScrollTarget(
    env: JNIEnv,
    this: JObject,
    handle: jlong,
) -> jlong {
    Java_ai_githubforksync_compose_core_NativeBridge_nativeTakeScrollTarget(env, this, handle)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_mobile_core_NativeBridge_nativeWindowBounds(
    env: JNIEnv,
    this: JObject,
    handle: jlong,
) -> jstring {
    Java_ai_githubforksync_compose_core_NativeBridge_nativeWindowBounds(env, this, handle)
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_mobile_core_NativeBridge_nativeCommand(
    env: JNIEnv,
    this: JObject,
    handle: jlong,
    command: JString,
) -> jstring {
    Java_ai_githubforksync_compose_core_NativeBridge_nativeCommand(env, this, handle, command)
}

/// Android 上 reqwest 使用 rustls-platform-verifier 校验系统证书；首次联网前必须
/// 注入 application Context，否则验证器会直接 abort。仅在 Android 目标编译。
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_ai_githubforksync_mobile_core_AndroidNativeBridge_nativeInitAndroid(
    mut env: JNIEnv,
    _this: JObject,
    context: JObject,
) {
    if let Err(error) = rustls_platform_verifier::android::init_with_env(&mut env, context) {
        throw(
            &mut env,
            "java/lang/IllegalStateException",
            &format!("初始化 TLS 证书校验失败：{error}"),
        );
    }
}
