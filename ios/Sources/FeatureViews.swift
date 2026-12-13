import SwiftUI

struct FeedTabView: View {
    @EnvironmentObject var app: AppState
    @State private var posts: [FsDoc] = []
    @State private var newContent = ""

    var body: some View {
        ScrollView {
            VStack(spacing: 10) {
                VStack(spacing: 8) {
                    TextField("Bạn đang nghĩ gì?", text: $newContent)
                        .textFieldStyle(.roundedBorder)
                    Button("Đăng bài viết") { Task { await createPost() } }
                        .buttonStyle(.borderedProminent)
                }
                .padding().background(Color(.secondarySystemBackground)).cornerRadius(14)

                ForEach(posts) { p in
                    VStack(alignment: .leading, spacing: 8) {
                        HStack {
                            Text(p.str("authorName")).font(.headline)
                            Spacer()
                            Text("👍 \(p.strArr("likedBy").count + Int(p.num("boostedLikes")))").font(.caption).foregroundColor(.secondary)
                        }
                        Text(p.str("content")).font(.body)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .padding().background(Color(.secondarySystemBackground)).cornerRadius(14)
                }
            }
            .padding()
        }
        .task { posts = await FirestoreClient.shared.listDocs("social_posts", limit: 25) }
        .refreshable { posts = await FirestoreClient.shared.listDocs("social_posts", limit: 25) }
    }

    private func createPost() async {
        guard let u = app.user, !u.isGuest else { app.toast("Hãy đăng nhập để đăng bài!"); return }
        let txt = newContent.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !txt.isEmpty else { return }
        let now = FirestoreClient.nowMs()
        try? await FirestoreClient.shared.setDoc("social_posts/p_\(now)_\(Int.random(in: 100...999))", fields: [
            "authorId": u.id, "authorName": u.displayName, "authorAvatar": u.avatarUrl,
            "content": txt, "imageUrl": "", "likedBy": [], "boostedLikes": Int64(0),
            "commentCount": Int64(0), "shareCount": Int64(0), "timestamp": now
        ])
        newContent = ""
        posts = await FirestoreClient.shared.listDocs("social_posts", limit: 25)
    }
}

struct ChatTabView: View {
    @EnvironmentObject var app: AppState
    @State private var msgs: [FsDoc] = []
    @State private var text = ""

    var body: some View {
        VStack(spacing: 0) {
            ScrollView {
                LazyVStack(alignment: .leading, spacing: 8) {
                    ForEach(msgs.reversed()) { m in
                        let mine = m.str("senderId") == app.user?.id
                        VStack(alignment: .leading, spacing: 2) {
                            Text(m.str("senderName")).font(.caption.bold()).foregroundColor(mine ? .white.opacity(0.85) : .secondary)
                            Text(m.str("content")).foregroundColor(mine ? .white : .primary)
                        }
                        .padding(10)
                        .background(mine ? Color.blue : Color(.secondarySystemBackground))
                        .cornerRadius(12)
                        .frame(maxWidth: .infinity, alignment: mine ? .trailing : .leading)
                    }
                }
                .padding()
            }
            HStack {
                TextField("Nhập tin nhắn...", text: $text).textFieldStyle(.roundedBorder)
                Button("Gửi") { Task { await send() } }.buttonStyle(.borderedProminent)
            }
            .padding()
        }
        .task { msgs = await FirestoreClient.shared.listDocs("global_chat", limit: 35) }
    }

    private func send() async {
        guard let u = app.user else { return }
        let clean = text.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !clean.isEmpty else { return }
        let now = FirestoreClient.nowMs()
        try? await FirestoreClient.shared.setDoc("global_chat/m_\(now)_\(Int.random(in: 100...999))", fields: [
            "senderId": u.id, "senderName": u.displayName, "senderAvatar": u.avatarUrl,
            "senderRole": u.role, "content": clean, "imageUrl": "", "reactions": [:],
            "pollQuestion": "", "pollOptions": [], "timestamp": now, "isPinned": false
        ])
        text = ""
        msgs = await FirestoreClient.shared.listDocs("global_chat", limit: 35)
    }
}

struct NotificationsTabView: View {
    @EnvironmentObject var app: AppState
    @State private var notifs: [FsDoc] = []

