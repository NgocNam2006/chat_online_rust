import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:url_launcher/url_launcher.dart';
import '../main.dart';
import '../services/firebase_store.dart';
import '../services/rust_bridge.dart';

// ==================== 1. SOCIAL FEED SCREEN ====================

class SocialFeedScreen extends StatefulWidget {
  final FirebaseStore store;
  final bool searchExpanded;
  final bool bookmarkedOnly;
  final VoidCallback onToggleBookmarkedOnly;
  final VoidCallback onOpenGroups;

  const SocialFeedScreen({
    super.key,
    required this.store,
    required this.searchExpanded,
    required this.bookmarkedOnly,
    required this.onToggleBookmarkedOnly,
    required this.onOpenGroups,
  });

  @override
  State<SocialFeedScreen> createState() => _SocialFeedScreenState();
}

class _SocialFeedScreenState extends State<SocialFeedScreen> {
  final _postCtrl = TextEditingController();
  final _searchCtrl = TextEditingController();
  String _selectedFilter = 'Tất cả';

  @override
  void dispose() {
    _postCtrl.dispose();
    _searchCtrl.dispose();
    super.dispose();
  }

  void _openCreateStory() {
    final ctrl = TextEditingController();
    showDialog(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Tạo tin (Story) mới', style: TextStyle(fontWeight: FontWeight.bold)),
        content: SizedBox(
          width: 400,
          child: TextField(
            controller: ctrl,
            maxLines: 3,
            decoration: const InputDecoration(hintText: 'Nhập nội dung Story...', border: OutlineInputBorder()),
          ),
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(ctx), child: const Text('Huỷ')),
          FilledButton(
            onPressed: () async {
              await widget.store.createStory(ctrl.text);
              if (ctx.mounted) Navigator.pop(ctx);
            },
            child: const Text('Đăng tin'),
          ),
        ],
      ),
    );
  }

  void _openComments(SocialPostItem post) async {
    final comments = await widget.store.fetchComments(post.id);
    if (!mounted) return;
    final ctrl = TextEditingController();
    showDialog(
      context: context,
      builder: (ctx) => StatefulBuilder(
        builder: (ctx, setDlgState) => AlertDialog(
          title: Text('Bình luận (${comments.length})', style: const TextStyle(fontWeight: FontWeight.bold)),
          content: SizedBox(
            width: 460,
            height: 360,
            child: Column(
              children: [
                Expanded(
                  child: comments.isEmpty
                      ? const Center(child: Text('Chưa có bình luận nào.'))
                      : ListView.separated(
                          itemCount: comments.length,
                          separatorBuilder: (_, __) => const Divider(height: 12),
                          itemBuilder: (_, i) {
                            final c = comments[i];
                            return Column(
                              crossAxisAlignment: CrossAxisAlignment.start,
                              children: [
                                Text(c.authorName, style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 13)),
                                const SizedBox(height: 2),
                                Text(c.content),
                              ],
                            );
                          },
                        ),
                ),
                const SizedBox(height: 10),
                Row(
                  children: [
                    Expanded(
                      child: TextField(
                        controller: ctrl,
                        decoration: InputDecoration(
                          hintText: 'Viết bình luận...',
                          isDense: true,
                          border: OutlineInputBorder(borderRadius: BorderRadius.circular(20)),
                        ),
                      ),
                    ),
                    const SizedBox(width: 8),
                    IconButton.filled(
                      icon: const Icon(Icons.send),
                      onPressed: () async {
                        final text = ctrl.text.trim();
                        if (text.isEmpty) return;
                        ctrl.clear();
                        await widget.store.addComment(post, text);
                        final fresh = await widget.store.fetchComments(post.id);
                        setDlgState(() {
                          comments
                            ..clear()
                            ..addAll(fresh);
                        });
                      },
                    ),
                  ],
                ),
              ],
            ),
          ),
          actions: [TextButton(onPressed: () => Navigator.pop(ctx), child: const Text('Đóng'))],
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final store = widget.store;
    final q = _searchCtrl.text.trim().toLowerCase();
    var filtered = store.posts.where((p) {
      if (widget.bookmarkedOnly && !store.bookmarkedPostIds.contains(p.id)) return false;
      if (q.isNotEmpty && !p.content.toLowerCase().contains(q) && !p.authorName.toLowerCase().contains(q)) return false;
      return true;
    }).toList();
    if (_selectedFilter == 'Phổ biến') {
      filtered.sort((a, b) => b.likedBy.length.compareTo(a.likedBy.length));
    }

    return ListView(
      padding: const EdgeInsets.all(14),
      children: [
        if (widget.searchExpanded) ...[
          TextField(
            controller: _searchCtrl,
            onChanged: (_) => setState(() {}),
            decoration: InputDecoration(
              hintText: 'Tìm kiếm bài viết, tác giả...',
              prefixIcon: const Icon(Icons.search),
              filled: true,
              border: OutlineInputBorder(borderRadius: BorderRadius.circular(14)),
            ),
          ),
          const SizedBox(height: 12),
        ],

        // Composer Card (exact Android Facebook style)
        Card(
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
          child: Padding(
            padding: const EdgeInsets.all(14),
            child: Column(
              children: [
                Row(
                  children: [
                    CircleAvatar(
                      backgroundColor: kFacebookBlue.withValues(alpha: 0.15),
                      child: Text(
                        store.currentUser!.displayName.isNotEmpty ? store.currentUser!.displayName[0].toUpperCase() : 'U',
                        style: const TextStyle(fontWeight: FontWeight.bold, color: kFacebookBlue),
                      ),
                    ),
                    const SizedBox(width: 12),
                    Expanded(
                      child: TextField(
                        controller: _postCtrl,
                        decoration: InputDecoration(
                          hintText: 'Bạn đang nghĩ gì, ${store.currentUser!.displayName}?',
                          border: OutlineInputBorder(borderRadius: BorderRadius.circular(24)),
                          contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
                        ),
                      ),
                    ),
                    const SizedBox(width: 10),
                    FilledButton.icon(
                      onPressed: () async {
                        if (_postCtrl.text.trim().isEmpty) return;
                        final txt = _postCtrl.text;
                        _postCtrl.clear();
                        await store.createPost(txt);
                      },
                      style: FilledButton.styleFrom(backgroundColor: kFacebookBlue),
                      icon: const Icon(Icons.send, size: 16, color: Colors.white),
                      label: const Text('Đăng', style: TextStyle(color: Colors.white, fontWeight: FontWeight.bold)),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 12),

        // Stories Horizontal Row
        SizedBox(
          height: 145,
          child: ListView(
            scrollDirection: Axis.horizontal,
            children: [
              InkWell(
                onTap: _openCreateStory,
                borderRadius: BorderRadius.circular(16),
                child: Container(
                  width: 112,
                  margin: const EdgeInsets.only(right: 10),
                  decoration: BoxDecoration(
                    color: Theme.of(context).cardColor,
                    borderRadius: BorderRadius.circular(16),
                    border: Border.all(color: Theme.of(context).dividerColor),
                  ),
                  child: const Column(
                    mainAxisAlignment: MainAxisAlignment.center,
                    children: [
                      CircleAvatar(backgroundColor: kFacebookBlue, child: Icon(Icons.add, color: Colors.white)),
                      SizedBox(height: 8),
                      Text('Tạo tin', style: TextStyle(fontWeight: FontWeight.bold, fontSize: 13)),
                    ],
                  ),
                ),
              ),
              ...store.stories.map(
                (s) => Container(
                  width: 118,
                  margin: const EdgeInsets.only(right: 10),
                  padding: const EdgeInsets.all(10),
                  decoration: BoxDecoration(
                    borderRadius: BorderRadius.circular(16),
                    gradient: const LinearGradient(
                      colors: [Color(0xFF1877F2), Color(0xFF6366F1)],
                      begin: Alignment.topLeft,
                      end: Alignment.bottomRight,
                    ),
                  ),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Expanded(
                        child: Text(
                          s.content,
                          maxLines: 4,
                          overflow: TextOverflow.ellipsis,
                          style: const TextStyle(color: Colors.white, fontSize: 12, fontWeight: FontWeight.w600),
                        ),
                      ),
                      Text(
                        s.authorName,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: const TextStyle(color: Colors.white70, fontSize: 11, fontWeight: FontWeight.bold),
                      ),
                    ],
                  ),
                ),
              ),
            ],
          ),
        ),
        const SizedBox(height: 12),

        // Filter Chips Row (matching Android)
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            for (final label in const ['Tất cả', 'Mới nhất', 'Phổ biến'])
              ChoiceChip(
                label: Text(label, style: const TextStyle(fontWeight: FontWeight.w600)),
                selected: _selectedFilter == label && !widget.bookmarkedOnly,
                onSelected: (_) => setState(() {
                  _selectedFilter = label;
                  if (widget.bookmarkedOnly) widget.onToggleBookmarkedOnly();
                }),
              ),
            FilterChip(
              label: const Text('Đã lưu', style: TextStyle(fontWeight: FontWeight.w600)),
              selected: widget.bookmarkedOnly,
              onSelected: (_) => widget.onToggleBookmarkedOnly(),
            ),
            ActionChip(
              avatar: const Icon(Icons.groups, size: 18, color: kFacebookBlue),
              label: const Text('Hội nhóm cộng đồng', style: TextStyle(fontWeight: FontWeight.w600)),
              onPressed: widget.onOpenGroups,
            ),
          ],
        ),
        const SizedBox(height: 12),

        if (filtered.isEmpty)
          const Padding(
            padding: EdgeInsets.all(32),
            child: Center(child: Text('Chưa có bài viết nào phù hợp.')),
          )
        else
          ...filtered.map((post) {
            final liked = post.likedBy.contains(store.currentUser!.id);
            final saved = store.bookmarkedPostIds.contains(post.id);
            return Card(
              margin: const EdgeInsets.only(bottom: 12),
              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
              child: Padding(
                padding: const EdgeInsets.all(14),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        CircleAvatar(
                          backgroundColor: kFacebookBlue.withValues(alpha: 0.14),
                          child: Text(
                            post.authorName.isNotEmpty ? post.authorName[0].toUpperCase() : 'U',
                            style: const TextStyle(fontWeight: FontWeight.bold, color: kFacebookBlue),
                          ),
                        ),
                        const SizedBox(width: 10),
                        Expanded(
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              Row(
                                children: [
                                  Text(post.authorName, style: const TextStyle(fontWeight: FontWeight.bold, fontSize: 15)),
                                  if (post.authorVerified) ...[
                                    const SizedBox(width: 4),
                                    const Icon(Icons.verified, size: 16, color: kFacebookBlue),
                                  ],
                                ],
                              ),
                              Text(
                                post.createdAtMs > 0
                                    ? DateTime.fromMillisecondsSinceEpoch(post.createdAtMs).toLocal().toString().substring(0, 16)
                                    : 'Vừa xong',
                                style: const TextStyle(fontSize: 11, color: Colors.grey),
                              ),
                            ],
                          ),
                        ),
                        IconButton(
                          icon: Icon(saved ? Icons.bookmark : Icons.bookmark_border, color: saved ? kAmberAccent : Colors.grey),
                          onPressed: () => store.toggleBookmark(post.id),
                        ),
                      ],
                    ),
                    const SizedBox(height: 10),
                    Text(post.content, style: const TextStyle(fontSize: 15, height: 1.4)),
                    const Divider(height: 22),
                    Row(
                      children: [
                        Expanded(
                          child: TextButton.icon(
                            onPressed: () => store.toggleLike(post),
                            icon: Icon(liked ? Icons.thumb_up : Icons.thumb_up_outlined, color: liked ? kFacebookBlue : Colors.grey, size: 18),
                            label: Text('${post.likedBy.length} Thích', style: TextStyle(color: liked ? kFacebookBlue : Colors.grey)),
                          ),
                        ),
                        Expanded(
                          child: TextButton.icon(
                            onPressed: () => _openComments(post),
                            icon: const Icon(Icons.mode_comment_outlined, color: Colors.grey, size: 18),
                            label: Text('${post.commentCount} Bình luận', style: const TextStyle(color: Colors.grey)),
                          ),
                        ),
                      ],
                    ),
                  ],
                ),
              ),
            );
          }),
      ],
    );
  }
}

