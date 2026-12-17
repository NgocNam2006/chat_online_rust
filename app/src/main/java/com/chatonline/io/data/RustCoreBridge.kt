package com.chatonline.io.data

/**
 * JNI Bridge connecting Jetpack Compose Android app (com.chatonline.io)
 * to Native Rust Core (`libchat_online_rust.so` — arm64-v8a & armeabi-v7a) v3.4-rust.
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

    private external fun nativeSha256Hex(input: String): String
    private external fun nativeGenerateOtp(seedMs: Long): String
    private external fun nativeGenerateTotpSecret(seedMs: Long): String
    private external fun nativeValidateRegister(username: String, displayName: String, email: String, password: String, requireEmail: Boolean): String
    private external fun nativePlanCoinTransfer(senderId: String, senderName: String, senderBalance: Double, targetId: String, targetName: String, amount: Double, note: String, nowMs: Long): String
    private external fun nativeGetMembershipPlans(): String
    private external fun nativePlanMembershipPurchase(userId: String, username: String, currentTier: String, targetTier: String, durationMonths: Int, currentBalance: Double, nowMs: Long): String
    private external fun nativeFormatMembershipExpiry(tier: String, expiresAtMs: Long, nowMs: Long): String
    private external fun nativePlanMembershipCancel(userId: String, username: String, currentTier: String, nowMs: Long): String
    private external fun nativeDoDenRoundState(nowMs: Long): String
    private external fun nativeDoDenSettleBet(betSide: String, betAmount: Double, d1: Int, d2: Int, d3: Int, playerName: String): String
    private external fun nativeTienLenDealHands(numPlayers: Int, seedMs: Long): String
    private external fun nativeTienLenCalcPayouts(betAmount: Double, numPlayers: Int): String
    private external fun nativeMakePrivateChatId(uidA: String, uidB: String): String
    private external fun nativeCheckAccessPolicy(role: String, isBanned: Boolean, maint: Boolean, maintMsg: String): String
    private external fun nativeBuildVietQrUrl(bankBin: String, accountNo: String, accountName: String, amount: Long, addInfo: String): String
    private external fun nativeFormatCoin(amount: Long): String
    private external fun nativeSolarToLunar(dd: Int, mm: Int, yy: Int): String
    private external fun nativeCheckGithubUpdate(repo: String, currentVersion: String, platform: String): String
    private external fun nativeFirestoreGetDoc(projectId: String, apiKey: String, docPath: String): String

    fun engineVersion(): String =
        if (loaded) runCatching { nativeEngineVersion() }.getOrDefault("v3.5.3-rust") else "v3.5.3-rust"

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

    fun sha256Hex(input: String): String? =
        if (loaded) runCatching { nativeSha256Hex(input) }.getOrNull()?.takeIf { it.length == 64 } else null

    fun generateOtp(seedMs: Long = System.currentTimeMillis()): String? =
        if (loaded) runCatching { nativeGenerateOtp(seedMs) }.getOrNull() else null

    fun generateTotpSecret(seedMs: Long = System.currentTimeMillis()): String? =
        if (loaded) runCatching { nativeGenerateTotpSecret(seedMs) }.getOrNull() else null

    fun validateRegisterJson(username: String, displayName: String, email: String, password: String, requireEmail: Boolean = true): String? =
        if (loaded) runCatching { nativeValidateRegister(username, displayName, email, password, requireEmail) }.getOrNull() else null

    fun planCoinTransferJson(senderId: String, senderName: String, senderBalance: Double, targetId: String, targetName: String, amount: Double, note: String, nowMs: Long = System.currentTimeMillis()): String? =
        if (loaded) runCatching { nativePlanCoinTransfer(senderId, senderName, senderBalance, targetId, targetName, amount, note, nowMs) }.getOrNull() else null

    fun dodenRoundStateJson(nowMs: Long = System.currentTimeMillis()): String? =
        if (loaded) runCatching { nativeDoDenRoundState(nowMs) }.getOrNull() else null

    fun dodenSettleBetJson(betSide: String, betAmount: Double, d1: Int, d2: Int, d3: Int, playerName: String): String? =
        if (loaded) runCatching { nativeDoDenSettleBet(betSide, betAmount, d1, d2, d3, playerName) }.getOrNull() else null

    fun tienLenDealHandsJson(numPlayers: Int, seedMs: Long = System.currentTimeMillis()): String? =
        if (loaded) runCatching { nativeTienLenDealHands(numPlayers, seedMs) }.getOrNull() else null

    fun tienLenCalcPayoutsJson(betAmount: Double, numPlayers: Int): String? =
        if (loaded) runCatching { nativeTienLenCalcPayouts(betAmount, numPlayers) }.getOrNull() else null

    fun makePrivateChatId(uidA: String, uidB: String): String? =
        if (loaded) runCatching { nativeMakePrivateChatId(uidA, uidB) }.getOrNull() else null

    fun checkAccessPolicyJson(role: String, isBanned: Boolean, maint: Boolean, maintMsg: String): String? =
        if (loaded) runCatching { nativeCheckAccessPolicy(role, isBanned, maint, maintMsg) }.getOrNull() else null

    fun buildVietQrUrl(bankBin: String = "970436", accountNo: String = "1070305973", accountName: String = "HO NGOC NAM", amount: Long = 0, addInfo: String = ""): String? =
        if (loaded) runCatching { nativeBuildVietQrUrl(bankBin, accountNo, accountName, amount, addInfo) }.getOrNull() else null

    fun formatCoin(amount: Long): String? =
        if (loaded) runCatching { nativeFormatCoin(amount) }.getOrNull() else null

    fun solarToLunarJson(dd: Int, mm: Int, yy: Int): String? =
        if (loaded) runCatching { nativeSolarToLunar(dd, mm, yy) }.getOrNull() else null

    fun checkGithubUpdateJson(repo: String, currentVersion: String, platform: String = "android"): String? =
        if (loaded) runCatching { nativeCheckGithubUpdate(repo, currentVersion, platform) }.getOrNull() else null

    fun firestoreGetDocJson(projectId: String, apiKey: String, docPath: String): String? =
        if (loaded) runCatching { nativeFirestoreGetDoc(projectId, apiKey, docPath) }.getOrNull() else null

    fun getMembershipPlansJson(): String? =
        if (loaded) runCatching { nativeGetMembershipPlans() }.getOrNull() else null

    fun planMembershipPurchaseJson(
        userId: String,
        username: String,
        currentTier: String,
        targetTier: String,
        durationMonths: Int = 1,
        currentBalance: Double,
        nowMs: Long = System.currentTimeMillis()
    ): String? =
        if (loaded) runCatching {
            nativePlanMembershipPurchase(userId, username, currentTier, targetTier, durationMonths, currentBalance, nowMs)
        }.getOrNull() else null

    fun formatMembershipExpiryJson(
        tier: String,
        expiresAtMs: Long,
        nowMs: Long = System.currentTimeMillis()
    ): String? =
        if (loaded) runCatching {
            nativeFormatMembershipExpiry(tier, expiresAtMs, nowMs)
        }.getOrNull() else null

    fun planMembershipCancelJson(
        userId: String,
        username: String,
        currentTier: String,
        nowMs: Long = System.currentTimeMillis()
    ): String? =
        if (loaded) runCatching {
            nativePlanMembershipCancel(userId, username, currentTier, nowMs)
        }.getOrNull() else null
}
