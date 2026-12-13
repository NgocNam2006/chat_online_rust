import Foundation
import SwiftUI
import CryptoKit
import FirebaseCore
import FirebaseFirestore

// MARK: - Domain Models

struct AppUser: Identifiable, Codable, Equatable {
    var id: String
    var username: String
    var displayName: String
    var email: String
    var avatarUrl: String
    var role: String
    var isVerified: Bool
    var isBanned: Bool
    var friends: [String]
    var friendRequests: [String]
    var twoFactorEnabled: Bool
    var twoFactorSecret: String
    var bio: String
}

struct SocialPost: Identifiable {
    var id: String
    var authorId: String
    var authorName: String
    var authorAvatar: String
    var authorVerified: Bool
    var content: String
    var imageUrl: String
    var category: String
    var likes: [String]
    var commentCount: Int
    var createdAt: Date
}

struct StoryItem: Identifiable {
    var id: String
    var authorId: String
    var authorName: String
    var content: String
    var bgColor: String
    var createdAt: Date
}

struct ChatMessage: Identifiable {
    var id: String
    var senderId: String
    var senderName: String
    var text: String
    var createdAt: Date
}

struct WalletTransaction: Identifiable {
    var id: String
    var userId: String
    var type: String
    var amount: Double
    var description: String
    var createdAt: Date
}

struct CommunityGroup: Identifiable {
    var id: String
    var name: String
    var description: String
    var category: String
    var members: [String]
    var createdBy: String
}

struct FanpageItem: Identifiable {
    var id: String
    var name: String
    var category: String
    var description: String
    var followers: [String]
    var ownerId: String
}

struct TienLenRoom: Identifiable {
    var id: String
    var name: String
    var hostId: String
    var hostName: String
    var maxPlayers: Int
    var betAmount: Double
    var botCount: Int
    var players: [String]
    var status: String
}

struct UpdateInfo {
    var latestVersion: String
    var downloadUrl: String
    var notes: String
    var hasUpdate: Bool
}

// MARK: - Native Firebase Firestore Store

final class FirebaseStore: ObservableObject {
    static let currentVersion = "v3.3-rust"
    static let githubRepo = "NgocNam2006/chat_online_rust"
    static let donateBankId = "VCB"
    static let donateAccountNo = "1029140846"
    static let donateAccountName = "NGUYEN NGOC NAM"

    @Published var currentUser: AppUser? = nil
    @Published var allUsers: [AppUser] = []
    @Published var posts: [SocialPost] = []
    @Published var stories: [StoryItem] = []
    @Published var globalMessages: [ChatMessage] = []
    @Published var privateMessages: [ChatMessage] = []
    @Published var walletBalance: Double = 0
    @Published var transactions: [WalletTransaction] = []
    @Published var groups: [CommunityGroup] = []
    @Published var fanpages: [FanpageItem] = []
    @Published var dodenChat: [ChatMessage] = []
    @Published var dodenAnnouncements: [String] = []
    @Published var tienLenRooms: [TienLenRoom] = []
    @Published var systemAnnouncement: String = ""
    @Published var dismissedAnnouncement: String = ""
    @Published var savedPostIds: Set<String> = []

    @Published var isDarkMode: Bool = false
    @Published var isLoading: Bool = false
    @Published var statusMessage: String? = nil
    @Published var errorMessage: String? = nil
    @Published var updateInfo: UpdateInfo? = nil

    private var db: Firestore?
    private var listeners: [ListenerRegistration] = []
    private var privateChatListener: ListenerRegistration?
    private let sessionKey = "chat_online_rust_saved_user_v33"
    private let themeKey = "chat_online_rust_dark_mode_v33"
    private let savedPostsKey = "chat_online_rust_saved_posts_v33"

    init() {
        isDarkMode = UserDefaults.standard.bool(forKey: themeKey)
        if let saved = UserDefaults.standard.array(forKey: savedPostsKey) as? [String] {
            savedPostIds = Set(saved)
        }
        configureFirebase()
        restoreSession()
        startSystemListeners()
    }