// ==================== 2. CHAT SCREEN (3 Sub-tabs: Chung / Riêng / Nhóm) ====================

class GlobalChatScreen extends StatefulWidget {
  final FirebaseStore store;
  const GlobalChatScreen({super.key, required this.store});

  @override
  State<GlobalChatScreen> createState() => _GlobalChatScreenState();
}

class _GlobalChatScreenState extends State<GlobalChatScreen> {
  int _subTab = 0; // 0: Chung, 1: Riêng, 2: Nhóm
  AppUser? _selectedPeer;
  ChatGroupItem? _selectedGroup;
  final _msgCtrl = TextEditingController();

  @override
  void dispose() {
    _msgCtrl.dispose();
    super.dispose();
  }

  Widget _buildMessagesArea(List<ChatMessageItem> msgs, Future<void> Function(String) onSend) {
    final myId = widget.store.currentUser!.id;
    return Column(
      children: [
        Expanded(
          child: msgs.isEmpty
              ? const Center(child: Text('Chưa có tin nhắn nào. Hãy gửi lời chào đầu tiên!'))
              : ListView.builder(
                  padding: const EdgeInsets.all(14),
                  itemCount: msgs.length,
                  itemBuilder: (_, i) {
                    final m = msgs[i];
                    final isMine = m.senderId == myId;
                    return Align(
                      alignment: isMine ? Alignment.centerRight : Alignment.centerLeft,
                      child: Container(
                        constraints: const BoxConstraints(maxWidth: 520),
                        margin: const EdgeInsets.only(bottom: 8),
                        padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 10),
                        decoration: BoxDecoration(
                          color: isMine ? kFacebookBlue : Theme.of(context).cardColor,
                          borderRadius: BorderRadius.circular(16),
                        ),
                        child: Column(
                          crossAxisAlignment: isMine ? CrossAxisAlignment.end : CrossAxisAlignment.start,
                          children: [
                            if (!isMine)
                              Text(m.senderName, style: const TextStyle(fontSize: 11, fontWeight: FontWeight.bold, color: Colors.grey)),
                            Text(m.text, style: TextStyle(color: isMine ? Colors.white : null, fontSize: 14)),
                          ],
                        ),
                      ),
                    );
                  },
                ),
        ),
        Container(
          color: Theme.of(context).cardColor,
          padding: const EdgeInsets.all(10),
          child: Row(
            children: [
              Expanded(
                child: TextField(
                  controller: _msgCtrl,
                  onSubmitted: (v) async {
                    if (v.trim().isEmpty) return;
                    _msgCtrl.clear();
                    await onSend(v);
                  },
                  decoration: InputDecoration(
                    hintText: 'Nhập tin nhắn...',
                    isDense: true,
                    border: OutlineInputBorder(borderRadius: BorderRadius.circular(24)),
                  ),
                ),
              ),
              const SizedBox(width: 8),
              IconButton.filled(
                style: IconButton.styleFrom(backgroundColor: kFacebookBlue),
                icon: const Icon(Icons.send, color: Colors.white),
                onPressed: () async {
                  final v = _msgCtrl.text.trim();
                  if (v.isEmpty) return;
                  _msgCtrl.clear();
                  await onSend(v);
                },
              ),
            ],
          ),
        ),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final store = widget.store;
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.all(10),
          child: SegmentedButton<int>(
            segments: const [
              ButtonSegment(value: 0, label: Text('Chat Chung'), icon: Icon(Icons.public)),
              ButtonSegment(value: 1, label: Text('Chat Riêng'), icon: Icon(Icons.person)),
              ButtonSegment(value: 2, label: Text('Nhóm Chat'), icon: Icon(Icons.groups)),
            ],
            selected: {_subTab},
            onSelectionChanged: (s) => setState(() => _subTab = s.first),
          ),
        ),
        Expanded(
          child: _subTab == 0
              ? _buildMessagesArea(store.globalMessages, store.sendGlobalMessage)
              : _subTab == 1
                  ? Row(
                      children: [
                        SizedBox(
                          width: 260,
                          child: Card(
                            margin: const EdgeInsets.all(8),
                            child: ListView(
                              children: store.allUsers
                                  .where((u) => u.id != store.currentUser!.id)
                                  .map((u) => ListTile(
                                        selected: _selectedPeer?.id == u.id,
                                        leading: CircleAvatar(child: Text(u.displayName[0].toUpperCase())),
                                        title: Text(u.displayName, overflow: TextOverflow.ellipsis),
                                        subtitle: Text('@${u.username}'),
                                        onTap: () {
                                          setState(() => _selectedPeer = u);
                                          store.fetchPrivateMessages(u.id);
                                        },
                                      ))
                                  .toList(),
                            ),
                          ),
                        ),
                        Expanded(
                          child: _selectedPeer == null
                              ? const Center(child: Text('Chọn một người dùng bên trái để bắt đầu Chat Riêng.'))
                              : _buildMessagesArea(store.privateMessages, (t) => store.sendPrivateMessage(_selectedPeer!.id, t)),
                        ),
                      ],
                    )
                  : Row(
                      children: [
                        SizedBox(
                          width: 260,
                          child: Card(
                            margin: const EdgeInsets.all(8),
                            child: Column(
                              children: [
                                Padding(
                                  padding: const EdgeInsets.all(8),
                                  child: FilledButton.icon(
                                    onPressed: () {
                                      final c = TextEditingController();
                                      showDialog(
                                        context: context,
                                        builder: (ctx) => AlertDialog(
                                          title: const Text('Tạo Nhóm Chat mới'),
                                          content: TextField(controller: c, decoration: const InputDecoration(hintText: 'Tên nhóm...')),
                                          actions: [
                                            TextButton(onPressed: () => Navigator.pop(ctx), child: const Text('Huỷ')),
                                            FilledButton(
                                              onPressed: () async {
                                                await store.createChatGroup(c.text);
                                                if (ctx.mounted) Navigator.pop(ctx);
                                              },
                                              child: const Text('Tạo'),
                                            ),
                                          ],
                                        ),
                                      );
                                    },
                                    icon: const Icon(Icons.add),
                                    label: const Text('Tạo nhóm mới'),
                                  ),
                                ),
                                Expanded(
                                  child: ListView(
                                    children: store.chatGroups
                                        .map((g) => ListTile(
                                              selected: _selectedGroup?.id == g.id,
                                              leading: const CircleAvatar(child: Icon(Icons.groups)),
                                              title: Text(g.name),
                                              onTap: () {
                                                setState(() => _selectedGroup = g);
                                                store.fetchGroupMessages(g.id);
                                              },
                                            ))
                                        .toList(),
                                  ),
                                ),
                              ],
                            ),
                          ),
                        ),
                        Expanded(
                          child: _selectedGroup == null
                              ? const Center(child: Text('Chọn một Nhóm Chat bên trái.'))
                              : _buildMessagesArea(store.groupMessages, (t) => store.sendGroupMessage(_selectedGroup!.id, t)),
                        ),
                      ],
                    ),
        ),
      ],
    );
  }
}

