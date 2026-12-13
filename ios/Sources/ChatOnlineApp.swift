import SwiftUI

@main
struct ChatOnlineRustApp: App {
    @StateObject private var app = AppState()

    var body: some Scene {
        WindowGroup {
            Group {
                if app.user == nil {
                    AuthScreenView()
                } else {
                    MainScaffoldView()
                }
            }
            .environmentObject(app)
            .preferredColorScheme(app.isDark ? .dark : .light)
            .overlay(alignment: .bottom) {
                if let msg = app.toastMessage {
                    Text(msg)
                        .font(.subheadline.bold())
                        .foregroundColor(.white)
                        .padding(.horizontal, 16)
                        .padding(.vertical, 10)
                        .background(Color.black.opacity(0.85))
                        .cornerRadius(14)
                        .padding(.bottom, 24)
                }
            }
        }
    }
}

struct AuthScreenView: View {
    @EnvironmentObject var app: AppState
    @State private var isRegister = false
    @State private var username = ""
    @State private var displayName = ""
    @State private var email = ""
    @State private var password = ""
    @State private var otpCode = ""
    @State private var otpSent = false
    @State private var busy = false

    var body: some View {
        ZStack {
            LinearGradient(colors: [Color(red: 0.93, green: 0.95, blue: 1.0), Color(red: 0.94, green: 0.99, blue: 0.98), Color(red: 0.97, green: 0.98, blue: 0.99)], startPoint: .top, endPoint: .bottom)
                .ignoresSafeArea()
            ScrollView {
                VStack(spacing: 16) {
                    Spacer(minLength: 30)
                    ZStack {
                        Circle().fill(Color.indigo.opacity(0.14)).frame(width: 76, height: 76)
                        Image(systemName: "bubble.left.and.bubble.right.fill")
                            .font(.system(size: 34))
                            .foregroundColor(.indigo)
                    }
                    Text("Chat Online").font(.system(size: 28, weight: .heavy)).foregroundColor(Color(red: 0.06, green: 0.09, blue: 0.16))
                    Text("Mạng xã hội & Trò chuyện cộng đồng trực tuyến")
                        .font(.footnote).foregroundColor(.gray)

                    VStack(spacing: 12) {
                        Picker("", selection: $isRegister) {
                            Text("Đăng nhập").tag(false)
                            Text("Đăng ký mới").tag(true)
                        }
                        .pickerStyle(.segmented)

                        if isRegister {
                            TextField("Tên hiển thị", text: $displayName).textFieldStyle(.roundedBorder)
                            TextField("Email nhận mã xác nhận (bắt buộc)", text: $email)
                                .textInputAutocapitalization(.never)
                                .keyboardType(.emailAddress)
                                .textFieldStyle(.roundedBorder)
                        }
                        TextField("Tên đăng nhập", text: $username)
                            .textInputAutocapitalization(.never)
                            .textFieldStyle(.roundedBorder)
                        SecureField("Mật khẩu", text: $password).textFieldStyle(.roundedBorder)

                        if isRegister {
                            Button(busy ? "Đang gửi..." : "Gửi mã xác nhận về Email") {
                                Task { await sendOtp() }
                            }
                            .buttonStyle(.borderedProminent).tint(.orange).disabled(busy)

                            if otpSent {
                                TextField("Nhập mã OTP 6 chữ số", text: $otpCode)
                                    .keyboardType(.numberPad)
                                    .textFieldStyle(.roundedBorder)
                                Button(busy ? "Đang đăng ký..." : "Hoàn tất đăng ký") {
                                    Task { await doRegister() }
                                }
                                .buttonStyle(.borderedProminent).tint(.indigo).disabled(busy)
                            }
                        } else {
                            Button(busy ? "Đang đăng nhập..." : "Đăng nhập") {
                                Task { await doLogin() }
                            }
                            .buttonStyle(.borderedProminent).tint(.indigo).disabled(busy)
                        }

                        Divider()
                        Button("Vào nhanh bằng chế độ Khách (Guest)") {
                            app.setSession(UserSession(id: "guest_ios", username: "guest", displayName: "Khách (Guest)", email: "", role: "GUEST", avatarUrl: "😀", isGuest: true))
                        }
                        .buttonStyle(.bordered).tint(.green)
                    }
                    .padding(20)
                    .background(Color.white)
                    .cornerRadius(22)
                    .shadow(color: .black.opacity(0.08), radius: 12, y: 4)
                    .padding(.horizontal, 20)
                }
            }
        }
    }