    deinit {
        stopListeners()
    }

    private func configureFirebase() {
        if FirebaseApp.app() == nil {
            if Bundle.main.path(forResource: "GoogleService-Info", ofType: "plist") != nil {
                FirebaseApp.configure()
            }
        }
        if FirebaseApp.app() != nil {
            db = Firestore.firestore()
        }
    }

    func toggleTheme() {
        isDarkMode.toggle()
        UserDefaults.standard.set(isDarkMode, forKey: themeKey)
    }

    func toggleSavePost(_ postId: String) {
        if savedPostIds.contains(postId) {
            savedPostIds.remove(postId)
        } else {
            savedPostIds.insert(postId)
        }
        UserDefaults.standard.set(Array(savedPostIds), forKey: savedPostsKey)
    }

    // MARK: - Persistent Session

    private func saveSession(_ user: AppUser) {
        if let data = try? JSONEncoder().encode(user) {
            UserDefaults.standard.set(data, forKey: sessionKey)
        }
    }

    private func restoreSession() {
        guard let data = UserDefaults.standard.data(forKey: sessionKey),
              let user = try? JSONDecoder().decode(AppUser.self, from: data) else { return }
        self.currentUser = user
        startUserListeners(uid: user.id)
    }

    func logout() {
        UserDefaults.standard.removeObject(forKey: sessionKey)
        stopUserListeners()
        currentUser = nil
        walletBalance = 0
        transactions = []
    }

    // MARK: - Crypto

    static func sha256(_ input: String) -> String {
        let digest = SHA256.hash(data: Data(input.utf8))
        return digest.map { String(format: "%02x", $0) }.joined()
    }

    // MARK: - Auth

    func login(username: String, password: String, totpCode: String = "", completion: @escaping (Bool, String) -> Void) {
        guard let db = db else {
            completion(false, "Firebase chưa được cấu hình.")
            return
        }
        let cleanUser = username.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !cleanUser.isEmpty, !password.isEmpty else {
            completion(false, "Vui lòng nhập đầy đủ tên đăng nhập và mật khẩu.")
            return
        }
        isLoading = true
        db.collection("users")
            .whereField("username", isEqualTo: cleanUser)
            .limit(to: 1)
            .getDocuments { [weak self] snap, err in
                DispatchQueue.main.async {
                    guard let self = self else { return }
                    self.isLoading = false
                    if let err = err {
                        completion(false, "Lỗi kết nối: \(err.localizedDescription)")
                        return
                    }
                    guard let doc = snap?.documents.first else {
                        completion(false, "Tài khoản không tồn tại.")
                        return
                    }
                    let d = doc.data()
                    let storedHash = d["passwordHash"] as? String ?? (d["password"] as? String ?? "")
                    let inputHash = Self.sha256(password)
                    if storedHash != inputHash && storedHash != password {
                        completion(false, "Mật khẩu không chính xác.")
                        return
                    }
                    let user = Self.parseUser(id: doc.documentID, data: d)
                    if user.isBanned {
                        completion(false, "Tài khoản của bạn đã bị khóa bởi quản trị viên.")
                        return
                    }
                    if user.twoFactorEnabled && !user.twoFactorSecret.isEmpty {
                        if totpCode.isEmpty {
                            completion(false, "REQUIRE_2FA")
                            return
                        }
                        if !RustBridge.verifyTotp(secret: user.twoFactorSecret, code: totpCode) {
                            completion(false, "Mã 2FA không hợp lệ.")
                            return
                        }
                    }
                    self.currentUser = user
                    self.saveSession(user)
                    self.startUserListeners(uid: user.id)
                    completion(true, "Đăng nhập thành công!")
                }
            }
    }