// ==================== 3. NOTIFICATIONS SCREEN ====================

class NotificationsScreen extends StatelessWidget {
  final FirebaseStore store;
  const NotificationsScreen({super.key, required this.store});

  @override
  Widget build(BuildContext context) {
    return ListView(
      padding: const EdgeInsets.all(14),
      children: [
        if (store.systemAnnouncement.isNotEmpty)
          Card(
            color: const Color(0xFFFEF3C7),
            child: ListTile(
              leading: const Icon(Icons.campaign, color: Color(0xFF92400E)),
              title: const Text('Thông báo Quản trị viên', style: TextStyle(fontWeight: FontWeight.bold, color: Color(0xFF92400E))),
              subtitle: Text(store.systemAnnouncement, style: const TextStyle(color: Color(0xFF78350F))),
            ),
          ),
        const SizedBox(height: 10),
        const Text('Biến động số dư & Hoạt động gần đây', style: TextStyle(fontSize: 16, fontWeight: FontWeight.bold)),
        const SizedBox(height: 8),
        if (store.transactions.isEmpty)
          const Card(child: Padding(padding: EdgeInsets.all(20), child: Text('Chưa có thông báo mới.')))
        else
          ...store.transactions.take(25).map(
                (tx) => Card(
                  child: ListTile(
                    leading: CircleAvatar(
                      backgroundColor: (tx.amount >= 0 ? Colors.green : kDangerRed).withValues(alpha: 0.15),
                      child: Icon(tx.amount >= 0 ? Icons.arrow_downward : Icons.arrow_upward, color: tx.amount >= 0 ? Colors.green : kDangerRed),
                    ),
                    title: Text(tx.description, style: const TextStyle(fontWeight: FontWeight.w600)),
                    trailing: Text(
                      '${tx.amount >= 0 ? '+' : ''}${tx.amount.toInt()} Coin',
                      style: TextStyle(fontWeight: FontWeight.bold, color: tx.amount >= 0 ? Colors.green : kDangerRed),
                    ),
                  ),
                ),
              ),
      ],
    );
  }
}

