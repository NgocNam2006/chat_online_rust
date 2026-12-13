import SwiftUI

enum MainTab: String, CaseIterable {
    case feed, chat, notifications, donate, settings
    case orders, games, groups, fanpages, reels, voucher, saved, admin
}

@main
struct ChatOnlineRustApp: App {
    @StateObject private var store = FirebaseStore()

    var body: some Scene {
        WindowGroup {
            RootContainerView()
                .environmentObject(store)
                .preferredColorScheme(store.isDarkMode ? .dark : .light)
        }
    }
}

struct RootContainerView: View {
    @EnvironmentObject var store: FirebaseStore

    var body: some View {
        Group {
            if store.currentUser != nil {
                MainScaffoldView()
            } else {
                AuthScreenView()
            }
        }
        .onAppear {
            store.checkForUpdate { _ in }
        }
    }
}

// MARK: - Auth Screen (Login / Register / 2FA)

struct AuthScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var isRegister = false
    @State private var username = ""
    @State private var displayName = ""
    @State private var email = ""
    @State private var password = ""
    @State private var totpCode = ""
    @State private var requires2FA = false
    @State private var feedback = ""
    @State private var isError = false

    private let fbBlue = Color(red: 24/255, green: 119/255, blue: 242/255)

    var body: some View {
        ZStack {
            Color(UIColor.systemGroupedBackground).ignoresSafeArea()
            ScrollView {
                VStack(spacing: 20) {
                    Spacer(minLength: 32)
                    VStack(spacing: 8) {
                        Image(systemName: "bubble.left.and.bubble.right.fill")
                            .font(.system(size: 54))
                            .foregroundColor(fbBlue)
                        Text("Chat Online")
                            .font(.system(size: 32, weight: .bold))
                            .foregroundColor(fbBlue)
                        Text("Native iOS SwiftUI • \(RustBridge.engineVersion())")
                            .font(.caption)
                            .foregroundColor(.secondary)
                    }

                    VStack(spacing: 14) {
                        Picker("", selection: $isRegister) {
                            Text("Đăng nhập").tag(false)
                            Text("Đăng ký").tag(true)
                        }
                        .pickerStyle(.segmented)

                        TextField("Tên đăng nhập", text: $username)
                            .textInputAutocapitalization(.never)
                            .autocorrectionDisabled()
                            .padding(12)
                            .background(Color(UIColor.secondarySystemBackground))
                            .cornerRadius(10)

                        if isRegister {
                            TextField("Tên hiển thị", text: $displayName)
                                .padding(12)
                                .background(Color(UIColor.secondarySystemBackground))
                                .cornerRadius(10)
                            TextField("Email (tuỳ chọn)", text: $email)
                                .keyboardType(.emailAddress)
                                .textInputAutocapitalization(.never)
                                .padding(12)
                                .background(Color(UIColor.secondarySystemBackground))
                                .cornerRadius(10)
                        }

                        SecureField("Mật khẩu", text: $password)
                            .padding(12)
                            .background(Color(UIColor.secondarySystemBackground))
                            .cornerRadius(10)

                        if requires2FA && !isRegister {
                            TextField("Mã xác thực 2FA (6 số)", text: $totpCode)
                                .keyboardType(.numberPad)
                                .padding(12)
                                .background(Color(UIColor.secondarySystemBackground))
                                .cornerRadius(10)
                        }

                        if !feedback.isEmpty {
                            Text(feedback)
                                .font(.footnote)
                                .foregroundColor(isError ? .red : .green)
                                .multilineTextAlignment(.center)
                        }

                        Button(action: submitAuth) {
                            HStack {
                                if store.isLoading {
                                    ProgressView().tint(.white)
                                }
                                Text(isRegister ? "Tạo tài khoản mới" : (requires2FA ? "Xác nhận 2FA" : "Đăng nhập"))
                                    .fontWeight(.semibold)
                            }
                            .frame(maxWidth: .infinity)
                            .padding(14)
                            .background(fbBlue)
                            .foregroundColor(.white)
                            .cornerRadius(10)
                        }
                        .disabled(store.isLoading)
                    }
                    .padding(20)
                    .background(Color(UIColor.systemBackground))
                    .cornerRadius(16)
                    .shadow(color: Color.black.opacity(0.06), radius: 8, y: 2)
                    .padding(.horizontal, 20)

                    Button(action: { store.toggleTheme() }) {
                        Label(store.isDarkMode ? "Chế độ Sáng" : "Chế độ Tối", systemImage: store.isDarkMode ? "sun.max.fill" : "moon.fill")
                            .font(.footnote)
                            .foregroundColor(.secondary)
                    }
                }
            }
        }
    }

    private func submitAuth() {
        feedback = ""
        isError = false
        if isRegister {
            store.register(username: username, displayName: displayName, email: email, password: password) { ok, msg in
                isError = !ok
                feedback = msg
            }
        } else {
            store.login(username: username, password: password, totpCode: totpCode) { ok, msg in
                if msg == "REQUIRE_2FA" {
                    requires2FA = true
                    isError = false
                    feedback = "Tài khoản bật bảo mật 2FA. Vui lòng nhập mã 6 số."
                } else {
                    isError = !ok
                    feedback = msg
                }
            }
        }
    }
}

