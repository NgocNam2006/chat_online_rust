import Foundation
import SwiftUI
import CryptoKit
import FirebaseCore
import FirebaseFirestore

// MARK: - Domain Models (100% synced with Android AppStorage.kt)

struct AppUser: Identifiable, Codable, Equatable {
    var id: String
    var username: String
    var displayName: String
    var email: String
    var avatarUrl: String
    var role: String // ADMIN, COLLABORATOR, USER, GUEST
    var isVerified: Bool
    var isBanned: Bool
    var friendIds: [String]
    var twoFactorEnabled: Bool
    var twoFactorSecret: String
    var bio: String
    var membershipTier: String = "FREE"
    var membershipExpiresAt: Int64 = 0
    var passwordHash: String = ""

    var isAdmin: Bool { role.uppercased() == "ADMIN" }
    var isCollaborator: Bool { role.uppercased() == "COLLABORATOR" }
    var isGuest: Bool { role.uppercased() == "GUEST" }
}

struct SocialPost: Identifiable {
    var id: String
    var authorId: String
    var authorName: String
    var authorAvatar: String
    var authorVerified: Bool
    var content: String
    var imageUrl: String
    var likedBy: [String]
    var commentCount: Int
    var createdAt: Date
}

struct PostComment: Identifiable {
    var id: String
    var authorName: String
    var content: String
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

struct ChatGroupItem: Identifiable {
    var id: String
    var name: String
    var memberIds: [String]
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

// MARK: - Native Firebase iOS SDK Store (100% compatible with Android Firestore schema)

final class FirebaseStore: ObservableObject {
    static let currentVersion = "v3.5.3-rust"
    static let githubRepo = "NgocNam2006/chat_online_rust"
    // Exact Android DonateScreen.kt bank details
    static let donateBankName = "Vietcombank"
    static let donateBankBin = "970436"
    static let donateAccountNo = "1070305973"
    static let donateAccountName = "HO NGOC NAM"

    @Published var currentUser: AppUser? = nil
    @Published var allUsers: [AppUser] = []
    @Published var posts: [SocialPost] = []
    @Published var stories: [StoryItem] = []
    @Published var globalMessages: [ChatMessage] = []
    @Published var privateMessages: [ChatMessage] = []
    @Published var chatGroups: [ChatGroupItem] = []
    @Published var groupMessages: [ChatMessage] = []
    @Published var walletBalance: Double = 0
    @Published var transactions: [WalletTransaction] = []
    @Published var groups: [CommunityGroup] = []
    @Published var fanpages: [FanpageItem] = []
    @Published var dodenChat: [ChatMessage] = []
    @Published var dodenAnnouncements: [String] = []
    @Published var tienLenRooms: [TienLenRoom] = []
    @Published var systemAnnouncement: String = ""
    @Published var dismissedAnnouncement: String = ""
    @Published var maintenanceMode: Bool = false
    @Published var maintenanceMessage: String = "Hệ thống đang bảo trì nâng cấp máy chủ. Vui lòng quay lại sau!"
    @Published var savedPostIds: Set<String> = []

    @Published var isDarkMode: Bool = false
    @Published var isLoading: Bool = false
    @Published var updateInfo: UpdateInfo? = nil

    private var db: Firestore?
    private var listeners: [ListenerRegistration] = []
    private var userListeners: [ListenerRegistration] = []
    private var privateChatListener: ListenerRegistration?
    private var groupChatListener: ListenerRegistration?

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
        if !user.isGuest {
            startUserListeners(uid: user.id)
        }
    }

    func logout() {
        UserDefaults.standard.removeObject(forKey: sessionKey)
        stopUserListeners()
        currentUser = nil
        walletBalance = 0
        transactions = []
    }

    // MARK: - Crypto & Date Helpers

    static func sha256(_ input: String) -> String {
        let rustHash = RustBridge.sha256(input)
        if rustHash.count == 64 { return rustHash }
        let digest = SHA256.hash(data: Data(input.utf8))
        return digest.map { String(format: "%02x", $0) }.joined()
    }