    func register(username: String, displayName: String, email: String, password: String, completion: @escaping (Bool, String) -> Void) {
        guard let db = db else {
            completion(false, "Firebase chưa được cấu hình.")
            return
        }
        let cleanUser = username.trimmingCharacters(in: .whitespacesAndNewlines)
        let cleanName = displayName.trimmingCharacters(in: .whitespacesAndNewlines)
        let cleanEmail = email.trimmingCharacters(in: .whitespacesAndNewlines)
        guard cleanUser.count >= 3, password.count >= 6 else {
            completion(false, "Tên đăng nhập ≥ 3 ký tự và mật khẩu ≥ 6 ký tự.")
            return
        }
        isLoading = true
        db.collection("users").whereField("username", isEqualTo: cleanUser).limit(to: 1).getDocuments { [weak self] snap, err in
            DispatchQueue.main.async {
                guard let self = self else { return }
                if let err = err {
                    self.isLoading = false
                    completion(false, err.localizedDescription)
                    return
                }
                if let docs = snap?.documents, !docs.isEmpty {
                    self.isLoading = false
                    completion(false, "Tên đăng nhập đã tồn tại.")
                    return
                }
                let uid = UUID().uuidString.replacingOccurrences(of: "-", with: "").lowercased()
                let userData: [String: Any] = [
                    "username": cleanUser,
                    "displayName": cleanName.isEmpty ? cleanUser : cleanName,
                    "email": cleanEmail,
                    "passwordHash": Self.sha256(password),
                    "avatarUrl": "",
                    "role": "user",
                    "isVerified": false,
                    "isBanned": false,
                    "friends": [String](),
                    "friendRequests": [String](),
                    "twoFactorEnabled": false,
                    "twoFactorSecret": "",
                    "bio": "",
                    "createdAt": FieldValue.serverTimestamp()
                ]
                db.collection("users").document(uid).setData(userData) { err in
                    DispatchQueue.main.async {
                        self.isLoading = false
                        if let err = err {
                            completion(false, err.localizedDescription)
                            return
                        }
                        db.collection("user_wallets").document(uid).setData([
                            "balance": 100000.0,
                            "updatedAt": FieldValue.serverTimestamp()
                        ], merge: true)
                        let user = Self.parseUser(id: uid, data: userData)
                        self.currentUser = user
                        self.saveSession(user)
                        self.startUserListeners(uid: uid)
                        completion(true, "Đăng ký thành công! Tặng 100,000 Coin khởi đầu.")
                    }
                }
            }
        }
    }

    // MARK: - Real-time Firestore Snapshot Listeners