    var body: some View {
        List(notifs) { n in
            VStack(alignment: .leading, spacing: 4) {
                Text(n.str("title")).font(.headline)
                Text(n.str("body")).font(.subheadline).foregroundColor(.secondary)
            }
        }
        .overlay { if notifs.isEmpty { Text("Chưa có thông báo mới.").foregroundColor(.secondary) } }
        .task {
            if let uid = app.user?.id {
                notifs = await FirestoreClient.shared.listDocs("users/\(uid)/notifications", limit: 25)
            }
        }
    }
}

struct DonateTabView: View {
    private let qrUrl = URL(string: "https://img.vietqr.io/image/VCB-1028379177-compact2.png?addInfo=UNG%20HO%20CHAT%20ONLINE&accountName=HO%20NGOC%20NAM")!

    var body: some View {
        ScrollView {
            VStack(spacing: 14) {
                Text("❤️ Ủng hộ phát triển ứng dụng").font(.title3.bold())
                AsyncImage(url: qrUrl) { img in
                    img.resizable().scaledToFit()
                } placeholder: { ProgressView() }
                .frame(maxWidth: 280).cornerRadius(14)
                Text("Vietcombank • STK: 1028379177 • HO NGOC NAM").font(.subheadline.bold())
                Button("Mở App Vietcombank") {
                    if let url = URL(string: "vietcombank://") { UIApplication.shared.open(url) }
                }
                .buttonStyle(.borderedProminent).tint(.green)
            }
            .padding()
        }
    }
}

struct SettingsTabView: View {
    @EnvironmentObject var app: AppState
    @State private var totpSecret = ""
    @State private var totpCode = ""

    var body: some View {
        Form {
            Section("Thông tin tài khoản") {
                Text("Tên: \(app.user?.displayName ?? "")")
                Text("Username: @\(app.user?.username ?? "")")
                Text("Engine: \(RustBridge.engineVersion())").font(.caption).foregroundColor(.secondary)
            }
            Section("Xác thực 2FA TOTP (Native Rust)") {
                TextField("Secret Base32", text: $totpSecret).textInputAutocapitalization(.characters)
                TextField("Mã 6 chữ số", text: $totpCode).keyboardType(.numberPad)
                Button("Kiểm tra 2FA bằng Rust") {
                    let ok = RustBridge.verifyTotp(secret: totpSecret, code: totpCode)
                    app.toast(ok ? "✅ Mã 2FA hợp lệ!" : "❌ Mã 2FA không hợp lệ!")
                }
            }
            Section {
                Button("Đăng xuất", role: .destructive) { app.setSession(nil) }
            }
        }
    }
}

struct ProfileTabView: View {
    @EnvironmentObject var app: AppState
    var body: some View {
        ScrollView {
            VStack(spacing: 12) {
                Circle().fill(Color.blue.gradient).frame(width: 80, height: 80)
                    .overlay(Text(String((app.user?.displayName ?? "U").prefix(1))).font(.largeTitle.bold()).foregroundColor(.white))
                Text(app.user?.displayName ?? "").font(.title2.bold())
                Text("@\(app.user?.username ?? "") • \(app.user?.role ?? "")").foregroundColor(.secondary)
                Text("Số dư: \(FirestoreClient.formatCoin(app.balanceCoin))").font(.headline).foregroundColor(.orange)
            }
            .padding(.top, 24)
        }
    }
}

struct AdminTabView: View {
    @EnvironmentObject var app: AppState
    @State private var users: [FsDoc] = []

    var body: some View {
        List(users) { u in
            VStack(alignment: .leading) {
                Text("\(u.str("displayName")) (@\(u.str("username")))").font(.headline)
                Text("Role: \(u.str("role")) • Banned: \(u.flag("isBanned") ? "YES" : "NO")").font(.caption).foregroundColor(.secondary)
            }
        }
        .task { users = await FirestoreClient.shared.listDocs("users", limit: 40) }
    }
}

struct OrdersPaymentsView: View {
    @EnvironmentObject var app: AppState
    @State private var toUser = ""
    @State private var amountText = "10000"
    @State private var note = ""
    @State private var txs: [FsDoc] = []

