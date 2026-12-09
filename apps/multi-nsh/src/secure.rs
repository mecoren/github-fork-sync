//! Where the app keeps its state on each platform.
//!
//! Desktops keep the same `%APPDATA%\github-fork-sync` files as the GPUI
//! console, so a Windows user's settings and tokens carry over. Android has
//! no DPAPI: the vault's AES-256 data key is generated once, sealed by an
//! Android Keystore AES key (`tokens.key`), and both files live in the nsh
//! app data directory inside the app sandbox.

use gfs_vault::{Vault, VaultStore};

#[cfg(target_os = "android")]
use std::path::PathBuf;

/// The Android app data directory, or the process temp directory when nsh
/// has not set one (headless runs).
#[cfg(target_os = "android")]
pub fn android_data_dir() -> PathBuf {
    nsh_core::element::data_dir()
        .or_else(|| std::env::var_os("GFS_CONFIG_DIR").map(PathBuf::from))
        .unwrap_or_else(|| std::env::temp_dir().join("github-fork-sync"))
}

/// Loads settings from the platform's settings file.
pub fn load_settings() -> (gfs_settings::SettingsStore, Option<String>) {
    #[cfg(target_os = "android")]
    {
        gfs_settings::SettingsStore::load_from(android_data_dir().join("settings.json"))
    }
    #[cfg(not(target_os = "android"))]
    {
        gfs_settings::SettingsStore::load()
    }
}

/// Creates the logger in the platform's log directory.
pub fn init_logger() {
    #[cfg(target_os = "android")]
    {
        let dir = android_data_dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = gfs_settings::logger::init_at(dir.join("logs"));
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = gfs_settings::logger::init();
    }
}

/// Loads the vault and returns the store writes go through, its contents and
/// at most one warning to show.
pub fn load_vault() -> (VaultStore, Vault, Option<String>) {
    #[cfg(target_os = "android")]
    {
        let dir = android_data_dir();
        let _ = std::fs::create_dir_all(&dir);
        match android::data_key(&dir) {
            Ok((key, key_warning)) => {
                let store = VaultStore::at_with_key(dir.join("tokens.dat"), key);
                let (vault, vault_warning) = store.load();
                let warning = match (key_warning, vault_warning) {
                    (Some(first), Some(second)) => Some(format!("{first}；{second}")),
                    (first, second) => first.or(second),
                };
                (store, vault, warning)
            }
            Err(error) => {
                // Saving will fail with gfs-vault's own "no platform
                // encryption" message; say why before the user tries.
                let store = VaultStore::new();
                let (vault, warning) = store.load();
                let message = format!("Android Keystore 不可用，Token 无法安全保存：{error}");
                let warning = warning.map_or(message.clone(), |old| format!("{message}；{old}"));
                (store, vault, Some(warning))
            }
        }
    }
    #[cfg(not(target_os = "android"))]
    {
        let store = VaultStore::new();
        let (vault, warning) = store.load();
        (store, vault, warning)
    }
}

#[cfg(target_os = "android")]
mod android {
    use std::{fs, path::Path};

    use aes_gcm::aead::rand_core::RngCore;
    use jni::{
        JNIEnv, JavaVM,
        objects::{JByteArray, JObject, JValue},
    };

    /// The Keystore key that seals the vault's data key.
    const ALIAS: &str = "gfs_vault_key_v1";
    /// Sealed data key layout: 5-byte magic, IV length, IV, GCM ciphertext.
    const MAGIC: &[u8; 5] = b"GFSK1";
    const KEY_FILE: &str = "tokens.key";

    /// Returns the 32-byte data key, creating and sealing one on first use.
    /// A corrupt key file is replaced (its tokens cannot be recovered) and
    /// reported so the user knows to enter them again.
    pub(super) fn data_key(dir: &Path) -> Result<([u8; 32], Option<String>), String> {
        let path = dir.join(KEY_FILE);
        let mut warning = None;
        if path.is_file() {
            let sealed = fs::read(&path)
                .map_err(|error| format!("读取 {} 失败：{error}", path.display()))?;
            match unseal(&sealed) {
                Ok(key) => return Ok((key, None)),
                Err(error) => {
                    warning = Some(format!(
                        "Token 密钥文件无法解密（{error}），已重新生成；旧 Token 需要重新录入"
                    ));
                }
            }
        }
        let mut key = [0_u8; 32];
        aes_gcm::aead::OsRng.fill_bytes(&mut key);
        let sealed = seal(&key)?;
        fs::write(&path, sealed)
            .map_err(|error| format!("写入 {} 失败：{error}", path.display()))?;
        Ok((key, warning))
    }