    private func startSystemListeners() {
        guard let db = db else { return }

        // System announcement
        let sysListener = db.collection("system").document("config").addSnapshotListener { [weak self] snap, _ in
            guard let self = self, let data = snap?.data() else { return }
            let msg = (data["announcement"] as? String) ?? (data["globalAnnouncement"] as? String) ?? ""
            DispatchQueue.main.async {
                if msg != self.systemAnnouncement {
                    self.systemAnnouncement = msg
                }
            }
        }
        listeners.append(sysListener)

        // Social posts
        let postsListener = db.collection("social_posts")
            .order(by: "createdAt", descending: true)
            .limit(to: 50)
            .addSnapshotListener { [weak self] snap, _ in
                guard let docs = snap?.documents else { return }
                let items = docs.map { doc -> SocialPost in
                    let d = doc.data()
                    return SocialPost(
                        id: doc.documentID,
                        authorId: d["authorId"] as? String ?? "",
                        authorName: d["authorName"] as? String ?? "Người dùng",
                        authorAvatar: d["authorAvatar"] as? String ?? "",
                        authorVerified: d["authorVerified"] as? Bool ?? false,
                        content: d["content"] as? String ?? "",
                        imageUrl: d["imageUrl"] as? String ?? "",
                        category: d["category"] as? String ?? "all",
                        likes: d["likes"] as? [String] ?? [],
                        commentCount: d["commentCount"] as? Int ?? 0,
                        createdAt: (d["createdAt"] as? Timestamp)?.dateValue() ?? Date()
                    )
                }
                DispatchQueue.main.async { self?.posts = items }
            }
        listeners.append(postsListener)

        // Stories
        let storiesListener = db.collection("stories")
            .order(by: "createdAt", descending: true)
            .limit(to: 20)
            .addSnapshotListener { [weak self] snap, _ in
                guard let docs = snap?.documents else { return }
                let items = docs.map { doc -> StoryItem in
                    let d = doc.data()
                    return StoryItem(
                        id: doc.documentID,
                        authorId: d["authorId"] as? String ?? "",
                        authorName: d["authorName"] as? String ?? "User",
                        content: d["content"] as? String ?? "",
                        bgColor: d["bgColor"] as? String ?? "#1877F2",
                        createdAt: (d["createdAt"] as? Timestamp)?.dateValue() ?? Date()
                    )
                }
                DispatchQueue.main.async { self?.stories = items }
            }
        listeners.append(storiesListener)

        // Global chat
        let chatListener = db.collection("global_chat")
            .order(by: "createdAt", descending: false)
            .limit(toLast: 80)
            .addSnapshotListener { [weak self] snap, _ in
                guard let docs = snap?.documents else { return }
                let items = docs.map { doc -> ChatMessage in
                    let d = doc.data()
                    return ChatMessage(
                        id: doc.documentID,
                        senderId: d["senderId"] as? String ?? "",
                        senderName: d["senderName"] as? String ?? "User",
                        text: d["text"] as? String ?? "",
                        createdAt: (d["createdAt"] as? Timestamp)?.dateValue() ?? Date()
                    )
                }
                DispatchQueue.main.async { self?.globalMessages = items }
            }
        listeners.append(chatListener)

        // Users directory
        let usersListener = db.collection("users").limit(to: 100).addSnapshotListener { [weak self] snap, _ in
            guard let docs = snap?.documents else { return }
            let list = docs.map { Self.parseUser(id: $0.documentID, data: $0.data()) }
            DispatchQueue.main.async {
                self?.allUsers = list
                if let curId = self?.currentUser?.id, let refreshed = list.first(where: { $0.id == curId }) {
                    self?.currentUser = refreshed
                    self?.saveSession(refreshed)
                }
            }
        }
        listeners.append(usersListener)

        // Community groups
        let groupsListener = db.collection("community_groups").limit(to: 50).addSnapshotListener { [weak self] snap, _ in
            guard let docs = snap?.documents else { return }
            let list = docs.map { doc -> CommunityGroup in
                let d = doc.data()
                return CommunityGroup(
                    id: doc.documentID,
                    name: d["name"] as? String ?? "Hội nhóm",
                    description: d["description"] as? String ?? "",
                    category: d["category"] as? String ?? "Cộng đồng",
                    members: d["members"] as? [String] ?? [],
                    createdBy: d["createdBy"] as? String ?? ""
                )
            }
            DispatchQueue.main.async { self?.groups = list }
        }
        listeners.append(groupsListener)

        // Fanpages
        let pagesListener = db.collection("fanpages").limit(to: 50).addSnapshotListener { [weak self] snap, _ in
            guard let docs = snap?.documents else { return }
            let list = docs.map { doc -> FanpageItem in
                let d = doc.data()
                return FanpageItem(
                    id: doc.documentID,
                    name: d["name"] as? String ?? "Fanpage",
                    category: d["category"] as? String ?? "Giải trí",
                    description: d["description"] as? String ?? "",
                    followers: d["followers"] as? [String] ?? [],
                    ownerId: d["ownerId"] as? String ?? ""
                )
            }
            DispatchQueue.main.async { self?.fanpages = list }
        }
        listeners.append(pagesListener)

        // Do Den Chat & Announcements
        let dodenChatL = db.collection("doden_chat")
            .order(by: "createdAt", descending: false)
            .limit(toLast: 50)
            .addSnapshotListener { [weak self] snap, _ in
                guard let docs = snap?.documents else { return }
                let items = docs.map { doc -> ChatMessage in
                    let d = doc.data()
                    return ChatMessage(
                        id: doc.documentID,
                        senderId: d["senderId"] as? String ?? "",
                        senderName: d["senderName"] as? String ?? "Người chơi",
                        text: d["text"] as? String ?? "",
                        createdAt: (d["createdAt"] as? Timestamp)?.dateValue() ?? Date()
                    )
                }
                DispatchQueue.main.async { self?.dodenChat = items }
            }
        listeners.append(dodenChatL)

        let dodenAnnL = db.collection("doden_announcements")
            .order(by: "createdAt", descending: true)
            .limit(to: 10)
            .addSnapshotListener { [weak self] snap, _ in
                guard let docs = snap?.documents else { return }
                let items = docs.compactMap { $0.data()["text"] as? String }
                DispatchQueue.main.async { self?.dodenAnnouncements = items }
            }
        listeners.append(dodenAnnL)

        // Tien Len Rooms
        let tlListener = db.collection("tienlen_rooms")
            .order(by: "createdAt", descending: true)
            .limit(to: 30)
            .addSnapshotListener { [weak self] snap, _ in
                guard let docs = snap?.documents else { return }
                let items = docs.map { doc -> TienLenRoom in
                    let d = doc.data()
                    return TienLenRoom(
                        id: doc.documentID,
                        name: d["name"] as? String ?? "Phòng Tiến Lên",
                        hostId: d["hostId"] as? String ?? "",
                        hostName: d["hostName"] as? String ?? "Host",
                        maxPlayers: d["maxPlayers"] as? Int ?? 4,
                        betAmount: d["betAmount"] as? Double ?? 10000,
                        botCount: d["botCount"] as? Int ?? 3,
                        players: d["players"] as? [String] ?? [],
                        status: d["status"] as? String ?? "waiting"
                    )
                }
                DispatchQueue.main.async { self?.tienLenRooms = items }
            }
        listeners.append(tlListener)
    }

