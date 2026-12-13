import SwiftUI

enum MainTab: String, CaseIterable {
    case feed, chat, notifications, donate, settings, admin, profile
    case orders, games, groups, fanpages, reels, voucher, saved

    var title: String {
        switch self {
        case .feed: return "Bảng tin"
        case .chat: return "Chat"
        case .notifications: return "Thông báo"
        case .donate: return "Donate"
        case .settings: return "Cài đặt"
        case .admin: return "Admin"
        case .profile: return "Cá nhân"
        case .orders: return "Đơn hàng"
        case .games: return "Trò chơi"
        case .groups: return "Hội nhóm"
        case .fanpages: return "Trang"
        case .reels: return "Reels"
        case .voucher: return "Voucher"
        case .saved: return "Đã lưu"
        }
    }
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

// MARK: - Auth Screen (Matches Android AuthScreen.kt)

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
            LinearGradient(
                colors: store.isDarkMode
                    ? [Color(red: 24/255, green: 25/255, blue: 26/255), Color(red: 36/255, green: 37/255, blue: 38/255)]
                    : [Color(red: 238/255, green: 242/255, blue: 255/255), Color(red: 240/255, green: 253/255, blue: 250/255), Color(red: 248/255, green: 250/255, blue: 252/255)],
                startPoint: .top,
                endPoint: .bottom
            )
            .ignoresSafeArea()