    fn with_env<T>(f: impl FnOnce(&mut JNIEnv<'_>) -> Result<T, String>) -> Result<T, String> {
        let context = std::panic::catch_unwind(ndk_context::android_context)
            .map_err(|_| "Android 运行时尚未初始化".to_owned())?;
        let vm = unsafe { JavaVM::from_raw(context.vm().cast()) }
            .map_err(|error| format!("获取 JavaVM 失败：{error}"))?;
        let mut env = vm
            .attach_current_thread()
            .map_err(|error| format!("附加 JNI 线程失败：{error}"))?;
        f(&mut env)
    }

    fn seal(data_key: &[u8; 32]) -> Result<Vec<u8>, String> {
        with_env(|env| {
            let key = keystore_key(env)?;
            let cipher = cipher(env)?;
            env.call_method(
                &cipher,
                "init",
                "(ILjava/security/Key;)V",
                &[JValue::Int(1), JValue::Object(&key)],
            )
            .map_err(jni_error("初始化加密"))?;
            let iv = env
                .call_method(&cipher, "getIV", "()[B", &[])
                .map_err(jni_error("读取 IV"))?
                .l()
                .map_err(jni_error("读取 IV"))?;
            let iv = env
                .convert_byte_array(JByteArray::from(iv))
                .map_err(jni_error("读取 IV 字节"))?;
            let input = env
                .byte_array_from_slice(data_key)
                .map_err(jni_error("写入数据密钥"))?;
            let sealed = env
                .call_method(&cipher, "doFinal", "([B)[B", &[JValue::Object(&input)])
                .map_err(jni_error("加密数据密钥"))?
                .l()
                .map_err(jni_error("加密数据密钥"))?;
            let sealed = env
                .convert_byte_array(JByteArray::from(sealed))
                .map_err(jni_error("读取密文"))?;
            let mut output = Vec::with_capacity(MAGIC.len() + 1 + iv.len() + sealed.len());
            output.extend_from_slice(MAGIC);
            output.push(iv.len() as u8);
            output.extend_from_slice(&iv);
            output.extend_from_slice(&sealed);
            Ok(output)
        })
    }

    fn unseal(blob: &[u8]) -> Result<[u8; 32], String> {
        let header = MAGIC.len() + 1;
        if blob.len() <= header || &blob[..MAGIC.len()] != MAGIC {
            return Err("密钥文件格式不受支持".to_owned());
        }
        let iv_len = blob[MAGIC.len()] as usize;
        if !(12..=16).contains(&iv_len) || blob.len() <= header + iv_len {
            return Err("密钥文件格式不受支持".to_owned());
        }
        let iv = &blob[header..header + iv_len];
        let sealed = &blob[header + iv_len..];
        with_env(|env| {
            let key = keystore_key(env)?;
            let cipher = cipher(env)?;
            let iv = env
                .byte_array_from_slice(iv)
                .map_err(jni_error("写入 IV"))?;
            let spec_class = env
                .find_class("javax/crypto/spec/GCMParameterSpec")
                .map_err(jni_error("查找 GCMParameterSpec"))?;
            let spec = env
                .new_object(
                    spec_class,
                    "(I[B)V",
                    &[JValue::Int(128), JValue::Object(&iv)],
                )
                .map_err(jni_error("创建 GCMParameterSpec"))?;
            env.call_method(
                &cipher,
                "init",
                "(ILjava/security/Key;Ljava/security/spec/AlgorithmParameterSpec;)V",
                &[JValue::Int(2), JValue::Object(&key), JValue::Object(&spec)],
            )
            .map_err(jni_error("初始化解密"))?;
            let sealed = env
                .byte_array_from_slice(sealed)
                .map_err(jni_error("写入密文"))?;
            let plain = env
                .call_method(&cipher, "doFinal", "([B)[B", &[JValue::Object(&sealed)])
                .map_err(jni_error("解密数据密钥"))?
                .l()
                .map_err(jni_error("解密数据密钥"))?;
            let plain = env
                .convert_byte_array(JByteArray::from(plain))
                .map_err(jni_error("读取明文"))?;
            plain
                .try_into()
                .map_err(|_| "数据密钥长度不是 32 字节".to_owned())
        })
    }

    fn cipher<'local>(env: &mut JNIEnv<'local>) -> Result<JObject<'local>, String> {
        let class = env
            .find_class("javax/crypto/Cipher")
            .map_err(jni_error("查找 Cipher"))?;
        let name = env
            .new_string("AES/GCM/NoPadding")
            .map_err(jni_error("创建算法名"))?;
        env.call_static_method(
            &class,
            "getInstance",
            "(Ljava/lang/String;)Ljavax/crypto/Cipher;",
            &[JValue::Object(&name)],
        )
        .map_err(jni_error("创建 Cipher"))?
        .l()
        .map_err(jni_error("创建 Cipher"))
    }

    /// The Android Keystore AES key, generated on first use. It never leaves
    /// the Keystore: `Cipher` performs the work inside the system process.
    fn keystore_key<'local>(env: &mut JNIEnv<'local>) -> Result<JObject<'local>, String> {
        let class = env
            .find_class("java/security/KeyStore")
            .map_err(jni_error("查找 KeyStore"))?;
        let provider = env
            .new_string("AndroidKeyStore")
            .map_err(jni_error("创建 KeyStore 名"))?;
        let store = env
            .call_static_method(
                &class,
                "getInstance",
                "(Ljava/lang/String;)Ljava/security/KeyStore;",
                &[JValue::Object(&provider)],
            )
            .map_err(jni_error("打开 AndroidKeyStore"))?
            .l()
            .map_err(jni_error("打开 AndroidKeyStore"))?;
        env.call_method(
            &store,
            "load",
            "(Ljava/security/KeyStore$LoadStoreParameter;)V",
            &[JValue::Object(&JObject::null())],
        )
        .map_err(jni_error("加载 AndroidKeyStore"))?;
        let alias = env.new_string(ALIAS).map_err(jni_error("创建别名"))?;
        let exists = env
            .call_method(
                &store,
                "containsAlias",
                "(Ljava/lang/String;)Z",
                &[JValue::Object(&alias)],
            )
            .map_err(jni_error("查询 Keystore 密钥"))?
            .z()
            .map_err(jni_error("查询 Keystore 密钥"))?;
        if !exists {
            generate_key(env, &alias)?;
        }
        env.call_method(
            &store,
            "getKey",
            "(Ljava/lang/String;[C)Ljava/security/Key;",
            &[JValue::Object(&alias), JValue::Object(&JObject::null())],
        )
        .map_err(jni_error("读取 Keystore 密钥"))?
        .l()
        .map_err(jni_error("读取 Keystore 密钥"))
    }

    fn generate_key(env: &mut JNIEnv<'_>, alias: &JObject<'_>) -> Result<(), String> {
        let class = env
            .find_class("javax/crypto/KeyGenerator")
            .map_err(jni_error("查找 KeyGenerator"))?;
        let algorithm = env.new_string("AES").map_err(jni_error("创建算法名"))?;
        let provider = env
            .new_string("AndroidKeyStore")
            .map_err(jni_error("创建 KeyStore 名"))?;
        let generator = env
            .call_static_method(
                &class,
                "getInstance",
                "(Ljava/lang/String;Ljava/lang/String;)Ljavax/crypto/KeyGenerator;",
                &[JValue::Object(&algorithm), JValue::Object(&provider)],
            )
            .map_err(jni_error("打开 KeyGenerator"))?
            .l()
            .map_err(jni_error("打开 KeyGenerator"))?;
        let builder_class = env
            .find_class("android/security/keystore/KeyGenParameterSpec$Builder")
            .map_err(jni_error("查找 KeyGenParameterSpec"))?;
        let gcm = env.new_string("GCM").map_err(jni_error("创建分组模式"))?;
        let modes = env
            .new_object_array(1, "java/lang/String", &gcm)
            .map_err(jni_error("创建分组模式"))?;
        let padding = env
            .new_string("NoPadding")
            .map_err(jni_error("创建填充模式"))?;
        let paddings = env
            .new_object_array(1, "java/lang/String", &padding)
            .map_err(jni_error("创建填充模式"))?;
        // PURPOSE_ENCRYPT | PURPOSE_DECRYPT
        let builder = env
            .new_object(
                builder_class,
                "(Ljava/lang/String;I)V",
                &[JValue::Object(alias), JValue::Int(3)],
            )
            .map_err(jni_error("创建密钥参数"))?;
        let builder = env
            .call_method(
                &builder,
                "setBlockModes",
                "([Ljava/lang/String;)Landroid/security/keystore/KeyGenParameterSpec$Builder;",
                &[JValue::Object(&modes)],
            )
            .map_err(jni_error("设置分组模式"))?
            .l()
            .map_err(jni_error("设置分组模式"))?;
        let builder = env
            .call_method(
                &builder,
                "setEncryptionPaddings",
                "([Ljava/lang/String;)Landroid/security/keystore/KeyGenParameterSpec$Builder;",
                &[JValue::Object(&paddings)],
            )
            .map_err(jni_error("设置填充模式"))?
            .l()
            .map_err(jni_error("设置填充模式"))?;
        let builder = env
            .call_method(
                &builder,
                "setKeySize",
                "(I)Landroid/security/keystore/KeyGenParameterSpec$Builder;",
                &[JValue::Int(256)],
            )
            .map_err(jni_error("设置密钥长度"))?
            .l()
            .map_err(jni_error("设置密钥长度"))?;
        let spec = env
            .call_method(
                &builder,
                "build",
                "()Landroid/security/keystore/KeyGenParameterSpec;",
                &[],
            )
            .map_err(jni_error("构建密钥参数"))?
            .l()
            .map_err(jni_error("构建密钥参数"))?;
        env.call_method(
            &generator,
            "init",
            "(Ljava/security/spec/AlgorithmParameterSpec;)V",
            &[JValue::Object(&spec)],
        )
        .map_err(jni_error("初始化 KeyGenerator"))?;
        std::mem::drop(
            env.call_method(&generator, "generateKey", "()Ljavax/crypto/SecretKey;", &[])
                .map_err(jni_error("生成 Keystore 密钥"))?,
        );
        Ok(())
    }

    fn jni_error(step: &'static str) -> impl FnOnce(jni::errors::Error) -> String {
        move |error| format!("{step}失败：{error}")
    }
}
