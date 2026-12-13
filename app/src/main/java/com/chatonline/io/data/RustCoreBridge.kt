package com.chatonline.io.data

/**
 * JNI Bridge connecting Jetpack Compose Android app (com.chatonline.io)
 * to Native Rust Core (`libchat_online_rust.so` — arm64-v8a & armeabi-v7a).
 */
object RustCoreBridge {
    private val loaded: Boolean = try {
        System.loadLibrary("chat_online_rust")
        true
    } catch (_: Throwable) {
        false
    }

    private external fun nativeEngineVersion(): String
    private external fun nativeVerifyTotp(secret: String, code: String): Boolean
    private external fun nativeCanBeat(playCards: IntArray, tableCards: IntArray): Boolean
    private external fun nativeChooseBotMove(hand: IntArray, tableCards: IntArray): IntArray
    private external fun nativeSendOtpEmail(toEmail: String, code: String, purpose: String, recipientName: String): String

    fun engineVersion(): String =
        if (loaded) runCatching { nativeEngineVersion() }.getOrDefault("v3.1-rust") else "v3.1-rust"

    fun verifyTotp(secret: String, code: String): Boolean? =
        if (loaded) runCatching { nativeVerifyTotp(secret, code) }.getOrNull() else null

    fun canBeat(playCards: List<Int>, tableCards: List<Int>): Boolean? =
        if (loaded) runCatching { nativeCanBeat(playCards.toIntArray(), tableCards.toIntArray()) }.getOrNull() else null

    fun chooseBotMove(hand: List<Int>, tableCards: List<Int>): List<Int>? =
        if (loaded) runCatching { nativeChooseBotMove(hand.toIntArray(), tableCards.toIntArray()).toList() }.getOrNull() else null

    fun sendOtpEmail(toEmail: String, code: String, purpose: String, recipientName: String = ""): Result<Unit>? {
        if (!loaded) return null
        return runCatching {
            val err = nativeSendOtpEmail(toEmail, code, purpose, recipientName)
            if (err.isBlank()) Result.success(Unit) else Result.failure(Exception(err))
        }.getOrNull()
    }
}