    var body: some View {
        Form {
            Section {
                Text("⚠️ Cảnh báo: đây là tiền ảo không liên quan đến tiền thật, nếu mất tiền chúng tôi không chịu trách nhiệm.")
                    .font(.caption.bold()).foregroundColor(.orange)
                Text("Số dư hiện tại: \(FirestoreClient.formatCoin(app.balanceCoin))").font(.title3.bold())
            }
            Section("Chuyển Coin nội bộ") {
                TextField("Username người nhận", text: $toUser).textInputAutocapitalization(.never)
                TextField("Số Coin", text: $amountText).keyboardType(.numberPad)
                TextField("Lời nhắn", text: $note)
                Button("Xác nhận chuyển Coin") { Task { await transfer() } }
            }
            Section("Lịch sử giao dịch") {
                ForEach(txs) { tx in
                    HStack {
                        VStack(alignment: .leading) {
                            Text(tx.str("title")).font(.subheadline.bold())
                            Text(tx.str("note")).font(.caption).foregroundColor(.secondary)
                        }
                        Spacer()
                        let amt = tx.num("amountVnd")
                        Text("\(amt >= 0 ? "+" : "")\(FirestoreClient.formatCoin(amt))")
                            .font(.caption.bold())
                            .foregroundColor(amt >= 0 ? .green : .red)
                    }
                }
            }
        }
        .navigationTitle("Đơn hàng & Thanh toán")
        .task {
            await app.refreshWallet()
            if let uid = app.user?.id {
                txs = await FirestoreClient.shared.queryEq("wallet_transactions", field: "userId", value: uid)
            }
        }
    }

    private func transfer() async {
        guard let amt = Int64(amountText), amt > 0 else { app.toast("Số Coin không hợp lệ!"); return }
        let target = toUser.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let found = await FirestoreClient.shared.queryEq("users", field: "username", value: target)
        guard let doc = found.first, let me = app.user else { app.toast("Không tìm thấy @\(target)!"); return }
        do {
            try await app.adjustBalance(delta: -amt, type: "TRANSFER_OUT", title: "Chuyển Coin cho @\(target)", note: note)
            let now = FirestoreClient.nowMs()
            let cur = (await FirestoreClient.shared.getDoc("user_wallets/\(doc.id)"))?.num("balanceVnd") ?? 0
            try await FirestoreClient.shared.patchDoc("user_wallets/\(doc.id)", fields: ["balanceVnd": cur + amt, "updatedAt": now])
            try? await FirestoreClient.shared.setDoc("wallet_transactions/tx_\(now)_\(Int.random(in: 1000...9999))", fields: [
                "userId": doc.id, "type": "TRANSFER_IN", "amountVnd": amt, "balanceAfterVnd": cur + amt,
                "debtAfterVnd": Int64(0), "title": "Nhận Coin từ \(me.displayName)", "note": note,
                "actorName": me.displayName, "timestamp": now
            ])
            app.toast("Đã chuyển \(FirestoreClient.formatCoin(amt)) cho @\(target)!")
            txs = await FirestoreClient.shared.queryEq("wallet_transactions", field: "userId", value: me.id)
        } catch {
            app.toast(error.localizedDescription)
        }
    }
}

struct VoucherRedeemView: View {
    @EnvironmentObject var app: AppState
    @State private var code = ""

    var body: some View {
        Form {
            TextField("Nhập mã Voucher", text: $code).textInputAutocapitalization(.characters)
            Button("Áp dụng Voucher") { Task { await redeem() } }
        }
        .navigationTitle("Nhập Voucher")
    }

