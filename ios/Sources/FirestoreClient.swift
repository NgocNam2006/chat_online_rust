import Foundation
import CryptoKit

struct UserSession: Codable, Equatable {
    var id: String
    var username: String
    var displayName: String
    var email: String
    var role: String
    var avatarUrl: String
    var isGuest: Bool
}

struct FsDoc: Identifiable {
    let id: String
    let fields: [String: Any]

    func str(_ key: String) -> String { fields[key] as? String ?? "" }
    func num(_ key: String) -> Int64 {
        if let i = fields[key] as? Int64 { return i }
        if let i = fields[key] as? Int { return Int64(i) }
        if let s = fields[key] as? String, let i = Int64(s) { return i }
        return 0
    }
    func flag(_ key: String) -> Bool { fields[key] as? Bool ?? false }
    func strArr(_ key: String) -> [String] { fields[key] as? [String] ?? [] }
}

final class FirestoreClient {
    static let shared = FirestoreClient()
    private let projectId = "chat-online-rust-747"
    private var apiKey: String {
        (Bundle.main.object(forInfoDictionaryKey: "FIREBASE_API_KEY") as? String ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
    }
    private var baseUrl: String {
        "https://firestore.googleapis.com/v1/projects/\(projectId)/databases/(default)/documents"
    }

    static func sha256(_ text: String) -> String {
        let digest = SHA256.hash(data: Data(text.utf8))
        return digest.map { String(format: "%02x", $0) }.joined()
    }

    static func nowMs() -> Int64 { Int64(Date().timeIntervalSince1970 * 1000) }

    static func formatCoin(_ amount: Int64) -> String {
        let f = NumberFormatter()
        f.numberStyle = .decimal
        f.groupingSeparator = "."
        return "\(f.string(from: NSNumber(value: amount)) ?? "\(amount)") Coin"
    }

    private func toFsValue(_ val: Any) -> [String: Any] {
        switch val {
        case let s as String: return ["stringValue": s]
        case let b as Bool: return ["booleanValue": b]
        case let i as Int64: return ["integerValue": String(i)]
        case let i as Int: return ["integerValue": String(i)]
        case let d as Double: return ["doubleValue": d]
        case let arr as [Any]: return ["arrayValue": ["values": arr.map { toFsValue($0) }]]
        case let dict as [String: Any]:
            var m: [String: Any] = [:]
            for (k, v) in dict { m[k] = toFsValue(v) }
            return ["mapValue": ["fields": m]]
        default: return ["nullValue": NSNull()]
        }
    }

    private func fromFsValue(_ raw: Any) -> Any {
        guard let dict = raw as? [String: Any] else { return "" }
        if let s = dict["stringValue"] as? String { return s }
        if let iStr = dict["integerValue"] as? String, let i = Int64(iStr) { return i }
        if let d = dict["doubleValue"] as? Double { return d }
        if let b = dict["booleanValue"] as? Bool { return b }
        if let arr = dict["arrayValue"] as? [String: Any], let vals = arr["values"] as? [Any] {
            return vals.map { fromFsValue($0) }
        }
        if let map = dict["mapValue"] as? [String: Any], let f = map["fields"] as? [String: Any] {
            var out: [String: Any] = [:]
            for (k, v) in f { out[k] = fromFsValue(v) }
            return out
        }
        return ""
    }

    private func parseDoc(_ raw: [String: Any]) -> FsDoc? {
        guard let name = raw["name"] as? String else { return nil }
        let id = name.components(separatedBy: "/").last ?? UUID().uuidString
        var out: [String: Any] = [:]
        if let fields = raw["fields"] as? [String: Any] {
            for (k, v) in fields { out[k] = fromFsValue(v) }
        }
        return FsDoc(id: id, fields: out)
    }

    func getDoc(_ path: String) async -> FsDoc? {
        guard let url = URL(string: "\(baseUrl)/\(path)?key=\(apiKey)") else { return nil }
        guard let (data, resp) = try? await URLSession.shared.data(from: url),
              (resp as? HTTPURLResponse)?.statusCode == 200,
              let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else { return nil }
        return parseDoc(json)
    }

    func setDoc(_ path: String, fields: [String: Any]) async throws {
        guard let url = URL(string: "\(baseUrl)/\(path)?key=\(apiKey)") else { return }
        var req = URLRequest(url: url)
        req.httpMethod = "PATCH"
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        var fsFields: [String: Any] = [:]
        for (k, v) in fields { fsFields[k] = toFsValue(v) }
        req.httpBody = try JSONSerialization.data(withJSONObject: ["fields": fsFields])
        let (data, resp) = try await URLSession.shared.data(for: req)
        if let http = resp as? HTTPURLResponse, !(200...299).contains(http.statusCode) {
            let txt = String(data: data, encoding: .utf8) ?? "Firestore error"
            throw NSError(domain: "Firestore", code: http.statusCode, userInfo: [NSLocalizedDescriptionKey: txt])
        }
    }

    func patchDoc(_ path: String, fields: [String: Any]) async throws {
        let masks = fields.keys.map { "updateMask.fieldPaths=\($0)" }.joined(separator: "&")
        guard let url = URL(string: "\(baseUrl)/\(path)?key=\(apiKey)&\(masks)") else { return }
        var req = URLRequest(url: url)
        req.httpMethod = "PATCH"
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        var fsFields: [String: Any] = [:]
        for (k, v) in fields { fsFields[k] = toFsValue(v) }
        req.httpBody = try JSONSerialization.data(withJSONObject: ["fields": fsFields])
        let (data, resp) = try await URLSession.shared.data(for: req)
        if let http = resp as? HTTPURLResponse, !(200...299).contains(http.statusCode) {
            let txt = String(data: data, encoding: .utf8) ?? "Firestore patch error"
            throw NSError(domain: "Firestore", code: http.statusCode, userInfo: [NSLocalizedDescriptionKey: txt])
        }
    }

    func listDocs(_ collection: String, limit: Int = 30) async -> [FsDoc] {
        guard let url = URL(string: "\(baseUrl)/\(collection)?pageSize=\(limit)&key=\(apiKey)") else { return [] }
        guard let (data, resp) = try? await URLSession.shared.data(from: url),
              (resp as? HTTPURLResponse)?.statusCode == 200,
              let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let docs = json["documents"] as? [[String: Any]] else { return [] }
        return docs.compactMap { parseDoc($0) }
            .sorted { max($0.num("timestamp"), $0.num("createdAt")) > max($1.num("timestamp"), $1.num("createdAt")) }
    }

    func queryEq(_ collection: String, field: String, value: Any) async -> [FsDoc] {
        guard let url = URL(string: "https://firestore.googleapis.com/v1/projects/\(projectId)/databases/(default)/documents:runQuery?key=\(apiKey)") else { return [] }
        var req = URLRequest(url: url)
        req.httpMethod = "POST"
        req.setValue("application/json", forHTTPHeaderField: "Content-Type")
        let body: [String: Any] = [
            "structuredQuery": [
                "from": [["collectionId": collection]],
                "where": [
                    "fieldFilter": [
                        "field": ["fieldPath": field],
                        "op": "EQUAL",
                        "value": toFsValue(value)
                    ]
                ],
                "limit": 30
            ]
        ]
        req.httpBody = try? JSONSerialization.data(withJSONObject: body)
        guard let (data, resp) = try? await URLSession.shared.data(for: req),
              (resp as? HTTPURLResponse)?.statusCode == 200,
              let rows = try? JSONSerialization.jsonObject(with: data) as? [[String: Any]] else { return [] }
        return rows.compactMap { row -> FsDoc? in
            guard let doc = row["document"] as? [String: Any] else { return nil }
            return parseDoc(doc)
        }
    }
}

@MainActor
final class AppState: ObservableObject {
    @Published var user: UserSession?
    @Published var isDark: Bool
    @Published var selectedTab: String = "feed"
    @Published var balanceCoin: Int64 = 0
    @Published var debtCoin: Int64 = 0
    @Published var toastMessage: String?