// ==================== 4. DONATE SCREEN (EXACT ANDROID CARD — NO TRANSFER BUTTON ON WINDOWS) ====================

class DonateScreen extends StatefulWidget {
  const DonateScreen({super.key});

  @override
  State<DonateScreen> createState() => _DonateScreenState();
}

class _DonateScreenState extends State<DonateScreen> {
  bool _copied = false;

  @override
  Widget build(BuildContext context) {
    final qrUrl =
        'https://img.vietqr.io/image/${FirebaseStore.donateBankBin}-${FirebaseStore.donateAccountNo}-compact2.png?accountName=${Uri.encodeComponent(FirebaseStore.donateAccountName)}';

    return SingleChildScrollView(
      padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 16),
      child: Center(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: 520),
          child: Card(
            elevation: 8,
            color: Colors.white,
            shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(26)),
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 24, vertical: 24),
              child: Column(
                children: [
                  Row(
                    children: [
                      Container(
                        width: 56,
                        height: 56,
                        decoration: BoxDecoration(
                          color: const Color(0xFF006A38).withValues(alpha: 0.12),
                          borderRadius: BorderRadius.circular(14),
                        ),
                        child: const Icon(Icons.account_balance, color: Color(0xFF006A38), size: 30),
                      ),
                      const SizedBox(width: 14),
                      Expanded(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.start,
                          children: [
                            const Text(
                              FirebaseStore.donateBankName,
                              style: TextStyle(fontSize: 18, fontWeight: FontWeight.w800, color: Color(0xFF006A38)),
                            ),
                            const SizedBox(height: 4),
                            InkWell(
                              onTap: () {
                                Clipboard.setData(const ClipboardData(text: FirebaseStore.donateAccountNo));
                                setState(() => _copied = true);
                                ScaffoldMessenger.of(context).showSnackBar(
                                  const SnackBar(content: Text('Đã sao chép STK: ${FirebaseStore.donateAccountNo}')),
                                );
                              },
                              child: Row(
                                mainAxisSize: MainAxisSize.min,
                                children: [
                                  const Text(
                                    'STK: ${FirebaseStore.donateAccountNo}',
                                    style: TextStyle(fontSize: 15, fontWeight: FontWeight.bold, color: Color(0xFF0F172A)),
                                  ),
                                  const SizedBox(width: 6),
                                  Icon(_copied ? Icons.check : Icons.content_copy, size: 16, color: const Color(0xFF6366F1)),
                                ],
                              ),
                            ),
                            const SizedBox(height: 3),
                            const Text(
                              'CTK: ${FirebaseStore.donateAccountName}',
                              style: TextStyle(fontSize: 13, fontWeight: FontWeight.w600, color: Color(0xFF64748B)),
                            ),
                          ],
                        ),
                      ),
                    ],
                  ),
                  const SizedBox(height: 22),
                  Container(
                    width: 260,
                    height: 260,
                    padding: const EdgeInsets.all(14),
                    decoration: BoxDecoration(
                      color: const Color(0xFFF1F5F9),
                      borderRadius: BorderRadius.circular(20),
                    ),
                    child: Container(
                      decoration: BoxDecoration(
                        color: Colors.white,
                        borderRadius: BorderRadius.circular(14),
                      ),
                      padding: const EdgeInsets.all(6),
                      child: Image.network(
                        qrUrl,
                        fit: BoxFit.contain,
                        loadingBuilder: (_, child, progress) =>
                            progress == null ? child : const Center(child: CircularProgressIndicator(color: Color(0xFF006A38))),
                        errorBuilder: (_, __, ___) => const Center(child: Text('Không tải được ảnh VietQR', style: TextStyle(color: Colors.grey))),
                      ),
                    ),
                  ),
                  const SizedBox(height: 16),
                  const Text(
                    'Quét mã VietQR bằng ứng dụng Ngân hàng trên điện thoại để ủng hộ phát triển Chat Online.',
                    textAlign: TextAlign.center,
                    style: TextStyle(fontSize: 13, color: Color(0xFF64748B)),
                  ),
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}

// ==================== 5. SETTINGS SCREEN ====================

class SettingsScreen extends StatefulWidget {
  final FirebaseStore store;
  const SettingsScreen({super.key, required this.store});

