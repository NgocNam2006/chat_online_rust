import SwiftUI

// MARK: - 1. Feed Screen (Stories + Post Composer + Filter Chips)

struct FeedScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var postText = ""
    @State private var storyText = ""
    @State private var showStorySheet = false
    @State private var selectedFilter = "Tất cả"
    private let filters = ["Tất cả", "Mới nhất", "Phổ biến", "Đang theo dõi"]

    var filteredPosts: [SocialPost] {
        switch selectedFilter {
        case "Phổ biến":
            return store.posts.sorted { $0.likes.count > $1.likes.count }
        default:
            return store.posts
        }
    }

    var body: some View {
        ScrollView {
            VStack(spacing: 12) {
                // Stories Row
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 10) {
                        Button(action: { showStorySheet = true }) {
                            VStack {
                                Image(systemName: "plus.circle.fill")
                                    .font(.title)
                                    .foregroundColor(.blue)
                                Text("Tạo tin")
                                    .font(.caption.bold())
                                    .foregroundColor(.primary)
                            }
                            .frame(width: 90, height: 130)
                            .background(Color(UIColor.systemBackground))
                            .cornerRadius(14)
                        }

                        ForEach(store.stories) { story in
                            VStack(alignment: .leading) {
                                Text(story.content)
                                    .font(.caption.weight(.semibold))
                                    .foregroundColor(.white)
                                    .lineLimit(4)
                                Spacer()
                                Text(story.authorName)
                                    .font(.caption2.bold())
                                    .foregroundColor(.white.opacity(0.9))
                                    .lineLimit(1)
                            }
                            .padding(10)
                            .frame(width: 100, height: 130, alignment: .leading)
                            .background(LinearGradient(colors: [.blue, .indigo], startPoint: .topLeading, endPoint: .bottomTrailing))
                            .cornerRadius(14)
                        }
                    }
                    .padding(.horizontal, 12)
                }
                .padding(.top, 8)

                // Composer
                VStack(spacing: 10) {
                    TextField("Bạn đang nghĩ gì?", text: $postText)
                        .padding(10)
                        .background(Color(UIColor.secondarySystemBackground))
                        .cornerRadius(10)
                    HStack {
                        Spacer()
                        Button(action: {
                            store.createPost(content: postText)
                            postText = ""
                        }) {
                            Label("Đăng bài", systemImage: "paperplane.fill")
                                .font(.subheadline.bold())
                                .padding(.horizontal, 16)
                                .padding(.vertical, 8)
                                .background(Color.blue)
                                .foregroundColor(.white)
                                .cornerRadius(8)
                        }
                        .disabled(postText.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
                    }
                }
                .padding(12)
                .background(Color(UIColor.systemBackground))
                .cornerRadius(12)
                .padding(.horizontal, 12)

                // Filter Chips
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 8) {
                        ForEach(filters, id: \.self) { f in
                            Button(action: { selectedFilter = f }) {
                                Text(f)
                                    .font(.caption.weight(.semibold))
                                    .padding(.horizontal, 14)
                                    .padding(.vertical, 7)
                                    .background(selectedFilter == f ? Color.blue : Color(UIColor.systemBackground))
                                    .foregroundColor(selectedFilter == f ? .white : .primary)
                                    .cornerRadius(18)
                            }
                        }
                    }
                    .padding(.horizontal, 12)
                }

                // Posts Feed
                if filteredPosts.isEmpty {
                    Text("Chưa có bài viết nào. Hãy là người đầu tiên đăng bài!")
                        .font(.footnote)
                        .foregroundColor(.secondary)
                        .padding(24)
                } else {
                    ForEach(filteredPosts) { post in
                        PostCardView(post: post)
                            .padding(.horizontal, 12)
                    }
                }
            }
            .padding(.bottom, 20)
        }
        .sheet(isPresented: $showStorySheet) {
            NavigationView {
                VStack(spacing: 16) {
                    TextField("Nội dung Story của bạn...", text: $storyText)
                        .padding(12)
                        .background(Color(UIColor.secondarySystemBackground))
                        .cornerRadius(10)
                    Button("Đăng Story") {
                        store.createStory(content: storyText)
                        storyText = ""
                        showStorySheet = false
                    }
                    .frame(maxWidth: .infinity)
                    .padding(12)
                    .background(Color.blue)
                    .foregroundColor(.white)
                    .cornerRadius(10)
                    Spacer()
                }
                .padding()
                .navigationTitle("Tạo Story mới")
                .toolbar {
                    ToolbarItem(placement: .navigationBarTrailing) {
                        Button("Đóng") { showStorySheet = false }
                    }
                }
            }
            .navigationViewStyle(.stack)
        }
    }
}

struct PostCardView: View {
    @EnvironmentObject var store: FirebaseStore
    let post: SocialPost

    var isLiked: Bool {
        guard let uid = store.currentUser?.id else { return false }
        return post.likes.contains(uid)
    }