    private var userListeners: [ListenerRegistration] = []

    private func startUserListeners(uid: String) {
        stopUserListeners()
        guard let db = db else { return }

        let walletL = db.collection("user_wallets").document(uid).addSnapshotListener { [weak self] snap, _ in
            let bal = snap?.data()?["balance"] as? Double ?? (snap?.data()?["balance"] as? Int).map(Double.init) ?? 0
            DispatchQueue.main.async { self?.walletBalance = bal }
        }
        userListeners.append(walletL)

        let txL = db.collection("wallet_transactions")
            .whereField("userId", isEqualTo: uid)
            .limit(to: 50)
            .addSnapshotListener { [weak self] snap, _ in
                guard let docs = snap?.documents else { return }
                let list = docs.map { doc -> WalletTransaction in
                    let d = doc.data()
                    let amt = d["amount"] as? Double ?? (d["amount"] as? Int).map(Double.init) ?? 0
                    return WalletTransaction(
                        id: doc.documentID,
                        userId: d["userId"] as? String ?? uid,
                        type: d["type"] as? String ?? "other",
                        amount: amt,
                        description: d["description"] as? String ?? "",
                        createdAt: (d["createdAt"] as? Timestamp)?.dateValue() ?? Date()
                    )
                }.sorted { $0.createdAt > $1.createdAt }
                DispatchQueue.main.async { self?.transactions = list }
            }
        userListeners.append(txL)
    }

    private func stopUserListeners() {
        userListeners.forEach { $0.remove() }
        userListeners.removeAll()
        privateChatListener?.remove()
        privateChatListener = nil
    }

    private func stopListeners() {
        listeners.forEach { $0.remove() }
        listeners.removeAll()
        stopUserListeners()
    }

    // MARK: - Actions

    func createPost(content: String, category: String = "all") {
        guard let db = db, let user = currentUser else { return }
        let trimmed = content.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        db.collection("social_posts").addDocument(data: [
            "authorId": user.id,
            "authorName": user.displayName,
            "authorAvatar": user.avatarUrl,
            "authorVerified": user.isVerified,
            "content": trimmed,
            "imageUrl": "",
            "category": category,
            "likes": [String](),
            "commentCount": 0,
            "createdAt": FieldValue.serverTimestamp()
        ])
    }