  @override
  State<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends State<SettingsScreen> {
  late final TextEditingController _nameCtrl;
  late final TextEditingController _bioCtrl;
  final _secretCtrl = TextEditingController(text: 'JBSWY3DPEHPK3PXP');
  final _codeCtrl = TextEditingController();
  String _totpResult = '';
  String _updateStatus = '';

  @override
  void initState() {
    super.initState();
    _nameCtrl = TextEditingController(text: widget.store.currentUser?.displayName ?? '');
    _bioCtrl = TextEditingController(text: widget.store.currentUser?.bio ?? '');
  }

  @override
  void dispose() {
    _nameCtrl.dispose();
    _bioCtrl.dispose();
    _secretCtrl.dispose();
    _codeCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final store = widget.store;
    final user = store.currentUser!;
    return ListView(
      padding: const EdgeInsets.all(14),
      children: [
        Card(
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                const Text('Hồ sơ cá nhân', style: TextStyle(fontSize: 17, fontWeight: FontWeight.bold)),
                const SizedBox(height: 12),
                TextField(controller: _nameCtrl, decoration: const InputDecoration(labelText: 'Tên hiển thị', border: OutlineInputBorder())),
                const SizedBox(height: 10),
                TextField(controller: _bioCtrl, decoration: const InputDecoration(labelText: 'Tiểu sử (Bio)', border: OutlineInputBorder())),
                const SizedBox(height: 12),
                FilledButton(
                  onPressed: user.isGuest
                      ? null
                      : () async {
                          await store.updateProfile(_nameCtrl.text, _bioCtrl.text);
                          if (context.mounted) {
                            ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Đã cập nhật hồ sơ!')));
                          }
                        },
                  child: const Text('Lưu thay đổi'),
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 12),
        Card(
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                const Text('Trung tâm Bảo mật • 2FA (Rust TOTP Engine)', style: TextStyle(fontSize: 17, fontWeight: FontWeight.bold)),
                SwitchListTile(
                  contentPadding: EdgeInsets.zero,
                  title: const Text('Bật xác thực 2 lớp (2FA)'),
                  value: user.twoFactorEnabled,
                  onChanged: user.isGuest ? null : (v) => store.updateTwoFactor(v, v ? _secretCtrl.text : ''),
                ),
                TextField(controller: _secretCtrl, decoration: const InputDecoration(labelText: 'Secret Base32', border: OutlineInputBorder())),
                const SizedBox(height: 10),
                Row(
                  children: [
                    Expanded(child: TextField(controller: _codeCtrl, decoration: const InputDecoration(labelText: 'Mã 6 số kiểm tra', border: OutlineInputBorder()))),
                    const SizedBox(width: 10),
                    FilledButton(
                      onPressed: () {
                        final ok = RustBridge.verifyTotp(_secretCtrl.text, _codeCtrl.text);
                        setState(() => _totpResult = ok ? '✅ Mã TOTP hợp lệ (Rust DLL Verified)' : '❌ Mã TOTP không đúng');
                      },
                      child: const Text('Kiểm tra'),
                    ),
                  ],
                ),
                if (_totpResult.isNotEmpty) Padding(padding: const EdgeInsets.only(top: 8), child: Text(_totpResult)),
              ],
            ),
          ),
        ),
        const SizedBox(height: 12),
        Card(
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(16)),
          child: Column(
            children: [
              SwitchListTile(
                title: const Text('Chế độ tối (Dark Mode)'),
                value: store.isDarkMode,
                onChanged: (_) => store.toggleDarkMode(),
              ),
              ListTile(
                title: const Text('Phiên bản ứng dụng'),
                subtitle: Text('${FirebaseStore.currentVersion} • Core: ${RustBridge.engineVersion()}'),
                trailing: FilledButton.icon(
                  onPressed: () async {
                    setState(() => _updateStatus = 'Đang kiểm tra GitHub Releases...');
                    final info = await store.checkForUpdate();
                    if (!mounted) return;
                    if (info.hasUpdate) {
                      setState(() => _updateStatus = 'Có bản mới ${info.latestVersion}! Đang mở trình duyệt tải .exe...');
                      await launchUrl(Uri.parse(info.downloadUrl), mode: LaunchMode.externalApplication);
                    } else {
                      setState(() => _updateStatus = 'Bạn đang dùng phiên bản mới nhất (${FirebaseStore.currentVersion}).');
                    }
                  },
                  icon: const Icon(Icons.system_update_alt),
                  label: const Text('Kiểm tra cập nhật'),
                ),
              ),
              if (_updateStatus.isNotEmpty)
                Padding(padding: const EdgeInsets.only(left: 16, right: 16, bottom: 12), child: Text(_updateStatus, style: const TextStyle(color: kFacebookBlue))),
            ],
          ),
        ),
      ],
    );
  }
}

