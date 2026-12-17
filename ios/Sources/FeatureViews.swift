import SwiftUI
import LocalAuthentication

// MARK: - VIP Membership Tier Badge (FREE / PLUS / PRO / ULTRA / ULTIMATE)

struct MembershipBadgeView: View {
    let tier: String

    private var clean: String {
        let t = tier.trimmingCharacters(in: .whitespacesAndNewlines).uppercased()
        return t.isEmpty ? "FREE" : t
    }

    private var colors: [Color] {
        switch clean {
        case "PLUS":
            return [Color(red: 22/255, green: 163/255, blue: 74/255), Color(red: 34/255, green: 197/255, blue: 94/255)]
        case "PRO":
            return [Color(red: 37/255, green: 99/255, blue: 235/255), Color(red: 6/255, green: 182/255, blue: 212/255)]
        case "ULTRA":
            return [Color(red: 124/255, green: 58/255, blue: 237/255), Color(red: 236/255, green: 72/255, blue: 153/255), Color(red: 244/255, green: 63/255, blue: 94/255)]
        case "ULTIMATE":
            return [Color(red: 245/255, green: 158/255, blue: 11/255), Color(red: 239/255, green: 68/255, blue: 68/255), Color(red: 168/255, green: 85/255, blue: 247/255), Color(red: 6/255, green: 182/255, blue: 212/255)]
        default:
            return [Color(red: 100/255, green: 116/255, blue: 139/255), Color(red: 148/255, green: 163/255, blue: 184/255)]
        }
    }

    private var borderColor: Color {
        switch clean {
        case "PLUS": return Color(red: 74/255, green: 222/255, blue: 128/255)
        case "PRO": return Color(red: 56/255, green: 189/255, blue: 248/255)
        case "ULTRA": return Color(red: 244/255, green: 114/255, blue: 182/255)
        case "ULTIMATE": return Color(red: 253/255, green: 224/255, blue: 71/255)
        default: return Color(red: 148/255, green: 163/255, blue: 184/255)
        }
    }

    var body: some View {
        Text(clean)
            .font(.system(size: 9, weight: .heavy))
            .foregroundColor(.white)
            .padding(.horizontal, 5)
            .padding(.vertical, 2)
            .background(LinearGradient(colors: colors, startPoint: .leading, endPoint: .trailing))
            .cornerRadius(6)
            .overlay(RoundedRectangle(cornerRadius: 6).stroke(borderColor, lineWidth: 1))
    }
}

// MARK: - 1. Feed Screen (Search + Stories + Composer + Filter Chips + Comments)

struct FeedScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    @Binding var searchExpanded: Bool
    var onOpenGroups: () -> Void

    @State private var searchText = ""
    @State private var postText = ""
    @State private var storyText = ""
    @State private var showStorySheet = false
    @State private var selectedFilter = "Tất cả"
    @State private var commentingPost: SocialPost? = nil
    private let filters = ["Tất cả", "Mới nhất", "Phổ biến", "Đã lưu"]

    var filteredPosts: [SocialPost] {
        let q = searchText.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        var list = store.posts.filter { p in
            if selectedFilter == "Đã lưu" && !store.savedPostIds.contains(p.id) { return false }
            if !q.isEmpty && !p.content.lowercased().contains(q) && !p.authorName.lowercased().contains(q) { return false }
            return true
        }
        if selectedFilter == "Phổ biến" {
            list.sort { $0.likedBy.count > $1.likedBy.count }
        }
        return list
    }

    var body: some View {
        ScrollView {
            VStack(spacing: 12) {
                if searchExpanded {
                    TextField("Tìm kiếm bài viết, tác giả...", text: $searchText)
                        .padding(10)
                        .background(Color(UIColor.systemBackground))
                        .cornerRadius(12)
                        .padding(.horizontal, 12)
                        .padding(.top, 8)
                }

                // Stories Row
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 10) {
                        Button(action: { showStorySheet = true }) {
                            VStack(spacing: 6) {
                                Image(systemName: "plus.circle.fill")
                                    .font(.title)
                                    .foregroundColor(.blue)
                                Text("Tạo tin")
                                    .font(.caption.bold())
                                    .foregroundColor(.primary)
                            }
                            .frame(width: 92, height: 132)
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
                            .frame(width: 102, height: 132, alignment: .leading)
                            .background(LinearGradient(colors: [.blue, .indigo], startPoint: .topLeading, endPoint: .bottomTrailing))
                            .cornerRadius(14)
                        }
                    }
                    .padding(.horizontal, 12)
                }
                .padding(.top, searchExpanded ? 0 : 8)

                // Composer Card
                VStack(spacing: 10) {
                    TextField("Bạn đang nghĩ gì?", text: $postText)
                        .padding(10)
                        .background(Color(UIColor.secondarySystemBackground))
                        .cornerRadius(14)
                    HStack {
                        Button(action: onOpenGroups) {
                            Label("Hội nhóm", systemImage: "person.3.fill")
                                .font(.caption.bold())
                                .padding(.horizontal, 12)
                                .padding(.vertical, 7)
                                .background(Color.blue.opacity(0.12))
                                .foregroundColor(.blue)
                                .cornerRadius(8)
                        }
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
                .cornerRadius(14)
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
                    Text("Chưa có bài viết nào phù hợp.")
                        .font(.footnote)
                        .foregroundColor(.secondary)
                        .padding(24)
                } else {
                    ForEach(filteredPosts) { post in
                        PostCardView(post: post, onComment: { commentingPost = post })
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
        .sheet(item: $commentingPost) { post in
            CommentsSheetView(post: post)
                .environmentObject(store)
        }
    }
}

struct PostCardView: View {
    @EnvironmentObject var store: FirebaseStore
    let post: SocialPost
    var onComment: () -> Void

    var isLiked: Bool {
        guard let uid = store.currentUser?.id else { return false }
        return post.likedBy.contains(uid)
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
                        MembershipBadgeView(tier: store.tierForUser(post.authorId))
                        if post.authorVerified || store.tierForUser(post.authorId) != "FREE" {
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
                        .foregroundColor(isSaved ? .orange : .secondary)
                }
            }

            Text(post.content)
                .font(.body)
                .fixedSize(horizontal: false, vertical: true)

            Divider()
            HStack {
                Button(action: { store.toggleLike(post: post) }) {
                    Label("\(post.likedBy.count) Thích", systemImage: isLiked ? "hand.thumbsup.fill" : "hand.thumbsup")
                        .font(.caption.weight(.semibold))
                        .foregroundColor(isLiked ? .blue : .secondary)
                }
                Spacer()
                Button(action: onComment) {
                    Label("\(post.commentCount) Bình luận", systemImage: "bubble.right")
                        .font(.caption.weight(.semibold))
                        .foregroundColor(.secondary)
                }
            }
        }
        .padding(14)
        .background(Color(UIColor.systemBackground))
        .cornerRadius(14)
    }
}