    func toggleLike(post: SocialPost) {
        guard let db = db, let uid = currentUser?.id else { return }
        let ref = db.collection("social_posts").document(post.id)
        if post.likes.contains(uid) {
            ref.updateData(["likes": FieldValue.arrayRemove([uid])])
        } else {
            ref.updateData(["likes": FieldValue.arrayUnion([uid])])
        }
    }

    func createStory(content: String, bgColor: String = "#1877F2") {
        guard let db = db, let user = currentUser, !content.isEmpty else { return }
        db.collection("stories").addDocument(data: [
            "authorId": user.id,
            "authorName": user.displayName,
            "content": content,
            "bgColor": bgColor,
            "createdAt": FieldValue.serverTimestamp()
        ])
    }

    func sendGlobalMessage(_ text: String) {
        guard let db = db, let user = currentUser else { return }
        let t = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !t.isEmpty else { return }
        db.collection("global_chat").addDocument(data: [
            "senderId": user.id,
            "senderName": user.displayName,
            "text": t,
            "createdAt": FieldValue.serverTimestamp()
        ])
    }

    func listenPrivateChat(with peerId: String) {
        privateChatListener?.remove()
        guard let db = db, let uid = currentUser?.id else { return }
        let chatId = [uid, peerId].sorted().joined(separator: "_")
        privateChatListener = db.collection("private_chats").document(chatId).collection("messages")
            .order(by: "createdAt", descending: false)
            .limit(toLast: 80)
            .addSnapshotListener { [weak self] snap, _ in
                guard let docs = snap?.documents else { return }
                let items = docs.map { doc -> ChatMessage in
                    let d = doc.data()
                    return ChatMessage(
                        id: doc.documentID,
                        senderId: d["senderId"] as? String ?? "",
                        senderName: d["senderName"] as? String ?? "User",
                        text: d["text"] as? String ?? "",
                        createdAt: (d["createdAt"] as? Timestamp)?.dateValue() ?? Date()
                    )
                }
                DispatchQueue.main.async { self?.privateMessages = items }
            }
    }

    func sendPrivateMessage(to peerId: String, text: String) {
        guard let db = db, let user = currentUser else { return }
        let t = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !t.isEmpty else { return }
        let chatId = [user.id, peerId].sorted().joined(separator: "_")
        db.collection("private_chats").document(chatId).collection("messages").addDocument(data: [
            "senderId": user.id,
            "senderName": user.displayName,
            "text": t,
            "createdAt": FieldValue.serverTimestamp()
        ])
    }

    func adjustBalance(delta: Double, description: String, type: String = "game") {
        guard let db = db, let uid = currentUser?.id else { return }
        let walletRef = db.collection("user_wallets").document(uid)
        walletRef.setData([
            "balance": FieldValue.increment(delta),
            "updatedAt": FieldValue.serverTimestamp()
        ], merge: true)
        db.collection("wallet_transactions").addDocument(data: [
            "userId": uid,
            "type": type,
            "amount": delta,
            "description": description,
            "createdAt": FieldValue.serverTimestamp()
        ])
    }