    var isSaved: Bool {
        store.savedPostIds.contains(post.id)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack(spacing: 10) {
                Circle()
                    .fill(Color.blue.opacity(0.18))
                    .frame(width: 38, height: 38)
                    .overlay(Text(String(post.authorName.prefix(1)).uppercased()).font(.subheadline.bold()).foregroundColor(.blue))
                VStack(alignment: .leading, spacing: 2) {
                    HStack(spacing: 4) {
                        Text(post.authorName).font(.subheadline.bold())
                        if post.authorVerified {
                            Image(systemName: "checkmark.seal.fill").foregroundColor(.blue).font(.caption)
                        }
                    }
                    Text(post.createdAt, style: .relative)
                        .font(.caption2)
                        .foregroundColor(.secondary)
                }
                Spacer()
                Button(action: { store.toggleSavePost(post.id) }) {
                    Image(systemName: isSaved ? "bookmark.fill" : "bookmark")
                        .foregroundColor(isSaved ? .blue : .secondary)
                }
            }

            Text(post.content)
                .font(.body)
                .fixedSize(horizontal: false, vertical: true)

            Divider()
            HStack {
                Button(action: { store.toggleLike(post: post) }) {
                    Label("\(post.likes.count) Thích", systemImage: isLiked ? "hand.thumbsup.fill" : "hand.thumbsup")
                        .font(.caption.weight(.semibold))
                        .foregroundColor(isLiked ? .blue : .secondary)
                }
                Spacer()
                Label("\(post.commentCount) Bình luận", systemImage: "bubble.right")
                    .font(.caption)
                    .foregroundColor(.secondary)
            }
        }
        .padding(14)
        .background(Color(UIColor.systemBackground))
        .cornerRadius(12)
    }
}

// MARK: - 2. Chat Screen (3 Sub-tabs: Chung / Riêng / Nhóm)

struct ChatScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var chatMode = 0
    @State private var messageText = ""
    @State private var selectedPeer: AppUser? = nil

    var body: some View {
        VStack(spacing: 0) {
            Picker("Chế độ chat", selection: $chatMode) {
                Text("Chat Chung").tag(0)
                Text("Chat Riêng").tag(1)
                Text("Hội Nhóm").tag(2)
            }
            .pickerStyle(.segmented)
            .padding(10)
            .background(Color(UIColor.systemBackground))

            if chatMode == 0 {
                chatMessageList(messages: store.globalMessages) { text in
                    store.sendGlobalMessage(text)
                }
            } else if chatMode == 1 {
                if let peer = selectedPeer {
                    VStack(spacing: 0) {
                        HStack {
                            Button(action: { selectedPeer = nil }) {
                                Label("Danh sách", systemImage: "chevron.left")
                                    .font(.caption.bold())
                            }
                            Spacer()
                            Text(peer.displayName).font(.subheadline.bold())
                            Spacer()
                        }
                        .padding(10)
                        .background(Color(UIColor.secondarySystemBackground))
                        chatMessageList(messages: store.privateMessages) { text in
                            store.sendPrivateMessage(to: peer.id, text: text)
                        }
                    }
                } else {
                    List(store.allUsers.filter { $0.id != store.currentUser?.id }) { user in
                        Button(action: {
                            selectedPeer = user
                            store.listenPrivateChat(with: user.id)
                        }) {
                            HStack(spacing: 10) {
                                Circle().fill(Color.green.opacity(0.2)).frame(width: 36, height: 36)
                                    .overlay(Text(String(user.displayName.prefix(1)).uppercased()).bold().foregroundColor(.green))
                                VStack(alignment: .leading) {
                                    Text(user.displayName).font(.subheadline.bold()).foregroundColor(.primary)
                                    Text("@\(user.username)").font(.caption).foregroundColor(.secondary)
                                }
                                Spacer()
                                Image(systemName: "message.fill").foregroundColor(.blue)
                            }
                        }
                    }
                    .listStyle(.plain)
                }
            } else {
                CommunityGroupsScreenView()
            }
        }
    }

    @ViewBuilder
    private func chatMessageList(messages: [ChatMessage], onSend: @escaping (String) -> Void) -> some View {
        VStack(spacing: 0) {
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 8) {
                    ForEach(messages) { msg in
                        let isMine = msg.senderId == store.currentUser?.id
                        HStack {
                            if isMine { Spacer() }
                            VStack(alignment: isMine ? .trailing : .leading, spacing: 3) {
                                if !isMine {
                                    Text(msg.senderName).font(.caption2.bold()).foregroundColor(.secondary)
                                }
                                Text(msg.text)
                                    .font(.subheadline)
                                    .padding(.horizontal, 12)
                                    .padding(.vertical, 8)
                                    .background(isMine ? Color.blue : Color(UIColor.systemBackground))
                                    .foregroundColor(isMine ? .white : .primary)
                                    .cornerRadius(14)
                            }
                            if !isMine { Spacer() }
                        }
                    }
                }
                .padding(12)
            }

            HStack(spacing: 8) {
                TextField("Nhập tin nhắn...", text: $messageText)
                    .padding(10)
                    .background(Color(UIColor.secondarySystemBackground))
                    .cornerRadius(20)
                Button(action: {
                    let t = messageText
                    messageText = ""
                    onSend(t)
                }) {
                    Image(systemName: "paperplane.fill")
                        .padding(10)
                        .background(Color.blue)
                        .foregroundColor(.white)
                        .clipShape(Circle())
                }
            }
            .padding(10)
            .background(Color(UIColor.systemBackground))
        }
    }
}

// MARK: - 3. Notifications Screen

struct NotificationsScreenView: View {
    @EnvironmentObject var store: FirebaseStore