struct CommentsSheetView: View {
    @EnvironmentObject var store: FirebaseStore
    @Environment(\.dismiss) var dismiss
    let post: SocialPost
    @State private var comments: [PostComment] = []
    @State private var input = ""

    var body: some View {
        NavigationView {
            VStack(spacing: 0) {
                List(comments) { c in
                    VStack(alignment: .leading, spacing: 4) {
                        Text(c.authorName).font(.caption.bold())
                        Text(c.content).font(.subheadline)
                    }
                }
                .listStyle(.plain)

                HStack(spacing: 8) {
                    TextField("Viết bình luận...", text: $input)
                        .padding(10)
                        .background(Color(UIColor.secondarySystemBackground))
                        .cornerRadius(20)
                    Button(action: {
                        let t = input
                        input = ""
                        store.addComment(post: post, text: t) {
                            store.fetchComments(postId: post.id) { comments = $0 }
                        }
                    }) {
                        Image(systemName: "paperplane.fill")
                            .padding(10)
                            .background(Color.blue)
                            .foregroundColor(.white)
                            .clipShape(Circle())
                    }
                }
                .padding(10)
            }
            .navigationTitle("Bình luận")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .navigationBarTrailing) {
                    Button("Đóng") { dismiss() }
                }
            }
            .onAppear {
                store.fetchComments(postId: post.id) { comments = $0 }
            }
        }
        .navigationViewStyle(.stack)
    }
}

// MARK: - 2. Chat Screen (3 Sub-tabs: Chung / Riêng / Nhóm Chat synced with group_chats)