// MARK: - Main 2-Row Facebook-Style Scaffold

struct MainScaffoldView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var activeTab: MainTab = .feed
    @State private var showMenuSheet = false
    @State private var showUpdateAlert = false

    private let fbBlue = Color(red: 24/255, green: 119/255, blue: 242/255)

    var body: some View {
        VStack(spacing: 0) {
            // Row 1: Brand Header
            HStack(spacing: 12) {
                Button(action: { activeTab = .feed }) {
                    Text("Chat Online")
                        .font(.system(size: 24, weight: .heavy))
                        .foregroundColor(fbBlue)
                }
                Spacer()
                HStack(spacing: 6) {
                    Image(systemName: "bitcoinsign.circle.fill")
                        .foregroundColor(.orange)
                    Text("\(Int(store.walletBalance))")
                        .font(.caption.bold())
                }
                .padding(.horizontal, 10)
                .padding(.vertical, 5)
                .background(Color.orange.opacity(0.14))
                .cornerRadius(14)
                .onTapGesture { activeTab = .orders }

                Button(action: { store.toggleTheme() }) {
                    Image(systemName: store.isDarkMode ? "sun.max.fill" : "moon.fill")
                        .font(.system(size: 16, weight: .semibold))
                        .frame(width: 34, height: 34)
                        .background(Color(UIColor.secondarySystemBackground))
                        .clipShape(Circle())
                }

                Button(action: { showMenuSheet = true }) {
                    Image(systemName: "line.3.horizontal")
                        .font(.system(size: 18, weight: .bold))
                        .frame(width: 34, height: 34)
                        .background(Color(UIColor.secondarySystemBackground))
                        .clipShape(Circle())
                }
            }
            .padding(.horizontal, 14)
            .padding(.vertical, 8)
            .background(Color(UIColor.systemBackground))

            // Row 2: 5 Primary Tabs (matches Android)
            HStack(spacing: 0) {
                topTabButton(tab: .feed, icon: "house.fill", label: "Bảng tin")
                topTabButton(tab: .chat, icon: "bubble.left.and.bubble.right.fill", label: "Chat")
                topTabButton(tab: .notifications, icon: "bell.fill", label: "Thông báo")
                topTabButton(tab: .donate, icon: "heart.fill", label: "Donate")
                topTabButton(tab: .settings, icon: "gearshape.fill", label: "Cài đặt")
            }
            .background(Color(UIColor.systemBackground))
            Divider()

            // Multi-line System Announcement Banner (Yellow + X close)
            if !store.systemAnnouncement.isEmpty && store.systemAnnouncement != store.dismissedAnnouncement {
                HStack(alignment: .top, spacing: 10) {
                    Image(systemName: "megaphone.fill")
                        .foregroundColor(Color(red: 146/255, green: 64/255, blue: 14/255))
                        .padding(.top, 2)
                    Text(store.systemAnnouncement)
                        .font(.footnote.weight(.medium))
                        .foregroundColor(Color(red: 120/255, green: 53/255, blue: 15/255))
                        .fixedSize(horizontal: false, vertical: true)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    Button(action: {
                        store.dismissedAnnouncement = store.systemAnnouncement
                    }) {
                        Image(systemName: "xmark")
                            .font(.caption.bold())
                            .foregroundColor(Color(red: 120/255, green: 53/255, blue: 15/255))
                            .padding(4)
                    }
                }
                .padding(.horizontal, 14)
                .padding(.vertical, 10)
                .background(Color(red: 254/255, green: 243/255, blue: 199/255))
            }

            // Active Screen Content
            Group {
                switch activeTab {
                case .feed: FeedScreenView()
                case .chat: ChatScreenView()
                case .notifications: NotificationsScreenView()
                case .donate: DonateScreenView()
                case .settings: SettingsScreenView(onOpenAdmin: { activeTab = .admin })
                case .orders: OrdersWalletScreenView()
                case .games: GamesHubScreenView()
                case .groups: CommunityGroupsScreenView()
                case .fanpages: FanpagesScreenView()
                case .reels: ReelsScreenView()
                case .voucher: VoucherScreenView()
                case .saved: SavedPostsScreenView()
                case .admin: AdminPanelScreenView()
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(Color(UIColor.systemGroupedBackground))
        }
        .sheet(isPresented: $showMenuSheet) {
            DrawerMenuSheet(activeTab: $activeTab, isPresented: $showMenuSheet)
                .environmentObject(store)
        }
    }

    @ViewBuilder
    private func topTabButton(tab: MainTab, icon: String, label: String) -> some View {
        let selected = activeTab == tab
        Button(action: { activeTab = tab }) {
            VStack(spacing: 3) {
                Image(systemName: icon)
                    .font(.system(size: 18))
                Text(label)
                    .font(.system(size: 10, weight: selected ? .bold : .regular))
                Rectangle()
                    .fill(selected ? fbBlue : Color.clear)
                    .frame(height: 2.5)
            }
            .foregroundColor(selected ? fbBlue : .secondary)
            .frame(maxWidth: .infinity)
            .padding(.top, 6)
        }
    }
}

// MARK: - Hamburger Menu Sheet (≡)

struct DrawerMenuSheet: View {
    @EnvironmentObject var store: FirebaseStore
    @Binding var activeTab: MainTab
    @Binding var isPresented: Bool
    @State private var updateStatus = ""

    var body: some View {
        NavigationView {
            List {
                if let user = store.currentUser {
                    Section {
                        HStack(spacing: 12) {
                            Circle()
                                .fill(Color.blue.opacity(0.2))
                                .frame(width: 48, height: 48)
                                .overlay(Text(String(user.displayName.prefix(1)).uppercased()).font(.title3.bold()).foregroundColor(.blue))
                            VStack(alignment: .leading, spacing: 3) {
                                HStack(spacing: 4) {
                                    Text(user.displayName).font(.headline)
                                    if user.isVerified {
                                        Image(systemName: "checkmark.seal.fill").foregroundColor(.blue).font(.caption)
                                    }
                                }
                                Text("@\(user.username) • \(Int(store.walletBalance)) Coin")
                                    .font(.caption)
                                    .foregroundColor(.secondary)
                            }
                        }
                    }
                }

                Section(header: Text("Tiện ích & Giải trí")) {
                    menuRow(title: "Đơn hàng & Thanh toán", icon: "creditcard.fill", color: .green, tab: .orders)
                    menuRow(title: "Trò chơi (Đỏ Đen & Tiến Lên)", icon: "gamecontroller.fill", color: .purple, tab: .games)
                    menuRow(title: "Hội nhóm cộng đồng", icon: "person.3.fill", color: .blue, tab: .groups)
                    menuRow(title: "Fanpages & Quảng cáo", icon: "flag.fill", color: .orange, tab: .fanpages)
                    menuRow(title: "Reels / Video ngắn", icon: "play.rectangle.fill", color: .pink, tab: .reels)
                    menuRow(title: "Đổi mã Voucher", icon: "ticket.fill", color: .teal, tab: .voucher)
                    menuRow(title: "Bài viết đã lưu", icon: "bookmark.fill", color: .indigo, tab: .saved)
                }

                if store.currentUser?.role == "admin" {
                    Section(header: Text("Quản trị viên")) {
                        menuRow(title: "Bảng điều khiển Admin", icon: "shield.lefthalf.filled", color: .red, tab: .admin)
                    }
                }

                Section(header: Text("Ứng dụng & Cập nhật")) {
                    Button(action: {
                        if let url = URL(string: "https://github.com/\(FirebaseStore.githubRepo)/releases/latest") {
                            UIApplication.shared.open(url)
                        }
                    }) {
                        Label("Tải App (GitHub Releases)", systemImage: "arrow.down.app.fill")
                    }

                    Button(action: {
                        updateStatus = "Đang kiểm tra..."
                        store.checkForUpdate { info in
                            if info.hasUpdate {
                                updateStatus = "Có bản mới \(info.latestVersion)! Chạm để tải."
                                if let url = URL(string: info.downloadUrl) {
                                    UIApplication.shared.open(url)
                                }
                            } else {
                                updateStatus = "Bạn đang dùng bản mới nhất (\(FirebaseStore.currentVersion))."
                            }
                        }
                    }) {
                        VStack(alignment: .leading, spacing: 2) {
                            Label("Kiểm tra cập nhật (\(FirebaseStore.currentVersion))", systemImage: "arrow.triangle.2.circlepath")
                            if !updateStatus.isEmpty {
                                Text(updateStatus).font(.caption).foregroundColor(.secondary)
                            }
                        }
                    }

                    Button(role: .destructive, action: {
                        store.logout()
                        isPresented = false
                    }) {
                        Label("Đăng xuất", systemImage: "rectangle.portrait.and.arrow.right")
                    }
                }
            }
            .navigationTitle("Menu Chat Online")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .navigationBarTrailing) {
                    Button("Đóng") { isPresented = false }
                }
            }
        }
        .navigationViewStyle(.stack)
    }

    private func menuRow(title: String, icon: String, color: Color, tab: MainTab) -> some View {
        Button(action: {
            activeTab = tab
            isPresented = false
        }) {
            HStack(spacing: 12) {
                Image(systemName: icon)
                    .foregroundColor(color)
                    .frame(width: 24)
                Text(title).foregroundColor(.primary)
            }
        }
    }
}