    var body: some View {
        List {
            if !store.systemAnnouncement.isEmpty {
                Section(header: Text("Thông báo từ Quản trị viên")) {
                    Text(store.systemAnnouncement)
                        .font(.subheadline)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }

            Section(header: Text("Biến động số dư gần đây")) {
                if store.transactions.isEmpty {
                    Text("Chưa có thông báo mới.").foregroundColor(.secondary).font(.footnote)
                } else {
                    ForEach(store.transactions.prefix(15)) { tx in
                        HStack {
                            VStack(alignment: .leading, spacing: 2) {
                                Text(tx.description).font(.subheadline)
                                Text(tx.createdAt, style: .relative).font(.caption2).foregroundColor(.secondary)
                            }
                            Spacer()
                            Text("\(tx.amount >= 0 ? "+" : "")\(Int(tx.amount)) Coin")
                                .font(.caption.bold())
                                .foregroundColor(tx.amount >= 0 ? .green : .red)
                        }
                    }
                }
            }
        }
        .listStyle(.insetGrouped)
    }
}

// MARK: - 4. Donate Screen (VietQR + Vietcombank Button for iOS)

struct DonateScreenView: View {
    @State private var amount = "50000"
    @State private var note = "Ung ho Chat Online"
    @State private var copied = false

    private var qrUrl: URL? {
        let encodedNote = note.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) ?? "Donate"
        let encodedName = FirebaseStore.donateAccountName.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) ?? ""
        let urlStr = "https://img.vietqr.io/image/\(FirebaseStore.donateBankId)-\(FirebaseStore.donateAccountNo)-compact2.png?amount=\(amount)&addInfo=\(encodedNote)&accountName=\(encodedName)"
        return URL(string: urlStr)
    }

    var body: some View {
        ScrollView {
            VStack(spacing: 16) {
                VStack(spacing: 8) {
                    Text("Ủng hộ phát triển Chat Online")
                        .font(.title3.bold())
                    Text("Quét mã VietQR hoặc mở trực tiếp ứng dụng Vietcombank")
                        .font(.caption)
                        .foregroundColor(.secondary)
                        .multilineTextAlignment(.center)
                }

                if let url = qrUrl {
                    AsyncImage(url: url) { phase in
                        switch phase {
                        case .success(let img):
                            img.resizable().scaledToFit().frame(maxWidth: 260).cornerRadius(14)
                        case .failure:
                            Text("Không tải được ảnh VietQR").foregroundColor(.secondary)
                        default:
                            ProgressView().frame(height: 220)
                        }
                    }
                }

                VStack(alignment: .leading, spacing: 8) {
                    Text("Ngân hàng: Vietcombank (VCB)").font(.subheadline.bold())
                    HStack {
                        Text("STK: \(FirebaseStore.donateAccountNo)").font(.subheadline)
                        Spacer()
                        Button(copied ? "Đã sao chép!" : "Sao chép STK") {
                            UIPasteboard.general.string = FirebaseStore.donateAccountNo
                            copied = true
                        }
                        .font(.caption.bold())
                        .padding(.horizontal, 10)
                        .padding(.vertical, 5)
                        .background(Color.blue.opacity(0.15))
                        .cornerRadius(8)
                    }
                    Text("Chủ TK: \(FirebaseStore.donateAccountName)").font(.subheadline)

                    TextField("Số tiền (VND)", text: $amount)
                        .keyboardType(.numberPad)
                        .padding(10)
                        .background(Color(UIColor.secondarySystemBackground))
                        .cornerRadius(8)
                    TextField("Nội dung chuyển khoản", text: $note)
                        .padding(10)
                        .background(Color(UIColor.secondarySystemBackground))
                        .cornerRadius(8)
                }
                .padding(14)
                .background(Color(UIColor.systemBackground))
                .cornerRadius(14)

                // Vietcombank Deep Link Button (iOS & Android keep this button)
                Button(action: openVietcombank) {
                    Label("Chuyển khoản qua App Vietcombank", systemImage: "arrow.up.right.square.fill")
                        .font(.headline)
                        .frame(maxWidth: .infinity)
                        .padding(14)
                        .background(Color(red: 0/255, green: 122/255, blue: 61/255))
                        .foregroundColor(.white)
                        .cornerRadius(12)
                }
            }
            .padding(16)
        }
    }

    private func openVietcombank() {
        UIPasteboard.general.string = FirebaseStore.donateAccountNo
        if let vcbApp = URL(string: "vcbdigibank://"), UIApplication.shared.canOpenURL(vcbApp) {
            UIApplication.shared.open(vcbApp)
        } else if let dl = URL(string: "https://apps.apple.com/vn/app/vcb-digibank/id561433133") {
            UIApplication.shared.open(dl)
        }
    }
}

// MARK: - 5. Settings Screen (Profile + Rust 2FA TOTP + Update Checker)