    private func redeem() async {
        let c = code.trimmingCharacters(in: .whitespacesAndNewlines).uppercased()
        guard let u = app.user, !u.isGuest, !c.isEmpty else { return }
        guard let v = await FirestoreClient.shared.getDoc("vouchers/\(c)"), v.flag("isActive") else {
            app.toast("Mã Voucher không hợp lệ hoặc đã hết hạn!")
            return
        }
        var used = v.strArr("usedByUserIds")
        if used.contains(u.id) { app.toast("Bạn đã dùng mã này rồi!"); return }
        used.append(u.id)
        try? await FirestoreClient.shared.patchDoc("vouchers/\(c)", fields: ["usedByUserIds": used])
        let val = v.num("value")
        try? await app.adjustBalance(delta: val, type: "VOUCHER", title: "Nhập Voucher \(c)", note: v.str("description"))
        app.toast("Nhận thành công +\(FirestoreClient.formatCoin(val))!")
    }
}

struct GamesHubView: View {
    @EnvironmentObject var app: AppState
    @State private var betStr = "10000"
    @State private var resultText = "Chờ mở bát 20 giây..."

    var body: some View {
        Form {
            Section("🎲 Đỏ Đen (Tài Xỉu 20s)") {
                Text(resultText).font(.headline)
                TextField("Số Coin cược", text: $betStr).keyboardType(.numberPad)
                HStack {
                    Button("🔴 Cược TÀI") { Task { await playDoDen("TAI") } }.buttonStyle(.borderedProminent).tint(.red)
                    Button("⚫ Cược XỈU") { Task { await playDoDen("XIU") } }.buttonStyle(.borderedProminent).tint(.gray)
                }
            }
            Section("🃏 Tiến Lên Miền Nam (Rust AI)") {
                Text("Engine bài Tiến Lên chạy trực tiếp trên Rust Native (`libchat_online_rust.a`).")
                    .font(.caption).foregroundColor(.secondary)
                Button("Chạy thử AI Bot Tiến Lên (Rust)") {
                    let mv = RustBridge.tienLenChooseBotMove(hand: [0, 4, 8, 12, 16], table: [1])
                    app.toast("Rust Bot AI chọn đánh: \(mv.count) lá (id: \(mv))")
                }
            }
        }
        .navigationTitle("Trò chơi")
    }

    private func playDoDen(_ side: String) async {
        guard let amt = Int64(betStr), amt > 0 else { return }
        let d1 = Int.random(in: 1...6), d2 = Int.random(in: 1...6), d3 = Int.random(in: 1...6)
        let sum = d1 + d2 + d3
        let isTai = sum >= 11
        let won = (side == "TAI" && isTai) || (side == "XIU" && !isTai)
        do {
            try await app.adjustBalance(delta: won ? amt : -amt, type: won ? "GAME_WIN" : "GAME_BET", title: "Đỏ Đen (\(side))", note: "\(d1)-\(d2)-\(d3) = \(sum)")
            resultText = "Xí ngầu: \(d1)-\(d2)-\(d3) (\(sum) - \(isTai ? "TÀI" : "XỈU")) • \(won ? "THẮNG!" : "THUA!")"
        } catch {
            app.toast(error.localizedDescription)
        }
    }
}

struct CommunityGroupsView: View {
    @State private var groups: [FsDoc] = []
    var body: some View {
        List(groups) { g in
            VStack(alignment: .leading) {
                Text("\(g.str("coverEmoji")) \(g.str("name"))").font(.headline)
                Text(g.str("description")).font(.caption).foregroundColor(.secondary)
            }
        }
        .navigationTitle("Hội nhóm cộng đồng")
        .task { groups = await FirestoreClient.shared.listDocs("community_groups", limit: 30) }
    }
}

struct FanpagesView: View {
    @State private var pages: [FsDoc] = []
    var body: some View {
        List(pages) { p in
            VStack(alignment: .leading) {
                Text("🚩 \(p.str("name"))").font(.headline)
                Text(p.str("category")).font(.caption).foregroundColor(.secondary)
            }
        }
        .navigationTitle("Trang & Quảng cáo")
        .task { pages = await FirestoreClient.shared.listDocs("fanpages", limit: 30) }
    }
}