// ==================== 6. PROFILE SCREEN ====================

class ProfileScreen extends StatelessWidget {
  final FirebaseStore store;
  final VoidCallback onOpenSettings;
  const ProfileScreen({super.key, required this.store, required this.onOpenSettings});

  @override
  Widget build(BuildContext context) {
    final user = store.currentUser!;
    final myPosts = store.posts.where((p) => p.authorId == user.id).toList();
    return ListView(
      padding: const EdgeInsets.all(14),
      children: [
        Card(
          clipBehavior: Clip.antiAlias,
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(18)),
          child: Column(
            children: [
              Container(
                height: 120,
                width: double.infinity,
                decoration: const BoxDecoration(
                  gradient: LinearGradient(colors: [kFacebookBlue, kTealAccent]),
                ),
              ),
              Padding(
                padding: const EdgeInsets.all(16),
                child: Row(
                  children: [
                    CircleAvatar(
                      radius: 34,
                      backgroundColor: kFacebookBlue,
                      child: Text(user.displayName[0].toUpperCase(), style: const TextStyle(fontSize: 28, color: Colors.white, fontWeight: FontWeight.bold)),
                    ),
                    const SizedBox(width: 14),
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Row(
                            children: [
                              Text(user.displayName, style: const TextStyle(fontSize: 20, fontWeight: FontWeight.bold)),
                              if (user.isVerified) ...[const SizedBox(width: 6), const Icon(Icons.verified, color: kFacebookBlue)],
                            ],
                          ),
                          Text('@${user.username} • ${user.role}', style: const TextStyle(color: Colors.grey)),
                          if (user.bio.isNotEmpty) Padding(padding: const EdgeInsets.only(top: 4), child: Text(user.bio)),
                        ],
                      ),
                    ),
                    OutlinedButton.icon(onPressed: onOpenSettings, icon: const Icon(Icons.edit), label: const Text('Chỉnh sửa')),
                  ],
                ),
              ),
              const Divider(height: 1),
              Padding(
                padding: const EdgeInsets.symmetric(vertical: 12),
                child: Row(
                  mainAxisAlignment: MainAxisAlignment.spaceEvenly,
                  children: [
                    Column(children: [Text('${myPosts.length}', style: const TextStyle(fontSize: 18, fontWeight: FontWeight.bold)), const Text('Bài viết')]),
                    Column(children: [Text('${user.friendIds.length}', style: const TextStyle(fontSize: 18, fontWeight: FontWeight.bold)), const Text('Bạn bè')]),
                    Column(children: [Text('${store.walletBalance.toInt()}', style: const TextStyle(fontSize: 18, fontWeight: FontWeight.bold, color: kAmberAccent)), const Text('Coin')]),
                  ],
                ),
              ),
            ],
          ),
        ),
        const SizedBox(height: 12),
        const Text('Bài viết của bạn', style: TextStyle(fontSize: 16, fontWeight: FontWeight.bold)),
        const SizedBox(height: 8),
        if (myPosts.isEmpty)
          const Card(child: Padding(padding: EdgeInsets.all(20), child: Text('Bạn chưa đăng bài viết nào.')))
        else
          ...myPosts.map((p) => Card(child: ListTile(title: Text(p.content), subtitle: Text('👍 ${p.likedBy.length} • 💬 ${p.commentCount}')))),
      ],
    );
  }
}