struct SettingsScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    var onOpenAdmin: () -> Void
    @State private var totpSecret = "JBSWY3DPEHPK3PXP"
    @State private var totpTestCode = ""
    @State private var totpStatus = ""
    @State private var updateMsg = ""

    var body: some View {
        List {
            if let user = store.currentUser {
                Section(header: Text("Tài khoản")) {
                    HStack {
                        Text("Tên hiển thị")
                        Spacer()
                        Text(user.displayName).foregroundColor(.secondary)
                    }
                    HStack {
                        Text("Username")
                        Spacer()
                        Text("@\(user.username)").foregroundColor(.secondary)
                    }
                    HStack {
                        Text("Vai trò")
                        Spacer()
                        Text(user.role.uppercased()).foregroundColor(user.role == "admin" ? .red : .blue).bold()
                    }
                    HStack {
                        Text("Số dư ví")
                        Spacer()
                        Text("\(Int(store.walletBalance)) Coin").foregroundColor(.orange).bold()
                    }
                }

                Section(header: Text("Bảo mật 2FA (Rust TOTP Engine)")) {
                    Toggle("Bật xác thực 2FA", isOn: Binding(
                        get: { user.twoFactorEnabled },
                        set: { enabled in
                            store.updateTwoFactor(enabled: enabled, secret: enabled ? totpSecret : "")
                        }
                    ))
                    Text("Secret Base32: \(user.twoFactorSecret.isEmpty ? totpSecret : user.twoFactorSecret)")
                        .font(.caption.monospaced())
                        .foregroundColor(.secondary)
                    HStack {
                        TextField("Nhập mã 6 số kiểm tra", text: $totpTestCode)
                            .keyboardType(.numberPad)
                        Button("Kiểm tra") {
                            let secret = user.twoFactorSecret.isEmpty ? totpSecret : user.twoFactorSecret
                            let ok = RustBridge.verifyTotp(secret: secret, code: totpTestCode)
                            totpStatus = ok ? "✅ Mã TOTP hợp lệ (Rust Verified)" : "❌ Mã TOTP không đúng"
                        }
                    }
                    if !totpStatus.isEmpty {
                        Text(totpStatus).font(.caption)
                    }
                }

                if user.role == "admin" {
                    Section(header: Text("Quản trị")) {
                        Button("Mở Bảng điều khiển Admin", action: onOpenAdmin)
                            .foregroundColor(.red)
                    }
                }
            }

            Section(header: Text("Giao diện & Hệ thống")) {
                Toggle("Chế độ tối (Dark Mode)", isOn: Binding(
                    get: { store.isDarkMode },
                    set: { _ in store.toggleTheme() }
                ))
                HStack {
                    Text("Phiên bản")
                    Spacer()
                    Text("\(FirebaseStore.currentVersion) (\(RustBridge.engineVersion()))")
                        .font(.caption)
                        .foregroundColor(.secondary)
                }
                Button("Kiểm tra cập nhật (.ipa)") {
                    updateMsg = "Đang kiểm tra GitHub Releases..."
                    store.checkForUpdate { info in
                        if info.hasUpdate {
                            updateMsg = "Có phiên bản mới \(info.latestVersion)!"
                            if let u = URL(string: info.downloadUrl) { UIApplication.shared.open(u) }
                        } else {
                            updateMsg = "Bạn đang ở phiên bản mới nhất."
                        }
                    }
                }
                if !updateMsg.isEmpty {
                    Text(updateMsg).font(.caption).foregroundColor(.blue)
                }
            }

            Section {
                Button("Đăng xuất", role: .destructive) {
                    store.logout()
                }
            }
        }
        .listStyle(.insetGrouped)
    }
}

// MARK: - 6. Orders & Payments (Coin Transfer + Virtual Currency Warning + History)

struct OrdersWalletScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var tab = 0
    @State private var toUser = ""
    @State private var transferAmount = ""
    @State private var transferNote = ""
    @State private var transferFeedback = ""

    var body: some View {
        VStack(spacing: 0) {
            // Mandatory Virtual Currency Warning
            HStack(alignment: .top, spacing: 8) {
                Image(systemName: "exclamationmark.triangle.fill").foregroundColor(.orange)
                Text("Cảnh báo: đây là tiền ảo không liên quan đến tiền thật, nếu mất tiền chúng tôi không chịu trách nhiệm")
                    .font(.caption.weight(.medium))
                    .foregroundColor(.orange)
                    .fixedSize(horizontal: false, vertical: true)
            }
            .padding(10)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(Color.orange.opacity(0.12))

            VStack(spacing: 4) {
                Text("Số dư hiện tại").font(.caption).foregroundColor(.secondary)
                Text("\(Int(store.walletBalance)) Coin")
                    .font(.title.bold())
                    .foregroundColor(.orange)
            }
            .padding(12)
            .frame(maxWidth: .infinity)
            .background(Color(UIColor.systemBackground))

            Picker("", selection: $tab) {
                Text("Chuyển Coin").tag(0)
                Text("Lịch sử").tag(1)
            }
            .pickerStyle(.segmented)
            .padding(10)

            if tab == 0 {
                Form {
                    Section(header: Text("Chuyển Coin tới người dùng khác")) {
                        TextField("Username người nhận", text: $toUser)
                            .textInputAutocapitalization(.never)
                        TextField("Số lượng Coin", text: $transferAmount)
                            .keyboardType(.numberPad)
                        TextField("Lời nhắn (tuỳ chọn)", text: $transferNote)
                        Button("Xác nhận chuyển Coin") {
                            let amt = Double(transferAmount) ?? 0
                            store.transferCoin(toUsername: toUser, amount: amt, note: transferNote) { _, msg in
                                transferFeedback = msg
                                if msg.contains("Đã chuyển") {
                                    toUser = ""; transferAmount = ""; transferNote = ""
                                }
                            }
                        }
                        if !transferFeedback.isEmpty {
                            Text(transferFeedback).font(.caption).foregroundColor(.blue)
                        }
                    }
                }
            } else {
                List(store.transactions) { tx in
                    HStack {
                        VStack(alignment: .leading) {
                            Text(tx.description).font(.subheadline)
                            Text(tx.createdAt, style: .date).font(.caption2).foregroundColor(.secondary)
                        }
                        Spacer()
                        Text("\(tx.amount >= 0 ? "+" : "")\(Int(tx.amount)) Coin")
                            .font(.subheadline.bold())
                            .foregroundColor(tx.amount >= 0 ? .green : .red)
                    }
                }
                .listStyle(.plain)
            }
        }
    }
}