    private func sendOtp() async {
        let clean = email.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard clean.contains("@"), clean.contains(".") else { app.toast("Email không hợp lệ!"); return }
        busy = true
        defer { busy = false }
        let code = String(Int.random(in: 100000...999999))
        let hash = FirestoreClient.sha256("register:\(clean):\(code)")
        let docId = "register_" + clean.map { $0.isLetter || $0.isNumber ? $0 : "_" }
        let now = FirestoreClient.nowMs()
        do {
            try await FirestoreClient.shared.setDoc("email_otp_codes/\(docId)", fields: [
                "email": clean, "purpose": "register", "otpHash": hash,
                "expiresAt": now + 300_000, "used": false, "createdAt": now
            ])
            let res = await Task.detached {
                RustBridge.sendOtpEmail(to: clean, code: code, purpose: "register", recipientName: displayName)
            }.value
            switch res {
            case .success:
                otpSent = true
                app.toast("Đã gửi mã OTP 6 số tới \(clean)!")
            case .failure(let err):
                app.toast("Lỗi gửi Email: \(err.localizedDescription)")
            }
        } catch {
            app.toast("Lỗi Firestore: \(error.localizedDescription)")
        }
    }

    private func doRegister() async {
        let uname = username.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let clean = email.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard uname.count >= 3, password.count >= 6 else { app.toast("Tên đăng nhập >= 3 ký tự, mật khẩu >= 6 ký tự!"); return }
        busy = true
        defer { busy = false }
        let docId = "register_" + clean.map { $0.isLetter || $0.isNumber ? $0 : "_" }
        guard let otpDoc = await FirestoreClient.shared.getDoc("email_otp_codes/\(docId)"),
              otpDoc.str("otpHash") == FirestoreClient.sha256("register:\(clean):\(otpCode.trimmingCharacters(in: .whitespaces))") else {
            app.toast("Mã OTP không chính xác!")
            return
        }
        let existing = await FirestoreClient.shared.queryEq("users", field: "username", value: uname)
        if !existing.isEmpty { app.toast("Tên đăng nhập đã tồn tại!"); return }
        let uid = "u_\(FirestoreClient.nowMs())_\(Int.random(in: 1000...9999))"
        let role = uname == "admin" ? "ADMIN" : "USER"
        let dname = displayName.isEmpty ? uname : displayName
        let now = FirestoreClient.nowMs()
        do {
            try await FirestoreClient.shared.setDoc("users/\(uid)", fields: [
                "username": uname, "passwordHash": FirestoreClient.sha256(password),
                "displayName": dname, "email": clean, "emailVerified": true,
                "avatarUrl": "😀", "bio": "", "role": role, "isBanned": false,
                "isChatBanned": false, "friendIds": [], "followerIds": [],
                "blockedIds": [], "bookmarkedPostIds": [], "lastActive": now, "createdAt": now
            ])
            app.setSession(UserSession(id: uid, username: uname, displayName: dname, email: clean, role: role, avatarUrl: "😀", isGuest: false))
            app.toast("Đăng ký thành công!")
        } catch {
            app.toast("Lỗi đăng ký: \(error.localizedDescription)")
        }
    }

    private func doLogin() async {
        let uname = username.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard !uname.isEmpty, !password.isEmpty else { app.toast("Nhập đầy đủ thông tin!"); return }
        busy = true
        defer { busy = false }
        let docs = await FirestoreClient.shared.queryEq("users", field: "username", value: uname)
        guard let doc = docs.first else { app.toast("Tài khoản không tồn tại!"); return }
        if doc.flag("isBanned") { app.toast("Tài khoản đã bị khóa!"); return }
        let stored = doc.str("passwordHash")
        if stored != FirestoreClient.sha256(password) && stored != password {
            app.toast("Mật khẩu không chính xác!")
            return
        }
        app.setSession(UserSession(
            id: doc.id, username: doc.str("username"), displayName: doc.str("displayName"),
            email: doc.str("email"), role: doc.str("role"), avatarUrl: doc.str("avatarUrl"), isGuest: false
        ))
    }
}

struct MainScaffoldView: View {
    @EnvironmentObject var app: AppState
    @State private var showMenu = false
    @State private var activeSheet: String? = nil

    private let fbBlue = Color(red: 0.09, green: 0.47, blue: 0.95)

    var tabTitle: String {
        switch app.selectedTab {
        case "feed": return "Bảng tin"
        case "chat": return "Chat"
        case "notifications": return "Thông báo"
        case "donate": return "Donate"
        case "settings": return "Cài đặt"
        case "admin": return "Admin"
        case "profile": return "Cá nhân"
        default: return "Chat Online"
        }
    }