            ScrollView {
                VStack(spacing: 18) {
                    Spacer(minLength: 28)
                    VStack(spacing: 10) {
                        Circle()
                            .fill(fbBlue.opacity(0.14))
                            .frame(width: 76, height: 76)
                            .overlay(
                                Image(systemName: "bubble.left.and.bubble.right.fill")
                                    .font(.system(size: 36))
                                    .foregroundColor(fbBlue)
                            )
                        Text("Chat Online")
                            .font(.system(size: 28, weight: .heavy))
                        Text("Mạng xã hội & Trò chuyện cộng đồng trực tuyến")
                            .font(.footnote)
                            .foregroundColor(.secondary)
                            .multilineTextAlignment(.center)
                    }

                    VStack(spacing: 12) {
                        Picker("", selection: $isRegister) {
                            Text("Đăng nhập").tag(false)
                            Text("Đăng ký mới").tag(true)
                        }
                        .pickerStyle(.segmented)

                        if isRegister {
                            TextField("Tên hiển thị", text: $displayName)
                                .padding(12)
                                .background(Color(UIColor.secondarySystemBackground))
                                .cornerRadius(14)
                            TextField("Email (tuỳ chọn)", text: $email)
                                .keyboardType(.emailAddress)
                                .textInputAutocapitalization(.never)
                                .padding(12)
                                .background(Color(UIColor.secondarySystemBackground))
                                .cornerRadius(14)
                        }

                        TextField(isRegister ? "Tên đăng nhập" : "Tên đăng nhập hoặc Email", text: $username)
                            .textInputAutocapitalization(.never)
                            .autocorrectionDisabled()
                            .padding(12)
                            .background(Color(UIColor.secondarySystemBackground))
                            .cornerRadius(14)

                        SecureField("Mật khẩu", text: $password)
                            .padding(12)
                            .background(Color(UIColor.secondarySystemBackground))
                            .cornerRadius(14)

                        if requires2FA && !isRegister {
                            TextField("Mã xác thực 2FA (6 số)", text: $totpCode)
                                .keyboardType(.numberPad)
                                .padding(12)
                                .background(Color(UIColor.secondarySystemBackground))
                                .cornerRadius(14)
                        }

                        if !feedback.isEmpty {
                            Text(feedback)
                                .font(.footnote.weight(.semibold))
                                .foregroundColor(isError ? .red : .green)
                                .multilineTextAlignment(.center)
                        }

                        Button(action: submitAuth) {
                            HStack {
                                if store.isLoading { ProgressView().tint(.white) }
                                Text(isRegister ? "Đăng ký tài khoản" : (requires2FA ? "Xác nhận 2FA" : "Đăng nhập"))
                                    .fontWeight(.bold)
                            }
                            .frame(maxWidth: .infinity)
                            .padding(14)
                            .background(fbBlue)
                            .foregroundColor(.white)
                            .cornerRadius(14)
                        }
                        .disabled(store.isLoading)

                        Button(action: { store.loginAsGuest() }) {
                            Label("Trải nghiệm với tư cách Khách", systemImage: "person.crop.circle")
                                .font(.subheadline.weight(.semibold))
                                .frame(maxWidth: .infinity)
                                .padding(12)
                                .overlay(RoundedRectangle(cornerRadius: 14).stroke(fbBlue.opacity(0.4), lineWidth: 1))
                        }
                    }
                    .padding(20)
                    .background(Color(UIColor.systemBackground))
                    .cornerRadius(24)
                    .shadow(color: Color.black.opacity(0.08), radius: 10, y: 4)
                    .padding(.horizontal, 18)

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

// MARK: - Main 2-Row Facebook-Style Scaffold (Exact Android MainActivity.kt layout)

struct MainScaffoldView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var activeTab: MainTab = .feed
    @State private var showMenuSheet = false
    @State private var feedSearchExpanded = false
    @State private var showCreatePostSheet = false
    @State private var quickPostText = ""

    private let fbBlue = Color(red: 24/255, green: 119/255, blue: 242/255)

    var primaryTabs: [MainTab] {
        var list: [MainTab] = [.feed, .chat, .notifications, .donate, .settings]
        if let u = store.currentUser, u.isAdmin || u.isCollaborator {
            list.append(.admin)
        }
        list.append(.profile)
        return list
    }

    var body: some View {
        VStack(spacing: 0) {
            // Row 1 (Exact Android): [≡] [Tên tab xanh Facebook] ... [+] [🔍] [💬]
            HStack(spacing: 6) {
                Button(action: { showMenuSheet = true }) {
                    Image(systemName: "line.3.horizontal")
                        .font(.system(size: 22, weight: .bold))
                        .foregroundColor(.primary)
                        .frame(width: 36, height: 36)
                }

                Text(activeTab.title)
                    .font(.system(size: 25, weight: .heavy))
                    .foregroundColor(fbBlue)
                    .lineLimit(1)

                Spacer()

                Button(action: { showCreatePostSheet = true }) {
                    Image(systemName: "plus.app")
                        .font(.system(size: 21))
                        .foregroundColor(.primary)
                        .frame(width: 34, height: 34)
                }

                Button(action: {
                    if activeTab != .feed {
                        activeTab = .feed
                        feedSearchExpanded = true
                    } else {
                        feedSearchExpanded.toggle()
                    }
                }) {
                    Image(systemName: "magnifyingglass")
                        .font(.system(size: 20, weight: .semibold))
                        .foregroundColor(feedSearchExpanded && activeTab == .feed ? fbBlue : .primary)
                        .frame(width: 34, height: 34)
                }

                Button(action: { activeTab = .chat }) {
                    Image(systemName: "bubble.left.and.exclamationmark.bubble.right.fill")
                        .font(.system(size: 19))
                        .foregroundColor(activeTab == .chat ? fbBlue : .primary)
                        .frame(width: 34, height: 34)
                }
            }
            .padding(.horizontal, 10)
            .padding(.vertical, 6)
            .background(Color(UIColor.systemBackground))

            // Row 2 (Exact Android Facebook Top Navigation Bar)
            HStack(spacing: 0) {
                ForEach(primaryTabs, id: \.self) { tab in
                    topTabButton(tab: tab)
                }
            }
            .background(Color(UIColor.systemBackground))
            Divider()

            // Multi-line Yellow System Announcement Banner (with X close)
            if !store.systemAnnouncement.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty &&
                store.systemAnnouncement != store.dismissedAnnouncement {
                HStack(alignment: .top, spacing: 8) {
                    Text("📢 \(store.systemAnnouncement)")
                        .font(.footnote.weight(.medium))
                        .foregroundColor(Color(red: 146/255, green: 64/255, blue: 14/255))
                        .fixedSize(horizontal: false, vertical: true)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    Button(action: {
                        store.dismissedAnnouncement = store.systemAnnouncement
                    }) {
                        Image(systemName: "xmark")
                            .font(.caption.bold())
                            .foregroundColor(Color(red: 146/255, green: 64/255, blue: 14/255))
                            .padding(4)
                    }
                }
                .padding(.horizontal, 12)
                .padding(.vertical, 8)
                .background(Color(red: 254/255, green: 243/255, blue: 199/255))
            }

            // Screen Body
            Group {
                switch activeTab {
                case .feed:
                    FeedScreenView(searchExpanded: $feedSearchExpanded, onOpenGroups: { activeTab = .groups })
                case .chat:
                    ChatScreenView()
                case .notifications:
                    NotificationsScreenView()
                case .donate:
                    DonateScreenView()
                case .settings:
                    SettingsScreenView(onOpenAdmin: { activeTab = .admin })
                case .admin:
                    AdminPanelScreenView()
                case .profile:
                    ProfileScreenView(onOpenSettings: { activeTab = .settings })
                case .orders:
                    OrdersWalletScreenView()
                case .games:
                    GamesHubScreenView()
                case .groups:
                    CommunityGroupsScreenView()
                case .fanpages:
                    FanpagesScreenView()
                case .reels:
                    ReelsScreenView()
                case .voucher:
                    VoucherScreenView()
                case .saved:
                    SavedPostsScreenView()
                }
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity)
            .background(Color(UIColor.systemGroupedBackground))
        }
        .sheet(isPresented: $showMenuSheet) {
            DrawerMenuSheet(activeTab: $activeTab, isPresented: $showMenuSheet)
                .environmentObject(store)
        }
        .sheet(isPresented: $showCreatePostSheet) {
            NavigationView {
                VStack(spacing: 14) {
                    TextEditor(text: $quickPostText)
                        .frame(height: 150)
                        .padding(8)
                        .background(Color(UIColor.secondarySystemBackground))
                        .cornerRadius(12)
                    Button("Đăng bài viết") {
                        store.createPost(content: quickPostText)
                        quickPostText = ""
                        showCreatePostSheet = false
                        activeTab = .feed
                    }
                    .frame(maxWidth: .infinity)
                    .padding(14)
                    .background(fbBlue)
                    .foregroundColor(.white)
                    .cornerRadius(12)
                    Spacer()
                }
                .padding()
                .navigationTitle("Tạo bài viết mới")
                .toolbar {
                    ToolbarItem(placement: .navigationBarTrailing) {
                        Button("Đóng") { showCreatePostSheet = false }
                    }
                }
            }
            .navigationViewStyle(.stack)
        }
    }

    private func iconFor(_ tab: MainTab, selected: Bool) -> String {
        switch tab {
        case .feed: return selected ? "house.fill" : "house"
        case .chat: return selected ? "bubble.left.and.bubble.right.fill" : "bubble.left.and.bubble.right"
        case .notifications: return selected ? "bell.fill" : "bell"
        case .donate: return selected ? "heart.fill" : "heart"
        case .settings: return selected ? "gearshape.fill" : "gearshape"
        case .admin: return "shield.lefthalf.filled"
        case .profile: return selected ? "person.crop.circle.fill" : "person.crop.circle"
        default: return "circle"
        }
    }

    @ViewBuilder
    private func topTabButton(tab: MainTab) -> some View {
        let selected = activeTab == tab
        Button(action: { activeTab = tab }) {
            VStack(spacing: 4) {
                Image(systemName: iconFor(tab, selected: selected))
                    .font(.system(size: 19))
                Rectangle()
                    .fill(selected ? fbBlue : Color.clear)
                    .frame(height: 2.5)
            }
            .foregroundColor(selected ? fbBlue : .secondary)
            .frame(maxWidth: .infinity)
            .padding(.top, 8)
        }
    }
}

// MARK: - Hamburger Menu Sheet (Exact 10 Android Menu Items)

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
                                .fill(Color.blue.opacity(0.18))
                                .frame(width: 48, height: 48)
                                .overlay(Text(String(user.displayName.prefix(1)).uppercased()).font(.title3.bold()).foregroundColor(.blue))
                            VStack(alignment: .leading, spacing: 3) {
                                HStack(spacing: 4) {
                                    Text(user.displayName).font(.headline)
                                    MembershipBadgeView(tier: user.membershipTier)
                                    if user.isVerified || user.membershipTier != "FREE" {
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

                Section(header: Text("Menu Chat Online")) {
                    Button(action: {
                        store.toggleTheme()
                        isPresented = false
                    }) {
                        Label(store.isDarkMode ? "Chuyển chế độ Sáng" : "Chuyển chế độ Tối",
                              systemImage: store.isDarkMode ? "sun.max.fill" : "moon.fill")
                    }
                    menuRow(title: "Reels • Video ngắn", icon: "film.fill", color: .pink, tab: .reels)
                    menuRow(title: "Trang", icon: "flag.fill", color: .orange, tab: .fanpages)
                    menuRow(title: "Đơn hàng và thanh toán", icon: "creditcard.fill", color: .blue, tab: .orders)
                    menuRow(title: "Nhập Voucher", icon: "ticket.fill", color: .purple, tab: .voucher)
                    menuRow(title: "Trò chơi", icon: "gamecontroller.fill", color: .red, tab: .games)
                    menuRow(title: "Hội nhóm cộng đồng", icon: "person.3.fill", color: .blue, tab: .groups)
                    menuRow(title: "Bài viết đã lưu", icon: "bookmark.fill", color: .orange, tab: .saved)
                    menuRow(title: "Cài đặt & Bảo mật", icon: "gearshape.fill", color: .gray, tab: .settings)
                }

                Section(header: Text("Cập nhật & Tài khoản")) {
                    Button(action: {
                        updateStatus = "Đang kiểm tra..."
                        store.checkForUpdate { info in
                            if info.hasUpdate {
                                updateStatus = "Có bản mới \(info.latestVersion)!"
                                if let url = URL(string: info.downloadUrl) { UIApplication.shared.open(url) }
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
                        Label("Đăng xuất (\(store.currentUser?.displayName ?? ""))", systemImage: "rectangle.portrait.and.arrow.right")
                    }
                }
            }
            .navigationTitle("Menu")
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
                Image(systemName: icon).foregroundColor(color).frame(width: 24)
                Text(title).foregroundColor(.primary)
            }
        }
    }
}