// MARK: - 7. Games Hub (Đỏ Đen 20s + Tiến Lên Miền Nam with Rust Bot AI)

struct GamesHubScreenView: View {
    @State private var gameTab = 0

    var body: some View {
        VStack(spacing: 0) {
            Picker("Trò chơi", selection: $gameTab) {
                Text("🎲 Đỏ Đen (Tài Xỉu 20s)").tag(0)
                Text("🃏 Tiến Lên Miền Nam").tag(1)
            }
            .pickerStyle(.segmented)
            .padding(10)
            .background(Color(UIColor.systemBackground))

            if gameTab == 0 {
                DoDenGameView()
            } else {
                TienLenGameView()
            }
        }
    }
}

struct DoDenGameView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var countdown = 20
    @State private var dice = [1, 2, 3]
    @State private var selectedSide: String = "TÀI"
    @State private var betAmountText = "10000"
    @State private var currentBetSide: String? = nil
    @State private var currentBetAmount: Double = 0
    @State private var lastResult = "Chờ kết quả phiên đầu tiên..."
    @State private var betHistory: [String] = []
    @State private var chatText = ""

    private let timer = Timer.publish(every: 1, on: .main, in: .common).autoconnect()

    var body: some View {
        ScrollView {
            VStack(spacing: 12) {
                if let bigWin = store.dodenAnnouncements.first {
                    Text("🏆 \(bigWin)")
                        .font(.caption.bold())
                        .padding(8)
                        .frame(maxWidth: .infinity)
                        .background(Color.yellow.opacity(0.25))
                        .cornerRadius(8)
                }

                VStack(spacing: 10) {
                    Text("ĐỎ ĐEN • Đếm ngược: \(countdown)s")
                        .font(.headline)
                        .foregroundColor(countdown <= 5 ? .red : .primary)

                    HStack(spacing: 16) {
                        ForEach(0..<3, id: \.self) { i in
                            Text("\(dice[i])")
                                .font(.title.bold())
                                .frame(width: 52, height: 52)
                                .background(Color.red.opacity(0.14))
                                .cornerRadius(12)
                        }
                    }

                    Text("Tổng: \(dice.reduce(0, +)) • \(dice.reduce(0, +) >= 11 ? "TÀI" : "XỈU")")
                        .font(.subheadline.bold())
                    Text(lastResult).font(.caption).foregroundColor(.secondary)
                }
                .padding(14)
                .frame(maxWidth: .infinity)
                .background(Color(UIColor.systemBackground))
                .cornerRadius(14)

                // Betting controls
                VStack(spacing: 10) {
                    HStack(spacing: 10) {
                        Button("Đặt TÀI (11-18)") { selectedSide = "TÀI" }
                            .frame(maxWidth: .infinity).padding(10)
                            .background(selectedSide == "TÀI" ? Color.red : Color.gray.opacity(0.2))
                            .foregroundColor(selectedSide == "TÀI" ? .white : .primary)
                            .cornerRadius(10)
                        Button("Đặt XỈU (3-10)") { selectedSide = "XỈU" }
                            .frame(maxWidth: .infinity).padding(10)
                            .background(selectedSide == "XỈU" ? Color.black : Color.gray.opacity(0.2))
                            .foregroundColor(selectedSide == "XỈU" ? .white : .primary)
                            .cornerRadius(10)
                    }

                    HStack(spacing: 8) {
                        TextField("Mức cược (Coin)", text: $betAmountText)
                            .keyboardType(.numberPad)
                            .padding(8)
                            .background(Color(UIColor.secondarySystemBackground))
                            .cornerRadius(8)
                        Button("ALL IN") {
                            betAmountText = "\(Int(max(0, store.walletBalance)))"
                        }
                        .font(.caption.bold())
                        .padding(10)
                        .background(Color.orange)
                        .foregroundColor(.white)
                        .cornerRadius(8)
                    }

                    Button("Xác nhận đặt cược \(selectedSide)") {
                        let amt = Double(betAmountText) ?? 0
                        guard amt > 0, amt <= store.walletBalance else {
                            lastResult = "Số dư không đủ!"
                            return
                        }
                        currentBetSide = selectedSide
                        currentBetAmount = amt
                        store.adjustBalance(delta: -amt, description: "Cược Đỏ Đen (\(selectedSide))", type: "doden_bet")
                        lastResult = "Đã đặt \(Int(amt)) Coin vào \(selectedSide)"
                    }
                    .frame(maxWidth: .infinity)
                    .padding(12)
                    .background(Color.blue)
                    .foregroundColor(.white)
                    .cornerRadius(10)
                }
                .padding(14)
                .background(Color(UIColor.systemBackground))
                .cornerRadius(14)

                // History
                if !betHistory.isEmpty {
                    VStack(alignment: .leading, spacing: 6) {
                        Text("Lịch sử phiên").font(.subheadline.bold())
                        ForEach(betHistory.prefix(6), id: \.self) { h in
                            Text(h).font(.caption).foregroundColor(.secondary)
                        }
                    }
                    .padding(12)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(Color(UIColor.systemBackground))
                    .cornerRadius(12)
                }

                // Game Chat
                VStack(alignment: .leading, spacing: 8) {
                    Text("Chat phòng Đỏ Đen").font(.subheadline.bold())
                    ForEach(store.dodenChat.suffix(8)) { msg in
                        Text("\(msg.senderName): \(msg.text)").font(.caption)
                    }
                    HStack {
                        TextField("Chat trò chơi...", text: $chatText)
                            .padding(8)
                            .background(Color(UIColor.secondarySystemBackground))
                            .cornerRadius(8)
                        Button("Gửi") {
                            store.sendDoDenChat(chatText)
                            chatText = ""
                        }
                        .padding(.horizontal, 12)
                        .padding(.vertical, 8)
                        .background(Color.blue)
                        .foregroundColor(.white)
                        .cornerRadius(8)
                    }
                }
                .padding(12)
                .background(Color(UIColor.systemBackground))
                .cornerRadius(12)
            }
            .padding(12)
        }
        .onReceive(timer) { _ in
            if countdown > 1 {
                countdown -= 1
            } else {
                rollDice()
                countdown = 20
            }
        }
    }

    private func rollDice() {
        let d1 = Int.random(in: 1...6)
        let d2 = Int.random(in: 1...6)
        let d3 = Int.random(in: 1...6)
        dice = [d1, d2, d3]
        let sum = d1 + d2 + d3
        let outcome = sum >= 11 ? "TÀI" : "XỈU"

        if let side = currentBetSide, currentBetAmount > 0 {
            if side == outcome {
                let win = currentBetAmount * 2
                store.adjustBalance(delta: win, description: "Thắng Đỏ Đen (\(outcome))", type: "doden_win")
                lastResult = "🎉 THẮNG +\(Int(win)) Coin (\(outcome) - \(sum))"
                if win >= 50_000_000, let name = store.currentUser?.displayName {
                    store.postDoDenAnnouncement("\(name) vừa thắng lớn \(Int(win)) Coin tại Đỏ Đen!")
                }
            } else {
                lastResult = "😢 Thua \(Int(currentBetAmount)) Coin (Ra \(outcome) - \(sum))"
            }
            betHistory.insert("\(outcome) (\(sum)) — \(lastResult)", at: 0)
            currentBetSide = nil
            currentBetAmount = 0
        } else {
            betHistory.insert("\(outcome) (\(sum))", at: 0)
        }
    }
}