// ==================== 7. ADMIN DASHBOARD SCREEN ====================

class AdminDashboardScreen extends StatefulWidget {
  final FirebaseStore store;
  const AdminDashboardScreen({super.key, required this.store});

  @override
  State<AdminDashboardScreen> createState() => _AdminDashboardScreenState();
}

class _AdminDashboardScreenState extends State<AdminDashboardScreen> {
  late final TextEditingController _annCtrl;
  late final TextEditingController _maintCtrl;
  final _vCodeCtrl = TextEditingController();
  final _vAmtCtrl = TextEditingController(text: '50000');

  @override
  void initState() {
    super.initState();
    _annCtrl = TextEditingController(text: widget.store.systemAnnouncement);
    _maintCtrl = TextEditingController(text: widget.store.maintenanceMessage);
  }

  @override
  void dispose() {
    _annCtrl.dispose();
    _maintCtrl.dispose();
    _vCodeCtrl.dispose();
    _vAmtCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final store = widget.store;
    return ListView(
      padding: const EdgeInsets.all(14),
      children: [
        Card(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                const Text('Thông báo toàn ứng dụng (hỗ trợ xuống dòng)', style: TextStyle(fontSize: 16, fontWeight: FontWeight.bold)),
                const SizedBox(height: 8),
                TextField(controller: _annCtrl, maxLines: 3, decoration: const InputDecoration(border: OutlineInputBorder())),
                const SizedBox(height: 8),
                Row(
                  children: [
                    FilledButton(onPressed: () => store.updateSystemAnnouncement(_annCtrl.text), child: const Text('Phát thông báo')),
                    const SizedBox(width: 8),
                    OutlinedButton(
                      onPressed: () {
                        _annCtrl.clear();
                        store.updateSystemAnnouncement('');
                      },
                      child: const Text('Xoá thông báo'),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 12),
        Card(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                const Text('Tạo mã Voucher Coin', style: TextStyle(fontSize: 16, fontWeight: FontWeight.bold)),
                const SizedBox(height: 8),
                Row(
                  children: [
                    Expanded(child: TextField(controller: _vCodeCtrl, decoration: const InputDecoration(labelText: 'Mã Voucher', border: OutlineInputBorder()))),
                    const SizedBox(width: 8),
                    Expanded(child: TextField(controller: _vAmtCtrl, decoration: const InputDecoration(labelText: 'Số Coin', border: OutlineInputBorder()))),
                    const SizedBox(width: 8),
                    FilledButton(
                      onPressed: () async {
                        await store.createVoucher(_vCodeCtrl.text, double.tryParse(_vAmtCtrl.text) ?? 50000, 100);
                        if (context.mounted) {
                          ScaffoldMessenger.of(context).showSnackBar(const SnackBar(content: Text('Đã tạo mã Voucher!')));
                        }
                      },
                      child: const Text('Tạo mã'),
                    ),
                  ],
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: 12),
        Card(
          child: Padding(
            padding: const EdgeInsets.all(16),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text('Quản lý người dùng (${store.allUsers.length})', style: const TextStyle(fontSize: 16, fontWeight: FontWeight.bold)),
                const SizedBox(height: 8),
                ...store.allUsers.map(
                  (u) => ListTile(
                    title: Text('${u.displayName} (@${u.username})'),
                    subtitle: Text('Role: ${u.role} • ${u.isBanned ? 'ĐÃ KHOÁ' : 'Hoạt động'}'),
                    trailing: Wrap(
                      spacing: 6,
                      children: [
                        TextButton(
                          onPressed: () => store.toggleUserField(u, 'isVerified', !u.isVerified),
                          child: Text(u.isVerified ? 'Bỏ tích xanh' : 'Tích xanh'),
                        ),
                        TextButton(
                          onPressed: () => store.toggleUserField(u, 'isBanned', !u.isBanned),
                          child: Text(u.isBanned ? 'Mở khoá' : 'Khoá', style: const TextStyle(color: kDangerRed)),
                        ),
                      ],
                    ),
                  ),
                ),
              ],
            ),
          ),
        ),
      ],
    );
  }
}
