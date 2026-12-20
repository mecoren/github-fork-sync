package ai.githubforksync.mobile.core

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Token 数据密钥：32 字节随机值用 Android Keystore 的 AES-GCM 包裹后存
 * SharedPreferences。Rust 侧只拿到明文密钥，文件仍是 `GFSV1` AES-GCM 格式，
 * 与 `gfs-vault` 的注入密钥路径一致。
 */
internal object SecureVaultKey {
    private const val PREFS = "gfs_secure"
    private const val ENTRY = "vault_key"
    private const val ALIAS = "gfs_vault_key"

    fun loadOrCreate(context: Context): ByteArray {
        val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val stored = prefs.getString(ENTRY, null)
        if (stored != null) {
            try {
                return decrypt(Base64.decode(stored, Base64.NO_WRAP))
            } catch (_: Throwable) {
                // Keystore 主密钥失效时重建数据密钥，旧 tokens.dat 将不可读。
            }
        }
        val raw = ByteArray(32).also { SecureRandom().nextBytes(it) }
        val encrypted = encrypt(raw)
        prefs.edit().putString(ENTRY, Base64.encodeToString(encrypted, Base64.NO_WRAP)).apply()
        return raw
    }

    private fun key(): SecretKey {
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (store.getEntry(ALIAS, null) as? KeyStore.SecretKeyEntry)?.let { return it.secretKey }
        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        generator.init(
            KeyGenParameterSpec.Builder(
                ALIAS,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT,
            )
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build(),
        )
        return generator.generateKey()
    }

    private fun encrypt(raw: ByteArray): ByteArray {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, key())
        val iv = cipher.iv
        return iv + cipher.doFinal(raw)
    }

    private fun decrypt(payload: ByteArray): ByteArray {
        val iv = payload.copyOfRange(0, 12)
        val body = payload.copyOfRange(12, payload.size)
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, key(), GCMParameterSpec(128, iv))
        return cipher.doFinal(body)
    }
}