struct TienLenGameView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var roomName = ""
    @State private var maxPlayers = 4
    @State private var botCount = 3
    @State private var betText = "10000"
    @State private var inMatch = false
    @State private var playerHand: [Int32] = []
    @State private var selectedCards: Set<Int32> = []
    @State private var tableCards: [Int32] = []
    @State private var matchLog = "Sẵn sàng đánh bài Tiến Lên Miền Nam (Rust AI Engine)!"

    var body: some View {
        ScrollView {
            VStack(spacing: 12) {
                if !inMatch {
                    VStack(alignment: .leading, spacing: 10) {
                        Text("Tạo phòng Tiến Lên Miền Nam").font(.headline)
                        TextField("Tên phòng", text: $roomName)
                            .padding(8).background(Color(UIColor.secondarySystemBackground)).cornerRadius(8)
                        Stepper("Số người chơi: \(maxPlayers)", value: $maxPlayers, in: 2...4)
                        Stepper("Số Bot (Rust AI): \(botCount)", value: $botCount, in: 1...(maxPlayers - 1))
                        TextField("Tiền cược (Coin)", text: $betText)
                            .keyboardType(.numberPad)
                            .padding(8).background(Color(UIColor.secondarySystemBackground)).cornerRadius(8)
                        HStack {
                            Button("Tạo & Chơi ngay") {
                                let bet = Double(betText) ?? 10000
                                store.createTienLenRoom(name: roomName, maxPlayers: maxPlayers, botCount: botCount, betAmount: bet)
                                startQuickMatch()
                            }
                            .frame(maxWidth: .infinity).padding(10)
                            .background(Color.green).foregroundColor(.white).cornerRadius(8)
                        }
                        Text("Chia thưởng 4 hạng: Nhất +70% | Nhì +30% | Ba -50% | Bét -100%")
                            .font(.caption2).foregroundColor(.secondary)
                    }
                    .padding(14).background(Color(UIColor.systemBackground)).cornerRadius(12)

                    VStack(alignment: .leading, spacing: 8) {
                        Text("Phòng đang mở (\(store.tienLenRooms.count))").font(.subheadline.bold())
                        ForEach(store.tienLenRooms) { room in
                            HStack {
                                VStack(alignment: .leading) {
                                    Text(room.name).font(.subheadline.bold())
                                    Text("Cược: \(Int(room.betAmount)) Coin • \(room.players.count)/\(room.maxPlayers) người • \(room.botCount) Bot")
                                        .font(.caption).foregroundColor(.secondary)
                                }
                                Spacer()
                                Button("Vào") { startQuickMatch() }
                                    .font(.caption.bold())
                                    .padding(.horizontal, 12).padding(.vertical, 6)
                                    .background(Color.blue).foregroundColor(.white).cornerRadius(8)
                            }
                            .padding(10).background(Color(UIColor.secondarySystemBackground)).cornerRadius(8)
                        }
                    }
                    .padding(14).background(Color(UIColor.systemBackground)).cornerRadius(12)
                } else {
                    VStack(spacing: 12) {
                        HStack {
                            Text("Bàn Tiến Lên (Rust AI)").font(.headline)
                            Spacer()
                            Button("Rời bàn") { inMatch = false }
                                .font(.caption.bold()).foregroundColor(.red)
                        }
                        Text(matchLog).font(.caption).foregroundColor(.secondary)

                        VStack(spacing: 6) {
                            Text("Bài trên bàn:").font(.caption.bold())
                            Text(tableCards.isEmpty ? "Trống (Lượt tự do)" : tableCards.map(cardLabel).joined(separator: " "))
                                .font(.title3.bold())
                        }
                        .padding(14).frame(maxWidth: .infinity)
                        .background(Color.green.opacity(0.15)).cornerRadius(12)

                        Text("Bài của bạn (\(playerHand.count) lá):").font(.caption.bold())
                        LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 6), count: 5), spacing: 6) {
                            ForEach(playerHand, id: \.self) { card in
                                let picked = selectedCards.contains(card)
                                Button(action: {
                                    if picked { selectedCards.remove(card) } else { selectedCards.insert(card) }
                                }) {
                                    Text(cardLabel(card))
                                        .font(.caption.bold())
                                        .frame(maxWidth: .infinity).padding(.vertical, 10)
                                        .background(picked ? Color.blue : Color(UIColor.secondarySystemBackground))
                                        .foregroundColor(picked ? .white : (card % 4 >= 2 ? .red : .primary))
                                        .cornerRadius(8)
                                }
                            }
                        }

                        HStack(spacing: 12) {
                            Button("Đánh bài") { playSelectedCards() }
                                .frame(maxWidth: .infinity).padding(10)
                                .background(Color.blue).foregroundColor(.white).cornerRadius(8)
                            Button("Bỏ lượt") { passTurn() }
                                .frame(maxWidth: .infinity).padding(10)
                                .background(Color.gray).foregroundColor(.white).cornerRadius(8)
                        }
                    }
                    .padding(14).background(Color(UIColor.systemBackground)).cornerRadius(12)
                }
            }
            .padding(12)
        }
    }

    private func startQuickMatch() {
        var deck = Array(Int32(0)..<Int32(52))
        deck.shuffle()
        playerHand = Array(deck.prefix(13)).sorted()
        selectedCards.removeAll()
        tableCards = []
        matchLog = "Ván mới bắt đầu! Chọn bài để đánh."
        inMatch = true
    }

    private func playSelectedCards() {
        let play = Array(selectedCards).sorted()
        guard !play.isEmpty else { return }
        if !RustBridge.tienLenCanBeat(play: play, table: tableCards) {
            matchLog = "❌ Bộ bài không hợp lệ hoặc nhỏ hơn bài trên bàn!"
            return
        }
        playerHand.removeAll { selectedCards.contains($0) }
        selectedCards.removeAll()
        tableCards = play
        if playerHand.isEmpty {
            let bet = Double(betText) ?? 10000
            let prize = bet * Double(maxPlayers) * 0.70
            store.adjustBalance(delta: prize, description: "Về Nhất Tiến Lên Miền Nam", type: "tienlen_win")
            matchLog = "🏆 Bạn đã về Nhất! Nhận +\(Int(prize)) Coin!"
            return
        }
        let botHand = Array(Int32(0)..<Int32(52)).filter { !playerHand.contains($0) && !tableCards.contains($0) }.prefix(8)
        let botMove = RustBridge.tienLenChooseBotMove(hand: Array(botHand), table: tableCards)
        if botMove.isEmpty {
            matchLog = "🤖 Bot bỏ lượt! Bạn được đánh tự do."
            tableCards = []
        } else {
            tableCards = botMove
            matchLog = "🤖 Bot đánh: \(botMove.map(cardLabel).joined(separator: " "))"
        }
    }

    private func passTurn() {
        tableCards = []
        selectedCards.removeAll()
        matchLog = "Bạn bỏ lượt. Bắt đầu vòng mới!"
    }

    private func cardLabel(_ id: Int32) -> String {
        let ranks = ["3","4","5","6","7","8","9","10","J","Q","K","A","2"]
        let suits = ["♠","♣","♦","♥"]
        let r = Int(id) / 4
        let s = Int(id) % 4
        return "\(ranks[min(max(r, 0), 12)])\(suits[min(max(s, 0), 3)])"
    }
}