    func transferCoin(toUsername: String, amount: Double, note: String, completion: @escaping (Bool, String) -> Void) {
        guard let db = db, let user = currentUser else {
            completion(false, "Chưa đăng nhập.")
            return
        }
        guard amount > 0, amount <= walletBalance else {
            completion(false, "Số Coin không hợp lệ hoặc vượt quá số dư.")
            return
        }
        let targetName = toUsername.trimmingCharacters(in: .whitespacesAndNewlines)
        db.collection("users").whereField("username", isEqualTo: targetName).limit(to: 1).getDocuments { [weak self] snap, err in
            DispatchQueue.main.async {
                guard let self = self else { return }
                if let err = err { completion(false, err.localizedDescription); return }
                guard let doc = snap?.documents.first else {
                    completion(false, "Không tìm thấy người nhận '\(targetName)'.")
                    return
                }
                let targetId = doc.documentID
                if targetId == user.id {
                    completion(false, "Không thể tự chuyển Coin cho chính mình.")
                    return
                }
                self.adjustBalance(delta: -amount, description: "Chuyển Coin tới \(targetName): \(note)", type: "transfer_out")
                db.collection("user_wallets").document(targetId).setData([
                    "balance": FieldValue.increment(amount),
                    "updatedAt": FieldValue.serverTimestamp()
                ], merge: true)
                db.collection("wallet_transactions").addDocument(data: [
                    "userId": targetId,
                    "type": "transfer_in",
                    "amount": amount,
                    "description": "Nhận Coin từ \(user.username): \(note)",
                    "createdAt": FieldValue.serverTimestamp()
                ])
                completion(true, "Đã chuyển \(Int(amount)) Coin tới \(targetName)!")
            }
        }
    }

    func redeemVoucher(code: String, completion: @escaping (Bool, String) -> Void) {
        guard let db = db, let uid = currentUser?.id else { completion(false, "Chưa đăng nhập."); return }
        let c = code.trimmingCharacters(in: .whitespacesAndNewlines).uppercased()
        guard !c.isEmpty else { completion(false, "Vui lòng nhập mã voucher."); return }
        db.collection("vouchers").whereField("code", isEqualTo: c).limit(to: 1).getDocuments { [weak self] snap, err in
            DispatchQueue.main.async {
                guard let self = self else { return }
                if let err = err { completion(false, err.localizedDescription); return }
                guard let doc = snap?.documents.first else {
                    completion(false, "Mã voucher không tồn tại.")
                    return
                }
                let d = doc.data()
                let usedBy = d["usedBy"] as? [String] ?? []
                let maxUses = d["maxUses"] as? Int ?? 100
                let amount = d["amount"] as? Double ?? (d["amount"] as? Int).map(Double.init) ?? 0
                if usedBy.contains(uid) {
                    completion(false, "Bạn đã sử dụng mã này rồi.")
                    return
                }
                if usedBy.count >= maxUses {
                    completion(false, "Mã voucher đã hết lượt sử dụng.")
                    return
                }
                doc.reference.updateData(["usedBy": FieldValue.arrayUnion([uid])])
                self.adjustBalance(delta: amount, description: "Nhập mã Voucher \(c)", type: "voucher")
                completion(true, "Nhận thành công +\(Int(amount)) Coin!")
            }
        }
    }

    func sendDoDenChat(_ text: String) {
        guard let db = db, let user = currentUser, !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { return }
        db.collection("doden_chat").addDocument(data: [
            "senderId": user.id,
            "senderName": user.displayName,
            "text": text,
            "createdAt": FieldValue.serverTimestamp()
        ])
    }

    func postDoDenAnnouncement(_ text: String) {
        guard let db = db else { return }
        db.collection("doden_announcements").addDocument(data: [
            "text": text,
            "createdAt": FieldValue.serverTimestamp()
        ])
    }

    func createTienLenRoom(name: String, maxPlayers: Int, botCount: Int, betAmount: Double) {
        guard let db = db, let user = currentUser else { return }
        db.collection("tienlen_rooms").addDocument(data: [
            "name": name.isEmpty ? "Phòng của \(user.displayName)" : name,
            "hostId": user.id,
            "hostName": user.displayName,
            "maxPlayers": maxPlayers,
            "botCount": botCount,
            "betAmount": betAmount,
            "players": [user.displayName],
            "status": "waiting",
            "createdAt": FieldValue.serverTimestamp()
        ])
    }

    func createCommunityGroup(name: String, description: String, category: String) {
        guard let db = db, let user = currentUser, !name.isEmpty else { return }
        db.collection("community_groups").addDocument(data: [
            "name": name,
            "description": description,
            "category": category,
            "members": [user.id],
            "createdBy": user.id,
            "createdAt": FieldValue.serverTimestamp()
        ])
    }