    private let sessionKey = "chat_online_rust_ios_session"
    private let themeKey = "chat_online_rust_ios_dark"

    init() {
        self.isDark = UserDefaults.standard.bool(forKey: "chat_online_rust_ios_dark")
        if let data = UserDefaults.standard.data(forKey: "chat_online_rust_ios_session"),
           let saved = try? JSONDecoder().decode(UserSession.self, from: data) {
            self.user = saved
        }
    }

    func setSession(_ s: UserSession?) {
        self.user = s
        if let s = s, let data = try? JSONEncoder().encode(s) {
            UserDefaults.standard.set(data, forKey: sessionKey)
        } else {
            UserDefaults.standard.removeObject(forKey: sessionKey)
        }
        Task { await refreshWallet() }
    }

    func toggleTheme() {
        isDark.toggle()
        UserDefaults.standard.set(isDark, forKey: themeKey)
    }

    func toast(_ msg: String) {
        toastMessage = msg
        Task {
            try? await Task.sleep(nanoseconds: 3_000_000_000)
            if toastMessage == msg { toastMessage = nil }
        }
    }

    func refreshWallet() async {
        guard let u = user, !u.isGuest else { balanceCoin = 0; debtCoin = 0; return }
        if let w = await FirestoreClient.shared.getDoc("user_wallets/\(u.id)") {
            balanceCoin = w.num("balanceVnd")
            debtCoin = w.num("debtVnd")
        } else {
            try? await FirestoreClient.shared.setDoc("user_wallets/\(u.id)", fields: [
                "userId": u.id, "balanceVnd": Int64(100000), "debtVnd": Int64(0),
                "debtMonthsTotal": Int64(0), "debtMonthsRemaining": Int64(0),
                "debtMonthlyDueVnd": Int64(0), "debtInterestRatePercent": Int64(0),
                "badDebtFlag": false, "updatedAt": FirestoreClient.nowMs()
            ])
            balanceCoin = 100000
            debtCoin = 0
        }
    }

    func adjustBalance(delta: Int64, type: String, title: String, note: String) async throws {
        guard let u = user, !u.isGuest else {
            throw NSError(domain: "Wallet", code: 1, userInfo: [NSLocalizedDescriptionKey: "Tài khoản Khách không thể giao dịch Coin!"])
        }
        await refreshWallet()
        let next = balanceCoin + delta
        if next < 0 {
            throw NSError(domain: "Wallet", code: 2, userInfo: [NSLocalizedDescriptionKey: "Số dư không đủ!"])
        }
        let now = FirestoreClient.nowMs()
        try await FirestoreClient.shared.patchDoc("user_wallets/\(u.id)", fields: ["balanceVnd": next, "updatedAt": now])
        try? await FirestoreClient.shared.setDoc("wallet_transactions/tx_\(now)_\(Int.random(in: 1000...9999))", fields: [
            "userId": u.id, "type": type, "amountVnd": delta, "balanceAfterVnd": next,
            "debtAfterVnd": debtCoin, "title": title, "note": note,
            "actorName": u.displayName, "timestamp": now
        ])
        balanceCoin = next
    }
}