// MARK: - 8. Community Groups, Fanpages, Reels, Voucher, Saved, Admin

struct CommunityGroupsScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var name = ""
    @State private var desc = ""

    var body: some View {
        List {
            Section(header: Text("Tạo hội nhóm mới")) {
                TextField("Tên hội nhóm", text: $name)
                TextField("Mô tả ngắn", text: $desc)
                Button("Tạo nhóm") {
                    store.createCommunityGroup(name: name, description: desc, category: "Cộng đồng")
                    name = ""; desc = ""
                }
            }
            Section(header: Text("Danh sách Hội nhóm (\(store.groups.count))")) {
                ForEach(store.groups) { g in
                    let joined = store.currentUser.map { g.members.contains($0.id) } ?? false
                    HStack {
                        VStack(alignment: .leading) {
                            Text(g.name).font(.headline)
                            Text("\(g.members.count) thành viên • \(g.description)").font(.caption).foregroundColor(.secondary)
                        }
                        Spacer()
                        Button(joined ? "Đã tham gia" : "Tham gia") {
                            store.toggleJoinGroup(g)
                        }
                        .font(.caption.bold())
                        .padding(.horizontal, 10).padding(.vertical, 6)
                        .background(joined ? Color.gray.opacity(0.2) : Color.blue)
                        .foregroundColor(joined ? .primary : .white)
                        .cornerRadius(8)
                    }
                }
            }
        }
        .listStyle(.insetGrouped)
    }
}

