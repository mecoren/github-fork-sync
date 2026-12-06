//! Token 文件加密。
//!
//! 桌面端沿用 Windows DPAPI（与历史 `tokens.dat` 完全兼容）；移动端没有 DPAPI，
//! 改为由宿主（Flutter 侧的系统安全存储）注入 32 字节数据密钥的 AES-256-GCM。
//! 两种实现共用同一份写入/备份/原子替换逻辑，因此 `tokens.dat` 的读写行为一致。

use anyhow::{Result, bail};

/// 加密方式。
pub(crate) enum Cipher {
    /// 平台默认：Windows 使用 DPAPI，其它平台报错（必须显式注入密钥）。
    Platform,
    /// AES-256-GCM，密钥由宿主提供。
    Aes256Gcm([u8; 32]),
}

impl Cipher {
    pub(crate) fn protect(&self, data: &[u8]) -> Result<Vec<u8>> {
        match self {
            Self::Platform => protect_platform(data),
            Self::Aes256Gcm(key) => aes_protect(key, data),
        }
    }

    pub(crate) fn unprotect(&self, data: &[u8]) -> Result<Vec<u8>> {
        match self {
            Self::Platform => unprotect_platform(data),
            Self::Aes256Gcm(key) => aes_unprotect(key, data),
        }
    }
}

#[cfg(windows)]
fn protect_platform(data: &[u8]) -> Result<Vec<u8>> {
    use windows::{
        Win32::{
            Foundation::{HLOCAL, LocalFree},
            Security::Cryptography::{
                CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData,
            },
        },
        core::PCWSTR,
    };

    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(
            &input,
            PCWSTR::null(),
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )?;
    }
    let bytes =
        unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
    unsafe {
        let _ = LocalFree(Some(HLOCAL(output.pbData as *mut core::ffi::c_void)));
    }
    Ok(bytes)
}

#[cfg(windows)]
fn unprotect_platform(data: &[u8]) -> Result<Vec<u8>> {
    use windows::Win32::{
        Foundation::{HLOCAL, LocalFree},
        Security::Cryptography::{
            CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptUnprotectData,
        },
    };

    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(
            &input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut output,
        )?;
    }
    let bytes =
        unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
    unsafe {
        let _ = LocalFree(Some(HLOCAL(output.pbData as *mut core::ffi::c_void)));
    }
    Ok(bytes)
}

#[cfg(not(windows))]
fn protect_platform(_data: &[u8]) -> Result<Vec<u8>> {
    bail!("当前平台没有系统级 Token 加密，请使用安全存储注入的数据密钥")
}

#[cfg(not(windows))]
fn unprotect_platform(_data: &[u8]) -> Result<Vec<u8>> {
    bail!("当前平台没有系统级 Token 加密，请使用安全存储注入的数据密钥")
}

/// AES 密文布局：5 字节魔数 + 12 字节随机 nonce + GCM 密文（含 16 字节认证标签）。
const MAGIC: &[u8; 5] = b"GFSV1";
const NONCE_LEN: usize = 12;

fn aes_protect(key: &[u8; 32], data: &[u8]) -> Result<Vec<u8>> {
    use aes_gcm::{
        Aes256Gcm,
        aead::{Aead, AeadCore, KeyInit, OsRng},
    };

    let cipher = Aes256Gcm::new(key.into());
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ciphertext = cipher
        .encrypt(&nonce, data)
        .map_err(|_| anyhow::anyhow!("Token 加密失败"))?;
    let mut output = Vec::with_capacity(MAGIC.len() + NONCE_LEN + ciphertext.len());
    output.extend_from_slice(MAGIC);
    output.extend_from_slice(nonce.as_slice());
    output.extend_from_slice(&ciphertext);
    Ok(output)
}

fn aes_unprotect(key: &[u8; 32], data: &[u8]) -> Result<Vec<u8>> {
    use aes_gcm::{
        Aes256Gcm,
        aead::{Aead, KeyInit},
    };

    let header = MAGIC.len() + NONCE_LEN;
    if data.len() <= header || &data[..MAGIC.len()] != MAGIC {
        bail!("Token 文件格式不受支持");
    }
    let nonce = aes_gcm::Nonce::from_slice(&data[MAGIC.len()..header]);
    let cipher = Aes256Gcm::new(key.into());
    cipher
        .decrypt(nonce, &data[header..])
        .map_err(|_| anyhow::anyhow!("Token 文件解密失败"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aes_round_trips_arbitrary_bytes() {
        let cipher = Cipher::Aes256Gcm([7u8; 32]);
        let plain = b"hello github token \x00\xff";
        let sealed = cipher.protect(plain).unwrap();
        assert_ne!(sealed, plain);
        assert_eq!(cipher.unprotect(&sealed).unwrap(), plain);
    }

    #[test]
    fn aes_rejects_other_keys_and_tampering() {
        let sealed = Cipher::Aes256Gcm([1u8; 32]).protect(b"secret").unwrap();
        assert!(Cipher::Aes256Gcm([2u8; 32]).unprotect(&sealed).is_err());
        let mut broken = sealed.clone();
        let last = broken.len() - 1;
        broken[last] ^= 0xff;
        assert!(Cipher::Aes256Gcm([1u8; 32]).unprotect(&broken).is_err());
    }
}