    var body: some View {
        VStack(spacing: 0) {
            // Row 1: [≡] [Title] [+] [🔍] [💬]
            HStack(spacing: 10) {
                Button { showMenu = true } label: {
                    Image(systemName: "line.3.horizontal").font(.title2.bold()).foregroundColor(.primary)
                }
                Text(tabTitle)
                    .font(.system(size: 26, weight: .heavy))
                    .foregroundColor(fbBlue)
                Spacer()
                Button { app.selectedTab = "feed" } label: {
                    Image(systemName: "plus.square").font(.title3).foregroundColor(.primary)
                }
                Button { app.selectedTab = "chat" } label: {
                    Image(systemName: "message.fill").font(.title3).foregroundColor(app.selectedTab == "chat" ? fbBlue : .primary)
                }
            }
            .padding(.horizontal, 14)
            .padding(.vertical, 8)

            // Row 2: Facebook-style Top Tab Bar
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 0) {
                    topTabBtn("feed", "house.fill")
                    topTabBtn("chat", "bubble.left.and.bubble.right.fill")
                    topTabBtn("notifications", "bell.fill")
                    topTabBtn("donate", "heart.fill")
                    topTabBtn("settings", "gearshape.fill")
                    if app.user?.role == "ADMIN" || app.user?.role == "COLLABORATOR" {
                        topTabBtn("admin", "shield.lefthalf.filled")
                    }
                    topTabBtn("profile", "person.crop.circle.fill")
                }
                .frame(minWidth: UIScreen.main.bounds.width)
            }
            Divider()

            // Content
            Group {
                switch app.selectedTab {
                case "feed": FeedTabView()
                case "chat": ChatTabView()
                case "notifications": NotificationsTabView()
                case "donate": DonateTabView()
                case "settings": SettingsTabView()
                case "admin": AdminTabView()
                case "profile": ProfileTabView()
                default: FeedTabView()
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .task { await app.refreshWallet() }
        .sheet(isPresented: $showMenu) {
            NavigationStack {
                List {
                    Button {
                        app.toggleTheme()
                        showMenu = false
                    } label: {
                        Label(app.isDark ? "Chuyển chế độ Sáng" : "Chuyển chế độ Tối", systemImage: app.isDark ? "sun.max.fill" : "moon.fill")
                    }
                    Button { showMenu = false; activeSheet = "orders" } label: {
                        Label("Đơn hàng và thanh toán (\(FirestoreClient.formatCoin(app.balanceCoin)))", systemImage: "wallet.pass.fill")
                    }
                    Button { showMenu = false; activeSheet = "voucher" } label: {
                        Label("Nhập Voucher", systemImage: "ticket.fill")
                    }
                    Button { showMenu = false; activeSheet = "games" } label: {
                        Label("Trò chơi (Đỏ Đen & Tiến Lên)", systemImage: "gamecontroller.fill")
                    }
                    Button { showMenu = false; activeSheet = "groups" } label: {
                        Label("Hội nhóm cộng đồng", systemImage: "person.3.fill")
                    }
                    Button { showMenu = false; activeSheet = "pages" } label: {
                        Label("Trang & Quảng cáo", systemImage: "flag.fill")
                    }
                    Button { showMenu = false; app.selectedTab = "settings" } label: {
                        Label("Cài đặt & Bảo mật (2FA)", systemImage: "lock.shield.fill")
                    }
                    Button(role: .destructive) {
                        showMenu = false
                        app.setSession(nil)
                    } label: {
                        Label("Đăng xuất (\(app.user?.displayName ?? ""))", systemImage: "rectangle.portrait.and.arrow.right")
                    }
                }
                .navigationTitle("Menu • v3.1-rust")
                .toolbar { Button("Đóng") { showMenu = false } }
            }
        }
        .sheet(item: Binding(
            get: { activeSheet.map { SheetIdent(id: $0) } },
            set: { activeSheet = $0?.id }
        )) { item in
            NavigationStack {
                Group {
                    switch item.id {
                    case "orders": OrdersPaymentsView()
                    case "voucher": VoucherRedeemView()
                    case "games": GamesHubView()
                    case "groups": CommunityGroupsView()
                    case "pages": FanpagesView()
                    default: EmptyView()
                    }
                }
                .toolbar { Button("Đóng") { activeSheet = nil } }
            }
        }
    }

    private func topTabBtn(_ id: String, _ icon: String) -> some View {
        Button { app.selectedTab = id } label: {
            VStack(spacing: 4) {
                Image(systemName: icon)
                    .font(.system(size: 19))
                    .foregroundColor(app.selectedTab == id ? fbBlue : .gray)
                Rectangle()
                    .fill(app.selectedTab == id ? fbBlue : .clear)
                    .frame(height: 3)
            }
            .frame(maxWidth: .infinity)
            .padding(.top, 8)
        }
    }
}

struct SheetIdent: Identifiable { let id: String }
