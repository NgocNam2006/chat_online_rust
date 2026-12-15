import Foundation

enum RustBridge {
    private static func takeString(_ ptr: UnsafeMutablePointer<CChar>?, fallback: String = "") -> String {
        guard let ptr = ptr else { return fallback }
        defer { rust_free_string(ptr) }
        return String(cString: ptr)
    }

    static func engineVersion() -> String {
        takeString(rust_engine_version(), fallback: "v3.5.2-rust")
    }

    static func getMembershipPlansJson() -> String {
        takeString(rust_get_membership_plans(), fallback: "[]")
    }

    static func planMembershipPurchaseJson(
        userId: String,
        username: String,
        currentTier: String,
        targetTier: String,
        durationMonths: Int32 = 1,
        currentBalance: Double,
        nowMs: Int64 = Int64(Date().timeIntervalSince1970 * 1000)
    ) -> String {
        userId.withCString { uidPtr in
            username.withCString { uPtr in
                currentTier.withCString { cPtr in
                    targetTier.withCString { tPtr in
                        takeString(rust_plan_membership_purchase(uidPtr, uPtr, cPtr, tPtr, durationMonths, currentBalance, nowMs))
                    }
                }
            }
        }
    }

    static func sha256(_ input: String) -> String {
        input.withCString { takeString(rust_sha256_hex($0)) }
    }

    static func verifyTotp(secret: String, code: String) -> Bool {
        secret.withCString { sPtr in
            code.withCString { cPtr in rust_verify_totp(sPtr, cPtr) }
        }
    }

    static func generateOtp(seedMs: Int64 = Int64(Date().timeIntervalSince1970 * 1000)) -> String {
        takeString(rust_generate_otp(seedMs), fallback: "000000")
    }

    static func generateTotpSecret(seedMs: Int64 = Int64(Date().timeIntervalSince1970 * 1000)) -> String {
        takeString(rust_generate_totp_secret(seedMs), fallback: "JBSWY3DPEHPK3PXP")
    }

    static func sendOtpEmail(to: String, code: String, purpose: String, recipientName: String = "") -> Result<Void, Error> {
        let errStr: String = to.withCString { toPtr in
            code.withCString { cPtr in
                purpose.withCString { pPtr in
                    recipientName.withCString { rPtr in
                        takeString(rust_send_otp_email(toPtr, cPtr, pPtr, rPtr))
                    }
                }
            }
        }
        return errStr.isEmpty ? .success(()) : .failure(NSError(domain: "RustSMTP", code: 1, userInfo: [NSLocalizedDescriptionKey: errStr]))
    }

    static func makePrivateChatId(_ a: String, _ b: String) -> String {
        a.withCString { aPtr in
            b.withCString { bPtr in takeString(rust_make_private_chat_id(aPtr, bPtr)) }
        }
    }

    static func buildVietQrUrl(bankBin: String = "970436", accountNo: String = "1070305973", accountName: String = "HO NGOC NAM", amount: Int64 = 0, addInfo: String = "") -> String {
        bankBin.withCString { binPtr in
            accountNo.withCString { accPtr in
                accountName.withCString { namePtr in
                    addInfo.withCString { infoPtr in
                        takeString(rust_build_vietqr_url(binPtr, accPtr, namePtr, amount, infoPtr))
                    }
                }
            }
        }
    }

    static func formatCoin(_ amount: Int64) -> String {
        takeString(rust_format_coin(amount), fallback: "\(amount) Coin")
    }

    static func checkGithubUpdateJson(repo: String, currentVersion: String, platform: String = "ios") -> String {
        repo.withCString { rPtr in
            currentVersion.withCString { cPtr in
                platform.withCString { pPtr in
                    takeString(rust_check_github_update(rPtr, cPtr, pPtr))
                }
            }
        }
    }

    static func dodenSettleBetJson(side: String, amount: Double, d1: Int32, d2: Int32, d3: Int32, playerName: String) -> String {
        side.withCString { sPtr in
            playerName.withCString { pPtr in
                takeString(rust_doden_settle_bet(sPtr, amount, d1, d2, d3, pPtr))
            }
        }
    }

    static func tienLenCanBeat(play: [Int32], table: [Int32]) -> Bool {
        play.withUnsafeBufferPointer { pBuf in
            table.withUnsafeBufferPointer { tBuf in
                rust_tienlen_can_beat(pBuf.baseAddress, pBuf.count, tBuf.baseAddress, tBuf.count)
            }
        }
    }

    static func tienLenChooseBotMove(hand: [Int32], table: [Int32]) -> [Int32] {
        var out = [Int32](repeating: 0, count: 13)
        let count = hand.withUnsafeBufferPointer { hBuf in
            table.withUnsafeBufferPointer { tBuf in
                out.withUnsafeMutableBufferPointer { oBuf in
                    rust_tienlen_choose_bot_move(hBuf.baseAddress, hBuf.count, tBuf.baseAddress, tBuf.count, oBuf.baseAddress, oBuf.count)
                }
            }
        }
        return Array(out.prefix(count))
    }

    static func tienLenCalcPayoutsJson(betAmount: Double, numPlayers: Int32) -> String {
        takeString(rust_tienlen_calc_payouts(betAmount, numPlayers))
    }

    static func formatMembershipExpiry(tier: String, expiresAtMs: Int64, nowMs: Int64 = Int64(Date().timeIntervalSince1970 * 1000)) -> (String, Bool) {
        let raw = tier.withCString { tPtr in
            takeString(rust_format_membership_expiry(tPtr, expiresAtMs, nowMs))
        }
        if let data = raw.data(using: .utf8),
           let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any] {
            let text = (obj["remainingText"] as? String) ?? (tier.uppercased() == "FREE" ? "Vĩnh viễn (Gói FREE)" : "Không giới hạn")
            let expired = (obj["isExpired"] as? Bool) ?? false
            return (text, expired)
        }
        return (tier.uppercased() == "FREE" ? "Vĩnh viễn (Gói FREE)" : "Không giới hạn", false)
    }

    static func planMembershipCancelJson(userId: String, username: String, currentTier: String, nowMs: Int64) -> String {
        userId.withCString { uidPtr in
            username.withCString { unamePtr in
                currentTier.withCString { ctPtr in
                    takeString(rust_plan_membership_cancel(uidPtr, unamePtr, ctPtr, nowMs))
                }
            }
        }
    }
}