    func toggleJoinGroup(_ group: CommunityGroup) {
        guard let db = db, let uid = currentUser?.id else { return }
        let ref = db.collection("community_groups").document(group.id)
        if group.members.contains(uid) {
            ref.updateData(["members": FieldValue.arrayRemove([uid])])
        } else {
            ref.updateData(["members": FieldValue.arrayUnion([uid])])
        }
    }

    func createFanpage(name: String, category: String, description: String) {
        guard let db = db, let user = currentUser, !name.isEmpty else { return }
        db.collection("fanpages").addDocument(data: [
            "name": name,
            "category": category,
            "description": description,
            "followers": [user.id],
            "ownerId": user.id,
            "createdAt": FieldValue.serverTimestamp()
        ])
    }

    func updateSystemAnnouncement(_ text: String) {
        guard let db = db else { return }
        db.collection("system").document("config").setData([
            "announcement": text,
            "updatedAt": FieldValue.serverTimestamp()
        ], merge: true)
    }

    func toggleBanUser(_ target: AppUser) {
        guard let db = db else { return }
        db.collection("users").document(target.id).updateData(["isBanned": !target.isBanned])
    }

    func toggleVerifyUser(_ target: AppUser) {
        guard let db = db else { return }
        db.collection("users").document(target.id).updateData(["isVerified": !target.isVerified])
    }

    func updateTwoFactor(enabled: Bool, secret: String) {
        guard let db = db, let uid = currentUser?.id else { return }
        db.collection("users").document(uid).updateData([
            "twoFactorEnabled": enabled,
            "twoFactorSecret": secret
        ])
    }

    // MARK: - GitHub Update Checker (.ipa)

    func checkForUpdate(completion: @escaping (UpdateInfo) -> Void) {
        guard let url = URL(string: "https://api.github.com/repos/\(Self.githubRepo)/releases/latest") else { return }
        var req = URLRequest(url: url)
        req.setValue("ChatOnlineRust-iOS/\(Self.currentVersion)", forHTTPHeaderField: "User-Agent")
        URLSession.shared.dataTask(with: req) { [weak self] data, _, _ in
            guard let data = data,
                  let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else { return }
            let tag = json["tag_name"] as? String ?? Self.currentVersion
            let notes = json["body"] as? String ?? ""
            let htmlUrl = json["html_url"] as? String ?? "https://github.com/\(Self.githubRepo)/releases"
            var ipaUrl = htmlUrl
            if let assets = json["assets"] as? [[String: Any]] {
                if let ipa = assets.first(where: { ($0["name"] as? String ?? "").lowercased().hasSuffix(".ipa") }),
                   let dl = ipa["browser_download_url"] as? String {
                    ipaUrl = dl
                }
            }
            let info = UpdateInfo(
                latestVersion: tag,
                downloadUrl: ipaUrl,
                notes: notes,
                hasUpdate: tag != Self.currentVersion
            )
            DispatchQueue.main.async {
                self?.updateInfo = info
                completion(info)
            }
        }.resume()
    }

    // MARK: - Helpers

    private static func parseUser(id: String, data: [String: Any]) -> AppUser {
        AppUser(
            id: id,
            username: data["username"] as? String ?? "",
            displayName: data["displayName"] as? String ?? (data["username"] as? String ?? "User"),
            email: data["email"] as? String ?? "",
            avatarUrl: data["avatarUrl"] as? String ?? "",
            role: data["role"] as? String ?? "user",
            isVerified: data["isVerified"] as? Bool ?? false,
            isBanned: data["isBanned"] as? Bool ?? false,
            friends: data["friends"] as? [String] ?? [],
            friendRequests: data["friendRequests"] as? [String] ?? [],
            twoFactorEnabled: data["twoFactorEnabled"] as? Bool ?? false,
            twoFactorSecret: data["twoFactorSecret"] as? String ?? "",
            bio: data["bio"] as? String ?? ""
        )
    }
}
