package io.vectorapp

import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Device protection for accounts with no PIN: a key that never leaves the Keystore (TEE)
 * seals the account's vault key. No user authentication, so background sync and pushes open it;
 * a copy of the app's files opens nowhere else. One alias per account, one for the cache.
 */
object DeviceKey {
    private const val KEYSTORE = "AndroidKeyStore"
    private const val IV_BYTES = 12
    private const val TAG_BITS = 128

    private fun alias(id: String) = "vector_device_" + id

    private fun key(id: String, create: Boolean): SecretKey? {
        val ks = KeyStore.getInstance(KEYSTORE).apply { load(null) }
        (ks.getKey(alias(id), null) as? SecretKey)?.let { return it }
        if (!create) return null
        val gen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE)
        gen.init(
            KeyGenParameterSpec.Builder(alias(id), KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build()
        )
        return gen.generateKey()
    }

    /** iv ‖ ciphertext, or null on any failure. */
    @JvmStatic
    fun seal(id: String, plain: ByteArray): ByteArray? = try {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, key(id, true))
        cipher.iv + cipher.doFinal(plain)
    } catch (e: Exception) {
        android.util.Log.w("Vector", "DeviceKey.seal: $e")
        null
    }

    @JvmStatic
    fun open(id: String, sealed: ByteArray): ByteArray? = try {
        val k = key(id, false) ?: return null
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE, k, GCMParameterSpec(TAG_BITS, sealed, 0, IV_BYTES))
        cipher.doFinal(sealed, IV_BYTES, sealed.size - IV_BYTES)
    } catch (e: Exception) {
        android.util.Log.w("Vector", "DeviceKey.open: $e")
        null
    }

    @JvmStatic
    fun forget(id: String) {
        try {
            KeyStore.getInstance(KEYSTORE).apply { load(null) }.deleteEntry(alias(id))
        } catch (_: Exception) {
        }
    }
}