struct FanpagesScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var name = ""
    @State private var desc = ""

    var body: some View {
        List {
            Section(header: Text("Tạo Fanpage mới")) {
                TextField("Tên Fanpage", text: $name)
                TextField("Giới thiệu", text: $desc)
                Button("Tạo Fanpage") {
                    store.createFanpage(name: name, category: "Cộng đồng", description: desc)
                    name = ""; desc = ""
                }
            }
            Section(header: Text("Fanpages (\(store.fanpages.count))")) {
                ForEach(store.fanpages) { p in
                    VStack(alignment: .leading, spacing: 4) {
                        Text(p.name).font(.headline)
                        Text("\(p.category) • \(p.followers.count) người theo dõi").font(.caption).foregroundColor(.secondary)
                        if !p.description.isEmpty {
                            Text(p.description).font(.footnote)
                        }
                    }
                }
            }
        }
        .listStyle(.insetGrouped)
    }
}

struct ReelsScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    var body: some View {
        ScrollView {
            VStack(spacing: 12) {
                ForEach(store.posts.prefix(10)) { p in
                    VStack(alignment: .leading, spacing: 8) {
                        Label(p.authorName, systemImage: "play.circle.fill")
                            .font(.headline)
                            .foregroundColor(.white)
                        Text(p.content)
                            .font(.body)
                            .foregroundColor(.white.opacity(0.95))
                    }
                    .padding(20)
                    .frame(maxWidth: .infinity, minHeight: 160, alignment: .bottomLeading)
                    .background(LinearGradient(colors: [.purple, .blue], startPoint: .topLeading, endPoint: .bottomTrailing))
                    .cornerRadius(16)
                }
            }
            .padding(12)
        }
    }
}

struct VoucherScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var code = ""
    @State private var resultMsg = ""

    var body: some View {
        Form {
            Section(header: Text("Nhập mã Voucher nhận Coin")) {
                TextField("Nhập mã (VD: CHATONLINE2026)", text: $code)
                    .textInputAutocapitalization(.characters)
                Button("Đổi mã ngay") {
                    store.redeemVoucher(code: code) { _, msg in
                        resultMsg = msg
                    }
                }
                if !resultMsg.isEmpty {
                    Text(resultMsg).font(.footnote).foregroundColor(.blue)
                }
            }
        }
    }
}

struct SavedPostsScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    var saved: [SocialPost] {
        store.posts.filter { store.savedPostIds.contains($0.id) }
    }
    var body: some View {
        ScrollView {
            VStack(spacing: 12) {
                if saved.isEmpty {
                    Text("Bạn chưa lưu bài viết nào.").foregroundColor(.secondary).padding(32)
                } else {
                    ForEach(saved) { p in PostCardView(post: p) }
                }
            }
            .padding(12)
        }
    }
}

struct AdminPanelScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var announcementInput = ""

    var body: some View {
        List {
            Section(header: Text("Thông báo toàn hệ thống")) {
                TextField("Nhập nội dung thông báo...", text: $announcementInput)
                HStack {
                    Button("Phát thông báo") {
                        store.updateSystemAnnouncement(announcementInput)
                    }
                    Spacer()
                    Button("Xoá thông báo", role: .destructive) {
                        announcementInput = ""
                        store.updateSystemAnnouncement("")
                    }
                }
            }
            Section(header: Text("Quản lý người dùng (\(store.allUsers.count))")) {
                ForEach(store.allUsers) { u in
                    HStack {
                        VStack(alignment: .leading) {
                            Text("\(u.displayName) (@\(u.username))").font(.subheadline.bold())
                            Text("Role: \(u.role) • \(u.isBanned ? "Bị khoá" : "Hoạt động")")
                                .font(.caption).foregroundColor(u.isBanned ? .red : .secondary)
                        }
                        Spacer()
                        Button(u.isVerified ? "Bỏ tích" : "Tích xanh") {
                            store.toggleVerifyUser(u)
                        }.font(.caption)
                        Button(u.isBanned ? "Mở khoá" : "Khoá") {
                            store.toggleBanUser(u)
                        }.font(.caption).foregroundColor(.red)
                    }
                }
            }
        }
        .listStyle(.insetGrouped)
        .onAppear { announcementInput = store.systemAnnouncement }
    }
}