    private static func parseDate(_ raw: Any?) -> Date {
        if let ts = raw as? Timestamp { return ts.dateValue() }
        if let ms = raw as? Int64 { return Date(timeIntervalSince1970: TimeInterval(ms) / 1000.0) }
        if let ms = raw as? Int { return Date(timeIntervalSince1970: TimeInterval(ms) / 1000.0) }
        if let ms = raw as? Double { return Date(timeIntervalSince1970: ms / 1000.0) }
        return Date()
    }

    private static var nowMs: Int64 {
        Int64(Date().timeIntervalSince1970 * 1000.0)
    }

    // MARK: - Auth (Matches Android AppStorage.kt: lowercase username or email, uppercase roles, Guest login)

    func login(username: String, password: String, totpCode: String = "", completion: @escaping (Bool, String) -> Void) {
        guard let db = db else {
            completion(false, "Firebase chưa được cấu hình.")
            return
        }
        let clean = username.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard !clean.isEmpty, !password.isEmpty else {
            completion(false, "Vui lòng nhập đầy đủ tên đăng nhập và mật khẩu.")
            return
        }
        isLoading = true
        db.collection("users").limit(to: 200).getDocuments { [weak self] snap, err in
            DispatchQueue.main.async {
                guard let self = self else { return }
                self.isLoading = false
                if let err = err {
                    completion(false, "Lỗi kết nối: \(err.localizedDescription)")
                    return
                }
                guard let docs = snap?.documents else {
                    completion(false, "Không tải được danh sách tài khoản.")
                    return
                }
                let matched = docs.first { doc in
                    let d = doc.data()
                    let u = (d["username"] as? String ?? "").lowercased()
                    let e = (d["email"] as? String ?? "").lowercased()
                    return u == clean || (!e.isEmpty && e == clean)
                }
                guard let doc = matched else {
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
        let cleanUser = username.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let cleanName = displayName.trimmingCharacters(in: .whitespacesAndNewlines)
        let cleanEmail = email.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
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
                let uid = UUID().uuidString.lowercased()
                let role = self.allUsers.isEmpty ? "ADMIN" : "USER"
                let userData: [String: Any] = [
                    "username": cleanUser,
                    "displayName": cleanName.isEmpty ? cleanUser : cleanName,
                    "email": cleanEmail,
                    "passwordHash": Self.sha256(password),
                    "avatarUrl": "😀",
                    "role": role,
                    "isVerified": false,
                    "isBanned": false,
                    "friendIds": [String](),
                    "twoFactorEnabled": false,
                    "twoFactorSecret": "",
                    "bio": "",
                    "createdAt": Self.nowMs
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
                            "updatedAt": Self.nowMs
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

    func loginAsGuest() {
        let gid = "guest_\(Self.nowMs)"
        let guest = AppUser(
            id: gid,
            username: gid,
            displayName: "Khách (\(String(gid.suffix(4))))",
            email: "",
            avatarUrl: "😀",
            role: "GUEST",
            isVerified: false,
            isBanned: false,
            friendIds: [],
            twoFactorEnabled: false,
            twoFactorSecret: "",
            bio: ""
        )
        currentUser = guest
        saveSession(guest)
    }

    // MARK: - Real-time Firestore Snapshot Listeners (100% synced with Android collections)

    private func startSystemListeners() {
        guard let db = db else { return }

        // System config (announcement & maintenance)
        listeners.append(db.collection("system").document("config").addSnapshotListener { [weak self] snap, _ in
            guard let self = self, let data = snap?.data() else { return }
            let msg = (data["announcement"] as? String) ?? (data["globalAnnouncement"] as? String) ?? ""
            let maint = data["maintenanceMode"] as? Bool ?? false
            let maintMsg = data["maintenanceMessage"] as? String ?? self.maintenanceMessage
            DispatchQueue.main.async {
                self.systemAnnouncement = msg
                self.maintenanceMode = maint
                self.maintenanceMessage = maintMsg
            }
        })

        // Social posts (supports both likedBy and likes, epoch-ms and Timestamp)
        listeners.append(db.collection("social_posts").limit(to: 60).addSnapshotListener { [weak self] snap, _ in
            guard let docs = snap?.documents else { return }
            let items = docs.map { doc -> SocialPost in
                let d = doc.data()
                let likes = (d["likedBy"] as? [String]) ?? (d["likes"] as? [String]) ?? []
                return SocialPost(
                    id: doc.documentID,
                    authorId: d["authorId"] as? String ?? "",
                    authorName: d["authorName"] as? String ?? "Người dùng",
                    authorAvatar: d["authorAvatar"] as? String ?? "😀",
                    authorVerified: d["authorVerified"] as? Bool ?? false,
                    content: d["content"] as? String ?? "",
                    imageUrl: d["imageUrl"] as? String ?? "",
                    likedBy: likes,
                    commentCount: d["commentCount"] as? Int ?? 0,
                    createdAt: Self.parseDate(d["createdAt"])
                )
            }.sorted { $0.createdAt > $1.createdAt }
            DispatchQueue.main.async { self?.posts = items }
        })

        // Stories
        listeners.append(db.collection("stories").limit(to: 30).addSnapshotListener { [weak self] snap, _ in
            guard let docs = snap?.documents else { return }
            let items = docs.map { doc -> StoryItem in
                let d = doc.data()
                return StoryItem(
                    id: doc.documentID,
                    authorId: d["authorId"] as? String ?? "",
                    authorName: d["authorName"] as? String ?? "User",
                    content: (d["content"] as? String) ?? (d["caption"] as? String) ?? "",
                    bgColor: d["bgColor"] as? String ?? "#1877F2",
                    createdAt: Self.parseDate(d["createdAt"])
                )
            }.sorted { $0.createdAt > $1.createdAt }
            DispatchQueue.main.async { self?.stories = items }
        })

        // Global chat
        listeners.append(db.collection("global_chat").limit(to: 100).addSnapshotListener { [weak self] snap, _ in
            guard let docs = snap?.documents else { return }
            let items = docs.map { doc -> ChatMessage in
                let d = doc.data()
                return ChatMessage(
                    id: doc.documentID,
                    senderId: d["senderId"] as? String ?? "",
                    senderName: d["senderName"] as? String ?? "User",
                    text: (d["text"] as? String) ?? (d["content"] as? String) ?? "",
                    createdAt: Self.parseDate(d["createdAt"])
                )
            }.sorted { $0.createdAt < $1.createdAt }
            DispatchQueue.main.async { self?.globalMessages = items }
        })

        // Group chats (exact Android collection: group_chats)
        listeners.append(db.collection("group_chats").limit(to: 50).addSnapshotListener { [weak self] snap, _ in
            guard let docs = snap?.documents else { return }
            let items = docs.map { doc -> ChatGroupItem in
                let d = doc.data()
                return ChatGroupItem(
                    id: doc.documentID,
                    name: d["name"] as? String ?? "Nhóm Chat",
                    memberIds: d["memberIds"] as? [String] ?? []
                )
            }
            DispatchQueue.main.async { self?.chatGroups = items }
        })

        // Users directory
        listeners.append(db.collection("users").limit(to: 150).addSnapshotListener { [weak self] snap, _ in
            guard let docs = snap?.documents else { return }
            let list = docs.map { Self.parseUser(id: $0.documentID, data: $0.data()) }
            DispatchQueue.main.async {
                self?.allUsers = list
                if let curId = self?.currentUser?.id, let refreshed = list.first(where: { $0.id == curId }) {
                    self?.currentUser = refreshed
                    self?.saveSession(refreshed)
                }
            }
        })

        // Community groups
        listeners.append(db.collection("community_groups").limit(to: 50).addSnapshotListener { [weak self] snap, _ in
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
        })

        // Fanpages
        listeners.append(db.collection("fanpages").limit(to: 50).addSnapshotListener { [weak self] snap, _ in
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
        })

        // Do Den Chat & Announcements
        listeners.append(db.collection("doden_chat").limit(to: 60).addSnapshotListener { [weak self] snap, _ in
            guard let docs = snap?.documents else { return }
            let items = docs.map { doc -> ChatMessage in
                let d = doc.data()
                return ChatMessage(
                    id: doc.documentID,
                    senderId: d["senderId"] as? String ?? "",
                    senderName: d["senderName"] as? String ?? "Người chơi",
                    text: (d["text"] as? String) ?? (d["message"] as? String) ?? "",
                    createdAt: Self.parseDate(d["createdAt"])
                )
            }.sorted { $0.createdAt < $1.createdAt }
            DispatchQueue.main.async { self?.dodenChat = items }
        })

        listeners.append(db.collection("doden_announcements").limit(to: 15).addSnapshotListener { [weak self] snap, _ in
            guard let docs = snap?.documents else { return }
            let items = docs.compactMap { $0.data()["text"] as? String }
            DispatchQueue.main.async { self?.dodenAnnouncements = items }
        })

        // Tien Len Rooms
        listeners.append(db.collection("tienlen_rooms").limit(to: 30).addSnapshotListener { [weak self] snap, _ in
            guard let docs = snap?.documents else { return }
            let items = docs.map { doc -> TienLenRoom in
                let d = doc.data()
                return TienLenRoom(
                    id: doc.documentID,
                    name: d["name"] as? String ?? "Phòng Tiến Lên",
                    hostId: d["hostId"] as? String ?? "",
                    hostName: d["hostName"] as? String ?? "Host",
                    maxPlayers: d["maxPlayers"] as? Int ?? 4,
                    betAmount: d["betAmount"] as? Double ?? (d["betAmount"] as? Int).map(Double.init) ?? 10000,
                    botCount: d["botCount"] as? Int ?? 3,
                    players: d["players"] as? [String] ?? [],
                    status: d["status"] as? String ?? "waiting"
                )
            }
            DispatchQueue.main.async { self?.tienLenRooms = items }
        })
    }

    private func startUserListeners(uid: String) {
        stopUserListeners()
        guard let db = db else { return }

        userListeners.append(db.collection("user_wallets").document(uid).addSnapshotListener { [weak self] snap, _ in
            let bal = snap?.data()?["balance"] as? Double ?? (snap?.data()?["balance"] as? Int).map(Double.init) ?? 0
            DispatchQueue.main.async { self?.walletBalance = bal }
        })

        userListeners.append(db.collection("wallet_transactions").whereField("userId", isEqualTo: uid).limit(to: 50).addSnapshotListener { [weak self] snap, _ in
            guard let docs = snap?.documents else { return }
            let list = docs.map { doc -> WalletTransaction in
                let d = doc.data()
                let amt = d["amount"] as? Double ?? (d["amount"] as? Int).map(Double.init) ?? 0
                return WalletTransaction(
                    id: doc.documentID,
                    userId: d["userId"] as? String ?? uid,
                    type: d["type"] as? String ?? "other",
                    amount: amt,
                    description: (d["description"] as? String) ?? (d["note"] as? String) ?? "",
                    createdAt: Self.parseDate(d["createdAt"])
                )
            }.sorted { $0.createdAt > $1.createdAt }
            DispatchQueue.main.async { self?.transactions = list }
        })
    }

    private func stopUserListeners() {
        userListeners.forEach { $0.remove() }
        userListeners.removeAll()
        privateChatListener?.remove()
        privateChatListener = nil
        groupChatListener?.remove()
        groupChatListener = nil
    }

    private func stopListeners() {
        listeners.forEach { $0.remove() }
        listeners.removeAll()
        stopUserListeners()
    }

    // MARK: - Actions

    func createPost(content: String) {
        guard let db = db, let user = currentUser, !user.isGuest else { return }
        let trimmed = content.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        db.collection("social_posts").addDocument(data: [
            "authorId": user.id,
            "authorName": user.displayName,
            "authorAvatar": user.avatarUrl,
            "authorVerified": user.isVerified,
            "content": trimmed,
            "imageUrl": "",
            "likedBy": [String](),
            "commentCount": 0,
            "shareCount": 0,
            "createdAt": Self.nowMs
        ])
    }

    func toggleLike(post: SocialPost) {
        guard let db = db, let uid = currentUser?.id else { return }
        let ref = db.collection("social_posts").document(post.id)
        if post.likedBy.contains(uid) {
            ref.updateData(["likedBy": FieldValue.arrayRemove([uid])])
        } else {
            ref.updateData(["likedBy": FieldValue.arrayUnion([uid])])
        }
    }

    func fetchComments(postId: String, completion: @escaping ([PostComment]) -> Void) {
        guard let db = db else { completion([]); return }
        db.collection("social_posts").document(postId).collection("comments").limit(to: 50).getDocuments { snap, _ in
            let list = (snap?.documents ?? []).map { doc -> PostComment in
                let d = doc.data()
                return PostComment(
                    id: doc.documentID,
                    authorName: d["authorName"] as? String ?? "User",
                    content: d["content"] as? String ?? "",
                    createdAt: Self.parseDate(d["createdAt"])
                )
            }.sorted { $0.createdAt < $1.createdAt }
            DispatchQueue.main.async { completion(list) }
        }
    }

    func addComment(post: SocialPost, text: String, completion: @escaping () -> Void) {
        guard let db = db, let user = currentUser else { return }
        let t = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !t.isEmpty else { return }
        let ref = db.collection("social_posts").document(post.id)
        ref.collection("comments").addDocument(data: [
            "authorId": user.id,
            "authorName": user.displayName,
            "content": t,
            "createdAt": Self.nowMs
        ]) { _ in
            ref.updateData(["commentCount": FieldValue.increment(Int64(1))])
            DispatchQueue.main.async { completion() }
        }
    }

    func createStory(content: String) {
        guard let db = db, let user = currentUser, !content.isEmpty else { return }
        db.collection("stories").addDocument(data: [
            "authorId": user.id,
            "authorName": user.displayName,
            "content": content,
            "bgColor": "#1877F2",
            "createdAt": Self.nowMs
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
            "createdAt": Self.nowMs
        ])
    }

    func listenPrivateChat(with peerId: String) {
        privateChatListener?.remove()
        guard let db = db, let uid = currentUser?.id else { return }
        let chatId = [uid, peerId].sorted().joined(separator: "_")
        privateChatListener = db.collection("private_chats").document(chatId).collection("messages")
            .limit(to: 80)
            .addSnapshotListener { [weak self] snap, _ in
                guard let docs = snap?.documents else { return }
                let items = docs.map { doc -> ChatMessage in
                    let d = doc.data()
                    return ChatMessage(
                        id: doc.documentID,
                        senderId: d["senderId"] as? String ?? "",
                        senderName: d["senderName"] as? String ?? "User",
                        text: (d["text"] as? String) ?? (d["content"] as? String) ?? "",
                        createdAt: Self.parseDate(d["createdAt"])
                    )
                }.sorted { $0.createdAt < $1.createdAt }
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
            "createdAt": Self.nowMs
        ])
    }

    func createChatGroup(name: String) {
        guard let db = db, let user = currentUser, !name.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { return }
        db.collection("group_chats").addDocument(data: [
            "name": name.trimmingCharacters(in: .whitespacesAndNewlines),
            "memberIds": [user.id],
            "createdAt": Self.nowMs
        ])
    }

    func listenGroupChat(groupId: String) {
        groupChatListener?.remove()
        guard let db = db else { return }
        groupChatListener = db.collection("group_chats").document(groupId).collection("messages")
            .limit(to: 80)
            .addSnapshotListener { [weak self] snap, _ in
                guard let docs = snap?.documents else { return }
                let items = docs.map { doc -> ChatMessage in
                    let d = doc.data()
                    return ChatMessage(
                        id: doc.documentID,
                        senderId: d["senderId"] as? String ?? "",
                        senderName: d["senderName"] as? String ?? "User",
                        text: (d["text"] as? String) ?? (d["content"] as? String) ?? "",
                        createdAt: Self.parseDate(d["createdAt"])
                    )
                }.sorted { $0.createdAt < $1.createdAt }
                DispatchQueue.main.async { self?.groupMessages = items }
            }
    }

    func sendGroupMessage(groupId: String, text: String) {
        guard let db = db, let user = currentUser else { return }
        let t = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !t.isEmpty else { return }
        db.collection("group_chats").document(groupId).collection("messages").addDocument(data: [
            "senderId": user.id,
            "senderName": user.displayName,
            "text": t,
            "createdAt": Self.nowMs
        ])
    }

    func adjustBalance(delta: Double, description: String, type: String = "game") {
        guard let db = db, let user = currentUser, !user.isGuest else { return }
        db.collection("user_wallets").document(user.id).setData([
            "balance": FieldValue.increment(delta),
            "updatedAt": Self.nowMs
        ], merge: true)
        db.collection("wallet_transactions").addDocument(data: [
            "userId": user.id,
            "type": type,
            "amount": delta,
            "description": description,
            "createdAt": Self.nowMs
        ])
    }

    func transferCoin(toUsername: String, amount: Double, note: String, completion: @escaping (Bool, String) -> Void) {
        guard let db = db, let user = currentUser, !user.isGuest else {
            completion(false, "Tài khoản khách không thể chuyển Coin.")
            return
        }
        guard amount > 0, amount <= walletBalance else {
            completion(false, "Số Coin không hợp lệ hoặc vượt quá số dư.")
            return
        }
        let targetName = toUsername.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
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
                    "updatedAt": Self.nowMs
                ], merge: true)
                db.collection("wallet_transactions").addDocument(data: [
                    "userId": targetId,
                    "type": "transfer_in",
                    "amount": amount,
                    "description": "Nhận Coin từ \(user.username): \(note)",
                    "createdAt": Self.nowMs
                ])
                completion(true, "Đã chuyển \(Int(amount)) Coin tới \(targetName)!")
            }
        }
    }

