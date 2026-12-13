import Foundation

enum RustBridge {
    static func engineVersion() -> String {
        guard let ptr = rust_engine_version() else { return "v3.1-rust" }
        defer { rust_free_string(ptr) }
        return String(cString: ptr)
    }

    static func verifyTotp(secret: String, code: String) -> Bool {
        secret.withCString { sPtr in
            code.withCString { cPtr in
                rust_verify_totp(sPtr, cPtr)
            }
        }
    }

    static func sendOtpEmail(to: String, code: String, purpose: String, recipientName: String = "") -> Result<Void, Error> {
        let errStr: String = to.withCString { toPtr in
            code.withCString { cPtr in
                purpose.withCString { pPtr in
                    recipientName.withCString { rPtr in
                        guard let resPtr = rust_send_otp_email(toPtr, cPtr, pPtr, rPtr) else { return "" }
                        defer { rust_free_string(resPtr) }
                        return String(cString: resPtr)
                    }
                }
            }
        }
        if errStr.isEmpty {
            return .success(())
        }
        return .failure(NSError(domain: "RustSMTP", code: 1, userInfo: [NSLocalizedDescriptionKey: errStr]))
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
}