struct ChatScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var chatMode = 0
    @State private var messageText = ""
    @State private var selectedPeer: AppUser? = nil
    @State private var selectedGroup: ChatGroupItem? = nil
    @State private var newGroupName = ""

    var body: some View {
        VStack(spacing: 0) {
            Picker("Chế độ chat", selection: $chatMode) {
                Text("Chat Chung").tag(0)
                Text("Chat Riêng").tag(1)
                Text("Nhóm Chat").tag(2)
            }
            .pickerStyle(.segmented)
            .padding(10)
            .background(Color(UIColor.systemBackground))

            if chatMode == 0 {
                chatMessageList(messages: store.globalMessages) { store.sendGlobalMessage($0) }
            } else if chatMode == 1 {
                if let peer = selectedPeer {
                    VStack(spacing: 0) {
                        HStack {
                            Button(action: { selectedPeer = nil }) {
                                Label("Danh sách", systemImage: "chevron.left").font(.caption.bold())
                            }
                            Spacer()
                            Text(peer.displayName).font(.subheadline.bold())
                            Spacer()
                        }
                        .padding(10)
                        .background(Color(UIColor.secondarySystemBackground))
                        chatMessageList(messages: store.privateMessages) { store.sendPrivateMessage(to: peer.id, text: $0) }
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
                if let grp = selectedGroup {
                    VStack(spacing: 0) {
                        HStack {
                            Button(action: { selectedGroup = nil }) {
                                Label("Nhóm Chat", systemImage: "chevron.left").font(.caption.bold())
                            }
                            Spacer()
                            Text(grp.name).font(.subheadline.bold())
                            Spacer()
                        }
                        .padding(10)
                        .background(Color(UIColor.secondarySystemBackground))
                        chatMessageList(messages: store.groupMessages) { store.sendGroupMessage(groupId: grp.id, text: $0) }
                    }
                } else {
                    List {
                        Section(header: Text("Tạo nhóm chat mới")) {
                            HStack {
                                TextField("Tên nhóm chat...", text: $newGroupName)
                                Button("Tạo") {
                                    store.createChatGroup(name: newGroupName)
                                    newGroupName = ""
                                }
                            }
                        }
                        Section(header: Text("Danh sách nhóm (\(store.chatGroups.count))")) {
                            ForEach(store.chatGroups) { g in
                                Button(action: {
                                    selectedGroup = g
                                    store.listenGroupChat(groupId: g.id)
                                }) {
                                    HStack {
                                        Image(systemName: "person.3.fill").foregroundColor(.blue)
                                        Text(g.name).foregroundColor(.primary)
                                        Spacer()
                                        Text("\(g.memberIds.count) TV").font(.caption).foregroundColor(.secondary)
                                    }
                                }
                            }
                        }
                    }
                    .listStyle(.insetGrouped)
                }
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
                                    let tier = store.tierForUser(msg.senderId)
                                    let senderVerified = store.allUsers.first(where: { $0.id == msg.senderId })?.isVerified == true || tier != "FREE"
                                    HStack(spacing: 4) {
                                        Text(msg.senderName).font(.caption2.bold()).foregroundColor(.secondary)
                                        MembershipBadgeView(tier: tier)
                                        if senderVerified {
                                            Image(systemName: "checkmark.seal.fill").foregroundColor(.blue).font(.system(size: 10))
                                        }
                                    }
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

// MARK: - 4. Donate Screen (Exact Android DonateScreen.kt Card + 1070305973 / HO NGOC NAM + VCB Button)

struct DonateScreenView: View {
    @State private var copied = false

    private var qrUrl: URL? {
        let urlStr = RustBridge.buildVietQrUrl(
            bankBin: FirebaseStore.donateBankBin,
            accountNo: FirebaseStore.donateAccountNo,
            accountName: FirebaseStore.donateAccountName
        )
        return URL(string: urlStr)
    }

    var body: some View {
        ScrollView {
            VStack(spacing: 20) {
                VStack(spacing: 18) {
                    HStack(spacing: 14) {
                        RoundedRectangle(cornerRadius: 12)
                            .fill(Color(red: 0/255, green: 106/255, blue: 56/255).opacity(0.14))
                            .frame(width: 56, height: 56)
                            .overlay(
                                Image(systemName: "building.columns.fill")
                                    .font(.title2)
                                    .foregroundColor(Color(red: 0/255, green: 106/255, blue: 56/255))
                            )
                        VStack(alignment: .leading, spacing: 4) {
                            Text(FirebaseStore.donateBankName)
                                .font(.system(size: 18, weight: .heavy))
                                .foregroundColor(Color(red: 0/255, green: 106/255, blue: 56/255))
                            Button(action: {
                                UIPasteboard.general.string = FirebaseStore.donateAccountNo
                                copied = true
                            }) {
                                HStack(spacing: 6) {
                                    Text("STK: \(FirebaseStore.donateAccountNo)")
                                        .font(.subheadline.bold())
                                        .foregroundColor(Color(red: 15/255, green: 23/255, blue: 42/255))
                                    Image(systemName: copied ? "checkmark" : "doc.on.doc")
                                        .font(.caption)
                                        .foregroundColor(Color(red: 99/255, green: 102/255, blue: 241/255))
                                }
                            }
                            Text("CTK: \(FirebaseStore.donateAccountName)")
                                .font(.caption.weight(.semibold))
                                .foregroundColor(Color(red: 100/255, green: 116/255, blue: 139/255))
                        }
                        Spacer()
                    }

                    // VietQR Frame matching Android
                    ZStack {
                        RoundedRectangle(cornerRadius: 20)
                            .fill(Color(red: 241/255, green: 245/255, blue: 249/255))
                            .frame(width: 240, height: 240)
                        RoundedRectangle(cornerRadius: 14)
                            .fill(Color.white)
                            .frame(width: 212, height: 212)
                        if let url = qrUrl {
                            AsyncImage(url: url) { phase in
                                switch phase {
                                case .success(let img):
                                    img.resizable().scaledToFit().frame(width: 200, height: 200)
                                case .failure:
                                    Text("Không tải được VietQR").font(.caption).foregroundColor(.secondary)
                                default:
                                    ProgressView()
                                }
                            }
                        }
                    }

                    // Gradient Vietcombank button (matches Android DonateScreen.kt)
                    Button(action: openVietcombank) {
                        Label("Chuyển khoản qua App Vietcombank", systemImage: "arrow.up.right.square.fill")
                            .font(.subheadline.bold())
                            .frame(maxWidth: .infinity)
                            .padding(14)
                            .background(
                                LinearGradient(
                                    colors: [Color(red: 99/255, green: 102/255, blue: 241/255), Color(red: 20/255, green: 184/255, blue: 166/255)],
                                    startPoint: .leading,
                                    endPoint: .trailing
                                )
                            )
                            .foregroundColor(.white)
                            .cornerRadius(16)
                    }
                }
                .padding(20)
                .background(Color.white)
                .cornerRadius(26)
                .shadow(color: Color.black.opacity(0.08), radius: 10, y: 4)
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

// MARK: - 5. Profile Screen (Cá nhân — Matches Android ProfileScreen.kt)

struct ProfileScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    var onOpenSettings: () -> Void

    var myPosts: [SocialPost] {
        guard let uid = store.currentUser?.id else { return [] }
        return store.posts.filter { $0.authorId == uid }
    }

    var body: some View {
        ScrollView {
            if let user = store.currentUser {
                VStack(spacing: 12) {
                    VStack(spacing: 0) {
                        LinearGradient(colors: [.blue, Color(red: 20/255, green: 184/255, blue: 166/255)], startPoint: .leading, endPoint: .trailing)
                            .frame(height: 110)

                        HStack(spacing: 14) {
                            Circle()
                                .fill(Color.blue)
                                .frame(width: 64, height: 64)
                                .overlay(Text(String(user.displayName.prefix(1)).uppercased()).font(.title.bold()).foregroundColor(.white))
                            VStack(alignment: .leading, spacing: 3) {
                                HStack(spacing: 4) {
                                    Text(user.displayName).font(.title3.bold())
                                    MembershipBadgeView(tier: user.membershipTier)
                                    if user.isVerified || user.membershipTier != "FREE" {
                                        Image(systemName: "checkmark.seal.fill").foregroundColor(.blue)
                                    }
                                }
                                Text("@\(user.username) • \(user.role)").font(.caption).foregroundColor(.secondary)
                                if !user.bio.isEmpty {
                                    Text(user.bio).font(.footnote)
                                }
                            }
                            Spacer()
                            Button("Sửa", action: onOpenSettings)
                                .font(.caption.bold())
                                .padding(.horizontal, 12).padding(.vertical, 6)
                                .background(Color.blue.opacity(0.14))
                                .cornerRadius(8)
                        }
                        .padding(14)

                        Divider()
                        HStack {
                            VStack { Text("\(myPosts.count)").font(.headline); Text("Bài viết").font(.caption).foregroundColor(.secondary) }.frame(maxWidth: .infinity)
                            VStack { Text("\(user.friendIds.count)").font(.headline); Text("Bạn bè").font(.caption).foregroundColor(.secondary) }.frame(maxWidth: .infinity)
                            VStack { Text("\(Int(store.walletBalance))").font(.headline).foregroundColor(.orange); Text("Coin").font(.caption).foregroundColor(.secondary) }.frame(maxWidth: .infinity)
                        }
                        .padding(.vertical, 12)
                    }
                    .background(Color(UIColor.systemBackground))
                    .cornerRadius(16)
                    .padding(.horizontal, 12)

                    if myPosts.isEmpty {
                        Text("Bạn chưa đăng bài viết nào.").font(.footnote).foregroundColor(.secondary).padding(24)
                    } else {
                        ForEach(myPosts) { p in
                            PostCardView(post: p, onComment: {})
                                .padding(.horizontal, 12)
                        }
                    }
                }
                .padding(.vertical, 12)
            }
        }
    }
}

// MARK: - 6. Settings Screen (Edit Profile + Rust 2FA TOTP + Update Checker)

struct SettingsScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    var onOpenAdmin: () -> Void
    @State private var nameInput = ""
    @State private var bioInput = ""
    @State private var totpSecret = "JBSWY3DPEHPK3PXP"
    @State private var totpTestCode = ""
    @State private var totpStatus = ""
    @State private var updateMsg = ""

    var body: some View {
        List {
            if let user = store.currentUser {
                Section(header: Text("Chỉnh sửa hồ sơ")) {
                    TextField("Tên hiển thị", text: $nameInput)
                    TextField("Tiểu sử (Bio)", text: $bioInput)
                    Button("Lưu hồ sơ") {
                        store.updateProfile(displayName: nameInput, bio: bioInput)
                    }
                    .disabled(user.isGuest)
                }

                Section(header: Text("Bảo mật 2FA (Rust TOTP Engine)")) {
                    Toggle("Bật xác thực 2FA", isOn: Binding(
                        get: { user.twoFactorEnabled },
                        set: { enabled in
                            store.updateTwoFactor(enabled: enabled, secret: enabled ? totpSecret : "")
                        }
                    ))
                    .disabled(user.isGuest)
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

                if user.isAdmin || user.isCollaborator {
                    Section(header: Text("Quản trị")) {
                        Button("Mở Bảng điều khiển Admin", action: onOpenAdmin)
                            .foregroundColor(.red)
                    }
                }
            }

            Section(header: Text("Giao diện & Cập nhật")) {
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
                Button("Đăng xuất", role: .destructive) { store.logout() }
            }
        }
        .listStyle(.insetGrouped)
        .onAppear {
            nameInput = store.currentUser?.displayName ?? ""
            bioInput = store.currentUser?.bio ?? ""
        }
    }
}

// MARK: - 7. Orders & Payments (Coin Transfer + Mandatory Warning + History)

struct OrdersWalletScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var tab = 0
    @State private var toUser = ""
    @State private var transferAmount = ""
    @State private var transferNote = ""
    @State private var transferFeedback = ""
    @State private var vipFeedback = ""
    @State private var selectedMonths: Int32 = 1
    @State private var showCancelVipAlert = false
    @State private var pendingCancelTier = ""
    @State private var showPaymentAuthSheet = false
    @State private var authTitle = ""
    @State private var authAmountLabel = ""
    @State private var pendingAuthAction: (() -> Void)? = nil

    private func requestPaymentAuth(title: String, amountLabel: String, action: @escaping () -> Void) {
        authTitle = title
        authAmountLabel = amountLabel
        pendingAuthAction = action
        showPaymentAuthSheet = true
    }

    private let vipPlans: [(id: String, p1: Int, p12: Int, rank: Int, desc: String)] = [
        ("FREE", 0, 0, 0, "Kích hoạt sẵn (0 Coin) • Bảng hiệu xám cạnh tên"),
        ("PLUS", 200_000, 1_920_000, 1, "Bảng hiệu xanh lá + Kích hoạt Tick xanh"),
        ("PRO", 500_000, 4_800_000, 2, "Bảng hiệu Gradient Xanh Lam-Ngọc + Tick xanh"),
        ("ULTRA", 1_000_000, 9_600_000, 3, "Bảng hiệu Gradient Tím-Hồng rực rỡ + Tick xanh"),
        ("ULTIMATE", 2_000_000, 19_200_000, 4, "Bảng hiệu Đa sắc Hoàng Kim cao cấp + Tick xanh")
    ]

    private func rankOf(_ tier: String) -> Int {
        switch tier.uppercased() {
        case "PLUS": return 1
        case "PRO": return 2
        case "ULTRA": return 3
        case "ULTIMATE": return 4
        default: return 0
        }
    }

    var body: some View {
        VStack(spacing: 0) {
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
                Text("Mua Gói (VIP)").tag(0)
                Text("Chuyển Coin").tag(1)
                Text("Lịch sử").tag(2)
            }
            .pickerStyle(.segmented)
            .padding(10)

            if tab == 0 {
                let currentTier = (store.currentUser?.membershipTier ?? "FREE").uppercased()
                let currentExpiresAt = store.currentUser?.membershipExpiresAt ?? 0
                let expiryInfo = RustBridge.formatMembershipExpiry(tier: currentTier, expiresAtMs: currentExpiresAt)
                let curRank = rankOf(currentTier)
                let durText = selectedMonths == 12 ? "12 tháng" : "1 tháng"
                ScrollView {
                    VStack(spacing: 12) {
                        VStack(alignment: .leading, spacing: 6) {
                            Text("Gói thành viên hiện tại của bạn")
                                .font(.caption)
                                .foregroundColor(.secondary)
                            HStack(spacing: 5) {
                                Text(store.currentUser?.displayName ?? "User").font(.headline.bold())
                                MembershipBadgeView(tier: currentTier)
                                if curRank >= 1 {
                                    Image(systemName: "checkmark.seal.fill").foregroundColor(.blue).font(.caption)
                                }
                            }
                            VStack(alignment: .leading, spacing: 2) {
                                Text("⏳ HSD còn lại: \(expiryInfo.0)")
                                    .font(.caption.bold())
                                    .foregroundColor(expiryInfo.1 ? .red : .blue)
                                if currentTier != "FREE" && currentExpiresAt > 0 {
                                    let expDate = Date(timeIntervalSince1970: Double(currentExpiresAt) / 1000.0)
                                    Text("Ngày hết hạn: \(expDate.formatted(date: .numeric, time: .shortened))")
                                        .font(.caption2)
                                        .foregroundColor(.secondary)
                                }
                            }
                            .padding(8)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .background((expiryInfo.1 ? Color.red : Color.blue).opacity(0.10))
                            .cornerRadius(8)
                        }
                        .padding(12)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .background(Color(UIColor.systemBackground))
                        .cornerRadius(14)

                        Picker("Chu kỳ", selection: $selectedMonths) {
                            Text("Gói 1 tháng").tag(Int32(1))
                            Text("Gói 12 tháng (-20%)").tag(Int32(12))
                        }
                        .pickerStyle(.segmented)

                        if !vipFeedback.isEmpty {
                            Text(vipFeedback)
                                .font(.footnote.bold())
                                .foregroundColor(vipFeedback.contains("Chúc mừng") ? .green : .red)
                                .padding(10)
                                .frame(maxWidth: .infinity)
                                .background(Color(UIColor.systemBackground))
                                .cornerRadius(10)
                        }
                        ForEach(vipPlans, id: \.id) { plan in
                            let isOwned = currentTier == plan.id
                            let isLower = plan.rank < curRank
                            let activePrice = selectedMonths == 12 ? plan.p12 : plan.p1
                            let priceLabel = activePrice == 0 ? "0 Coin (Miễn phí)" : "\(activePrice) Coin / \(durText)"
                            VStack(alignment: .leading, spacing: 8) {
                                HStack {
                                    HStack(spacing: 4) {
                                        Text(store.currentUser?.displayName ?? "User").font(.subheadline.bold())
                                        MembershipBadgeView(tier: plan.id)
                                        if plan.rank >= 1 {
                                            Image(systemName: "checkmark.seal.fill").foregroundColor(.blue).font(.caption)
                                        }
                                    }
                                    Spacer()
                                    Text(priceLabel)
                                        .font(.caption.bold())
                                        .foregroundColor(activePrice == 0 ? .secondary : .orange)
                                }
                                Text(plan.desc).font(.caption).foregroundColor(.secondary)
                                let isOwnedPaid = isOwned && plan.p1 > 0
                                if isOwnedPaid {
                                    VStack(spacing: 8) {
                                        Button(action: {
                                            requestPaymentAuth(
                                                title: "Gia hạn gói \(plan.id) (\(durText))",
                                                amountLabel: "\(activePrice) Coin"
                                            ) {
                                                store.purchaseMembershipPlan(targetTier: plan.id, durationMonths: selectedMonths) { _, msg in
                                                    vipFeedback = msg
                                                }
                                            }
                                        }) {
                                            Text("Gia hạn \(plan.id) (\(priceLabel))")
                                                .font(.subheadline.bold())
                                                .frame(maxWidth: .infinity)
                                                .padding(10)
                                                .background(Color.blue)
                                                .foregroundColor(.white)
                                                .cornerRadius(10)
                                        }
                                        Button(action: {
                                            pendingCancelTier = plan.id
                                            showCancelVipAlert = true
                                        }) {
                                            Text("Hủy gói \(plan.id)")
                                                .font(.subheadline.bold())
                                                .frame(maxWidth: .infinity)
                                                .padding(10)
                                                .background(Color.red)
                                                .foregroundColor(.white)
                                                .cornerRadius(10)
                                        }
                                    }
                                } else {
                                    Button(action: {
                                        requestPaymentAuth(
                                            title: "Mua gói \(plan.id) (\(durText))",
                                            amountLabel: "\(activePrice) Coin"
                                        ) {
                                            store.purchaseMembershipPlan(targetTier: plan.id, durationMonths: selectedMonths) { _, msg in
                                                vipFeedback = msg
                                            }
                                        }
                                    }) {
                                        Text(isLower ? "Đã vượt cấp" : (activePrice == 0 ? (isOwned ? "Đang sử dụng (0 Coin)" : "Kích hoạt sẵn (0 Coin)") : "Mua gói \(plan.id) (\(priceLabel))"))
                                            .font(.subheadline.bold())
                                            .frame(maxWidth: .infinity)
                                            .padding(10)
                                            .background((isLower || activePrice == 0) ? Color.gray.opacity(0.25) : Color.blue)
                                            .foregroundColor((isLower || activePrice == 0) ? .secondary : .white)
                                            .cornerRadius(10)
                                    }
                                    .disabled(isLower || activePrice == 0)
                                }
                            }
                            .padding(14)
                            .background(Color(UIColor.systemBackground))
                            .cornerRadius(14)
                            .overlay(RoundedRectangle(cornerRadius: 14).stroke(isOwned ? Color.blue : Color.clear, lineWidth: 1.5))
                        }
                    }
                    .padding(12)
                }
                .alert("Xác nhận hủy gói \(pendingCancelTier)", isPresented: $showCancelVipAlert) {
                    Button("Không", role: .cancel) {}
                    Button("Xác nhận hủy gói", role: .destructive) {
                        store.cancelMembershipPlan { _, msg in
                            vipFeedback = msg
                        }
                    }
                } message: {
                    Text("Bạn có chắc chắn muốn hủy gói \(pendingCancelTier) không? Tài khoản sẽ trở về gói FREE (0 Coin), xóa thời hạn còn lại và gỡ huy hiệu Tick xanh cùng bảng hiệu \(pendingCancelTier).")
                }
            } else if tab == 1 {
                Form {
                    Section(header: Text("Chuyển Coin tới người dùng khác")) {
                        TextField("Username người nhận", text: $toUser)
                            .textInputAutocapitalization(.never)
                        TextField("Số lượng Coin", text: $transferAmount)
                            .keyboardType(.numberPad)
                        TextField("Lời nhắn (tuỳ chọn)", text: $transferNote)
                        Button("Xác nhận chuyển Coin") {
                            let amt = Double(transferAmount) ?? 0
                            guard amt > 0, !toUser.trimmingCharacters(in: .whitespaces).isEmpty else {
                                transferFeedback = "Vui lòng nhập đầy đủ người nhận và số Coin hợp lệ!"
                                return
                            }
                            requestPaymentAuth(
                                title: "Chuyển Coin cho @\(toUser)",
                                amountLabel: "\(Int(amt)) Coin"
                            ) {
                                store.transferCoin(toUsername: toUser, amount: amt, note: transferNote) { _, msg in
                                    transferFeedback = msg
                                    if msg.contains("Đã chuyển") {
                                        toUser = ""; transferAmount = ""; transferNote = ""
                                    }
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
        .sheet(isPresented: $showPaymentAuthSheet) {
            PaymentAuthSheet(
                title: authTitle,
                amountLabel: authAmountLabel,
                onVerifyPassword: { pw in store.verifyCurrentUserPassword(pw) },
                onAuthorized: {
                    showPaymentAuthSheet = false
                    pendingAuthAction?()
                    pendingAuthAction = nil
                },
                onCancel: {
                    showPaymentAuthSheet = false
                    pendingAuthAction = nil
                }
            )
        }
    }
}

struct PaymentAuthSheet: View {
    let title: String
    let amountLabel: String
    let onVerifyPassword: (String) -> Bool
    let onAuthorized: () -> Void
    let onCancel: () -> Void

    @State private var password = ""
    @State private var errorMsg = ""

    private var biometricAvailable: (Bool, String) {
        let ctx = LAContext()
        var err: NSError?
        if ctx.canEvaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, error: &err) {
            let label = ctx.biometryType == .faceID ? "Xác thực bằng Face ID" : "Xác thực bằng Vân tay (Touch ID)"
            return (true, label)
        }
        return (false, "")
    }

    var body: some View {
        NavigationView {
            VStack(spacing: 16) {
                Image(systemName: "lock.shield.fill")
                    .font(.system(size: 40))
                    .foregroundColor(.blue)
                    .padding(.top, 12)
                Text("Xác thực giao dịch")
                    .font(.title3.bold())
                Text(title)
                    .font(.subheadline.weight(.semibold))
                    .multilineTextAlignment(.center)
                Text("Số tiền trừ: \(amountLabel)")
                    .font(.headline.bold())
                    .foregroundColor(.orange)

                SecureField("Nhập mật khẩu tài khoản", text: $password)
                    .textFieldStyle(.roundedBorder)
                    .padding(.horizontal)

                if !errorMsg.isEmpty {
                    Text(errorMsg)
                        .font(.caption.bold())
                        .foregroundColor(.red)
                        .multilineTextAlignment(.center)
                        .padding(.horizontal)
                }

                Button(action: {
                    if password.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                        errorMsg = "Vui lòng nhập mật khẩu!"
                    } else if onVerifyPassword(password) {
                        onAuthorized()
                    } else {
                        errorMsg = "Mật khẩu không chính xác!"
                    }
                }) {
                    Text("Xác nhận bằng mật khẩu")
                        .font(.subheadline.bold())
                        .frame(maxWidth: .infinity)
                        .padding(12)
                        .background(Color.blue)
                        .foregroundColor(.white)
                        .cornerRadius(10)
                }
                .padding(.horizontal)

                let bio = biometricAvailable
                if bio.0 {
                    Button(action: {
                        let ctx = LAContext()
                        ctx.localizedFallbackTitle = "Dùng mật khẩu"
                        ctx.evaluatePolicy(.deviceOwnerAuthenticationWithBiometrics, localizedReason: "\(title) • \(amountLabel)") { ok, err in
                            DispatchQueue.main.async {
                                if ok {
                                    onAuthorized()
                                } else if let err = err {
                                    errorMsg = err.localizedDescription
                                }
                            }
                        }
                    }) {
                        HStack {
                            Image(systemName: "touchid")
                            Text(bio.1).font(.subheadline.bold())
                        }
                        .frame(maxWidth: .infinity)
                        .padding(12)
                        .background(Color.green.opacity(0.15))
                        .foregroundColor(.green)
                        .cornerRadius(10)
                    }
                    .padding(.horizontal)
                }

                Spacer()
            }
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Hủy", action: onCancel)
                }
            }
        }
    }
}

// MARK: - 8. Games Hub (Đỏ Đen 20s + Tiến Lên Miền Nam with Rust Bot AI)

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
                        Button("Tạo & Chơi ngay") {
                            let bet = Double(betText) ?? 10000
                            store.createTienLenRoom(name: roomName, maxPlayers: maxPlayers, botCount: botCount, betAmount: bet)
                            startQuickMatch()
                        }
                        .frame(maxWidth: .infinity).padding(10)
                        .background(Color.green).foregroundColor(.white).cornerRadius(8)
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
                            Button("Rời bàn") { inMatch = false }.font(.caption.bold()).foregroundColor(.red)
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

// MARK: - 9. Community Groups, Fanpages, Reels, Voucher, Saved, Admin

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
            Section(header: Text("Tạo Trang (Fanpage) mới")) {
                TextField("Tên Fanpage", text: $name)
                TextField("Giới thiệu", text: $desc)
                Button("Tạo Trang") {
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
                    ForEach(saved) { p in PostCardView(post: p, onComment: {}) }
                }
            }
            .padding(12)
        }
    }
}

struct AdminPanelScreenView: View {
    @EnvironmentObject var store: FirebaseStore
    @State private var announcementInput = ""
    @State private var maintMessage = ""
    @State private var voucherCode = ""
    @State private var voucherAmount = "50000"

    var body: some View {
        List {
            Section(header: Text("Thông báo toàn hệ thống")) {
                TextField("Nhập nội dung thông báo...", text: $announcementInput)
                HStack {
                    Button("Phát thông báo") { store.updateSystemAnnouncement(announcementInput) }
                    Spacer()
                    Button("Xoá thông báo", role: .destructive) {
                        announcementInput = ""
                        store.updateSystemAnnouncement("")
                    }
                }
            }
            Section(header: Text("Chế độ bảo trì")) {
                Toggle("Bật bảo trì máy chủ", isOn: Binding(
                    get: { store.maintenanceMode },
                    set: { store.updateMaintenance(enabled: $0, message: maintMessage) }
                ))
                TextField("Thông báo bảo trì", text: $maintMessage)
            }
            Section(header: Text("Tạo mã Voucher Coin")) {
                TextField("Mã Voucher", text: $voucherCode)
                    .textInputAutocapitalization(.characters)
                TextField("Số Coin", text: $voucherAmount)
                    .keyboardType(.numberPad)
                Button("Tạo mã Voucher") {
                    store.createVoucher(code: voucherCode, amount: Double(voucherAmount) ?? 50000)
                    voucherCode = ""
                }
            }
            Section(header: Text("Quản lý người dùng (\(store.allUsers.count))")) {
                ForEach(store.allUsers) { u in
                    VStack(alignment: .leading, spacing: 6) {
                        HStack {
                            VStack(alignment: .leading, spacing: 2) {
                                HStack(spacing: 4) {
                                    Text(u.displayName).font(.subheadline.bold())
                                    MembershipBadgeView(tier: u.membershipTier)
                                    if u.isVerified || u.membershipTier != "FREE" {
                                        Image(systemName: "checkmark.seal.fill").foregroundColor(.blue).font(.caption)
                                    }
                                }
                                Text("@\(u.username) • \(u.role) • \(u.isBanned ? "Bị khoá" : "Hoạt động")")
                                    .font(.caption).foregroundColor(u.isBanned ? .red : .secondary)
                            }
                            Spacer()
                            Menu("Đổi gói") {
                                ForEach(["FREE", "PLUS", "PRO", "ULTRA", "ULTIMATE"], id: \.self) { t in
                                    Button(t) { store.adminSetUserMembershipTier(u, tier: t) }
                                }
                            }
                            .font(.caption.bold())
                            Button(u.isBanned ? "Mở khoá" : "Khoá") { store.toggleBanUser(u) }
                                .font(.caption).foregroundColor(.red)
                        }
                    }
                }
            }
        }
        .listStyle(.insetGrouped)
        .onAppear {
            announcementInput = store.systemAnnouncement
            maintMessage = store.maintenanceMessage
        }
    }
}