    func redeemVoucher(code: String, completion: @escaping (Bool, String) -> Void) {
        guard let db = db, let user = currentUser, !user.isGuest else { completion(false, "Chưa đăng nhập."); return }
        let c = code.trimmingCharacters(in: .whitespacesAndNewlines).uppercased()
        guard !c.isEmpty else { completion(false, "Vui lòng nhập mã voucher."); return }
        db.collection("vouchers").document(c).getDocument { [weak self] doc, err in
            DispatchQueue.main.async {
                guard let self = self else { return }
                if let err = err { completion(false, err.localizedDescription); return }
                guard let doc = doc, doc.exists, let d = doc.data() else {
                    completion(false, "Mã voucher không tồn tại.")
                    return
                }
                let usedBy = d["usedBy"] as? [String] ?? []
                let maxUses = d["maxUses"] as? Int ?? 100
                let amount = d["amount"] as? Double ?? (d["amount"] as? Int).map(Double.init) ?? 0
                if usedBy.contains(user.id) {
                    completion(false, "Bạn đã sử dụng mã này rồi.")
                    return
                }
                if usedBy.count >= maxUses {
                    completion(false, "Mã voucher đã hết lượt sử dụng.")
                    return
                }
                doc.reference.updateData(["usedBy": FieldValue.arrayUnion([user.id])])
                self.adjustBalance(delta: amount, description: "Nhập mã Voucher \(c)", type: "voucher")
                completion(true, "Nhận thành công +\(Int(amount)) Coin!")
            }
        }
    }

    func createVoucher(code: String, amount: Double, maxUses: Int = 100) {
        guard let db = db else { return }
        let c = code.trimmingCharacters(in: .whitespacesAndNewlines).uppercased()
        guard !c.isEmpty, amount > 0 else { return }
        db.collection("vouchers").document(c).setData([
            "code": c,
            "amount": amount,
            "maxUses": maxUses,
            "usedBy": [String](),
            "active": true
        ])
    }

    func sendDoDenChat(_ text: String) {
        guard let db = db, let user = currentUser, !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else { return }
        db.collection("doden_chat").addDocument(data: [
            "senderId": user.id,
            "senderName": user.displayName,
            "text": text,
            "createdAt": Self.nowMs
        ])
    }

    func postDoDenAnnouncement(_ text: String) {
        guard let db = db else { return }
        db.collection("doden_announcements").addDocument(data: [
            "text": text,
            "createdAt": Self.nowMs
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
            "createdAt": Self.nowMs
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
            "createdAt": Self.nowMs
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
            "createdAt": Self.nowMs
        ])
    }

    func updateProfile(displayName: String, bio: String) {
        guard let db = db, let user = currentUser, !user.isGuest else { return }
        db.collection("users").document(user.id).updateData([
            "displayName": displayName.trimmingCharacters(in: .whitespacesAndNewlines),
            "bio": bio.trimmingCharacters(in: .whitespacesAndNewlines)
        ])
    }

    func updateSystemAnnouncement(_ text: String) {
        guard let db = db else { return }
        db.collection("system").document("config").setData([
            "announcement": text,
            "updatedAt": Self.nowMs
        ], merge: true)
    }

    func updateMaintenance(enabled: Bool, message: String) {
        guard let db = db else { return }
        db.collection("system").document("config").setData([
            "maintenanceMode": enabled,
            "maintenanceMessage": message,
            "updatedAt": Self.nowMs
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

    // MARK: - VIP Membership Plans (Rust Core validated)

    func tierForUser(_ userId: String) -> String {
        if let u = allUsers.first(where: { $0.id == userId }), !u.membershipTier.isEmpty {
            return u.membershipTier.uppercased()
        }
        if currentUser?.id == userId, let t = currentUser?.membershipTier, !t.isEmpty {
            return t.uppercased()
        }
        return "FREE"
    }

    func purchaseMembershipPlan(targetTier: String, durationMonths: Int32 = 1, completion: @escaping (Bool, String) -> Void) {
        guard let db = db, let user = currentUser, !user.isGuest else {
            completion(false, "Vui lòng đăng nhập tài khoản chính để mua gói.")
            return
        }
        let months: Int32 = durationMonths >= 12 ? 12 : 1
        let planStr = RustBridge.planMembershipPurchaseJson(
            userId: user.id,
            username: user.username,
            currentTier: user.membershipTier,
            targetTier: targetTier,
            durationMonths: months,
            currentBalance: walletBalance,
            nowMs: Self.nowMs
        )
        guard let data = planStr.data(using: .utf8),
              let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            completion(false, "Lỗi xử lý gói thành viên.")
            return
        }
        if (json["ok"] as? Bool) != true {
            completion(false, json["error"] as? String ?? "Không thể mua gói này.")
            return
        }
        let price = json["priceCoin"] as? Double ?? 0
        let cleanTier = json["targetTier"] as? String ?? targetTier.uppercased()
        let grantsVerified = json["grantsVerified"] as? Bool ?? true
        let expiresAtMs = json["expiresAtMs"] as? Int64 ?? (Self.nowMs + Int64(months == 12 ? 365 : 30) * 86_400_000)
        let durLabel = months == 12 ? "12 tháng" : "1 tháng"

        adjustBalance(delta: -price, description: "Mua gói \(cleanTier) (\(durLabel))", type: "membership_purchase")
        db.collection("users").document(user.id).setData([
            "membershipTier": cleanTier,
            "membershipDurationMonths": Int(months),
            "membershipExpiresAt": expiresAtMs,
            "isVerified": grantsVerified
        ], merge: true)
        db.collection("user_social_meta").document(user.id).setData([
            "userId": user.id,
            "membershipTier": cleanTier,
            "membershipDurationMonths": Int(months),
            "membershipExpiresAt": expiresAtMs,
            "isVerified": grantsVerified
        ], merge: true)
        var updated = user
        updated.membershipTier = cleanTier
        updated.membershipExpiresAt = expiresAtMs
        updated.isVerified = grantsVerified
        currentUser = updated
        saveSession(updated)
        completion(true, "Chúc mừng! Đã kích hoạt gói \(cleanTier) (\(durLabel)) + Tick xanh!")
    }

    func adminSetUserMembershipTier(_ target: AppUser, tier: String) {
        guard let db = db else { return }
        let clean = tier.trimmingCharacters(in: .whitespacesAndNewlines).uppercased()
        let grantsVerified = clean != "FREE"
        db.collection("users").document(target.id).setData([
            "membershipTier": clean,
            "isVerified": grantsVerified,
            "membershipUpdatedAt": Self.nowMs
        ], merge: true)
        db.collection("user_social_meta").document(target.id).setData([
            "userId": target.id,
            "membershipTier": clean,
            "isVerified": grantsVerified
        ], merge: true)
    }

    func cancelMembershipPlan(completion: @escaping (Bool, String) -> Void) {
        guard let db = db, let user = currentUser else {
            completion(false, "Vui lòng đăng nhập tài khoản chính.")
            return
        }
        let nowMs = Self.nowMs
        let raw = RustBridge.planMembershipCancelJson(
            userId: user.id,
            username: user.username.isEmpty ? user.displayName : user.username,
            currentTier: user.membershipTier,
            nowMs: nowMs
        )
        guard let data = raw.data(using: .utf8),
              let obj = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            completion(false, "Không thể xử lý yêu cầu hủy gói.")
            return
        }
        if (obj["ok"] as? Bool) != true {
            completion(false, (obj["error"] as? String) ?? "Hủy gói thất bại.")
            return
        }
        let cancelledTier = (obj["cancelledTier"] as? String) ?? user.membershipTier.uppercased()
        db.collection("users").document(user.id).setData([
            "membershipTier": "FREE",
            "membershipDurationMonths": 0,
            "membershipExpiresAt": Int64(0),
            "isVerified": false,
            "membershipUpdatedAt": nowMs
        ], merge: true)
        db.collection("user_social_meta").document(user.id).setData([
            "userId": user.id,
            "membershipTier": "FREE",
            "membershipDurationMonths": 0,
            "membershipExpiresAt": Int64(0),
            "isVerified": false
        ], merge: true)
        adjustBalance(delta: 0, description: "Hủy gói \(cancelledTier) — chuyển về FREE", type: "membership_cancel")
        var updated = user
        updated.membershipTier = "FREE"
        updated.membershipExpiresAt = 0
        updated.isVerified = false
        currentUser = updated
        saveSession(updated)
        completion(true, "Đã hủy gói \(cancelledTier) thành công. Tài khoản đã trở về gói FREE.")
    }

    func verifyCurrentUserPassword(_ plain: String) -> Bool {
        let pw = plain.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !pw.isEmpty else { return false }
        let stored = (currentUser?.passwordHash ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
        if stored.isEmpty { return true }
        let computed = RustBridge.sha256Hex(pw)
        return computed.lowercased() == stored.lowercased()
    }

    // MARK: - Helpers

    private static func parseUser(id: String, data: [String: Any]) -> AppUser {
        let expVal: Int64
        if let v = data["membershipExpiresAt"] as? Int64 { expVal = v }
        else if let v = data["membershipExpiresAt"] as? Int { expVal = Int64(v) }
        else if let v = data["membershipExpiresAt"] as? Double { expVal = Int64(v) }
        else { expVal = 0 }
        return AppUser(
            id: id,
            username: data["username"] as? String ?? "",
            displayName: data["displayName"] as? String ?? (data["username"] as? String ?? "User"),
            email: data["email"] as? String ?? "",
            avatarUrl: data["avatarUrl"] as? String ?? "😀",
            role: (data["role"] as? String ?? "USER").uppercased(),
            isVerified: data["isVerified"] as? Bool ?? false,
            isBanned: data["isBanned"] as? Bool ?? false,
            friendIds: (data["friendIds"] as? [String]) ?? (data["friends"] as? [String]) ?? [],
            twoFactorEnabled: data["twoFactorEnabled"] as? Bool ?? false,
            twoFactorSecret: data["twoFactorSecret"] as? String ?? "",
            bio: data["bio"] as? String ?? "",
            membershipTier: (data["membershipTier"] as? String ?? "FREE").uppercased(),
            membershipExpiresAt: expVal,
            passwordHash: data["passwordHash"] as? String ?? ""
        )
    }
}
