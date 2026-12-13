import 'package:flutter/material.dart';
import '../main.dart';
import '../services/firebase_store.dart';
import 'primary_screens.dart';
import 'feature_dialogs.dart';

class _NavTab {
  final String route;
  final String label;
  final IconData icon;
  final IconData outlinedIcon;
  const _NavTab(this.route, this.label, this.icon, this.outlinedIcon);
}

class MainScaffold extends StatefulWidget {
  final FirebaseStore store;
  const MainScaffold({super.key, required this.store});

  @override
  State<MainScaffold> createState() => _MainScaffoldState();
}

class _MainScaffoldState extends State<MainScaffold> {
  int _selectedIndex = 0;
  bool _feedSearchExpanded = false;
  bool _showBookmarkedOnly = false;

  List<_NavTab> _buildTabs(AppUser user) {
    final list = <_NavTab>[
      const _NavTab('feed', 'Bảng tin', Icons.home, Icons.home_outlined),
      const _NavTab('chat', 'Chat', Icons.forum, Icons.forum_outlined),
      const _NavTab('notifications', 'Thông báo', Icons.notifications, Icons.notifications_outlined),
      const _NavTab('donate', 'Donate', Icons.favorite, Icons.favorite_border),
      const _NavTab('settings', 'Cài đặt', Icons.settings, Icons.settings_outlined),
    ];
    if (user.isAdmin) {
      list.add(const _NavTab('admin', 'Admin', Icons.admin_panel_settings, Icons.admin_panel_settings_outlined));
    } else if (user.isCollaborator) {
      list.add(const _NavTab('admin', 'CTV', Icons.admin_panel_settings, Icons.admin_panel_settings_outlined));
    }
    list.add(const _NavTab('profile', 'Cá nhân', Icons.account_circle, Icons.account_circle_outlined));
    return list;
  }

  void _showGuestToast() {
    ScaffoldMessenger.of(context).showSnackBar(
      const SnackBar(content: Text('Tài khoản Khách bị giới hạn tính năng này. Vui lòng đăng ký tài khoản chính!')),
    );
  }

  void _openCreatePostModal() {
    final ctrl = TextEditingController();
    showDialog(
      context: context,
      builder: (ctx) => AlertDialog(
        title: const Text('Tạo bài viết mới', style: TextStyle(fontWeight: FontWeight.bold)),
        content: SizedBox(
          width: 480,
          child: TextField(
            controller: ctrl,
            maxLines: 5,
            decoration: const InputDecoration(
              hintText: 'Bạn đang nghĩ gì? Chia sẻ với cộng đồng...',
              border: OutlineInputBorder(),
            ),
          ),
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(ctx), child: const Text('Huỷ')),
          FilledButton(
            onPressed: () async {
              if (ctrl.text.trim().isNotEmpty) {
                await widget.store.createPost(ctrl.text);
              }
              if (ctx.mounted) Navigator.pop(ctx);
            },
            child: const Text('Đăng bài'),
          ),
        ],
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final store = widget.store;
    final user = store.currentUser!;
    final tabs = _buildTabs(user);
    if (_selectedIndex >= tabs.length) _selectedIndex = 0;
    final currentTab = tabs[_selectedIndex];
    final isDark = Theme.of(context).brightness == Brightness.dark;
    final topSurface = isDark ? kDarkSurfaceCard : Colors.white;
    final topIconTint = Theme.of(context).colorScheme.onSurface;
    final isGuest = user.isGuest;

    return Scaffold(
      backgroundColor: isDark ? kDarkSoftBg : kSoftBg,
      body: Column(
        children: [
          // Exact Android 2-Row Facebook-Style Top Bar (edge-to-edge full width)
          Material(
            color: topSurface,
            elevation: 0,
            child: Column(
              children: [
                // Row 1: [≡] [Tên tab đậm màu xanh Facebook] ... [+] [🔍] [💬]
                Padding(
                  padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
                  child: Row(
                    children: [
                      PopupMenuButton<String>(
                        icon: Icon(Icons.menu, size: 28, color: topIconTint),
                        tooltip: 'Menu',
                        onSelected: (val) {
                          switch (val) {
                            case 'theme':
                              store.toggleDarkMode();
                              break;
                            case 'reels':
                              showDialog(context: context, builder: (_) => ReelsScreenDialog(store: store));
                              break;
                            case 'fanpages':
                              showDialog(context: context, builder: (_) => FanpagesHubDialog(store: store));
                              break;
                            case 'orders':
                              if (isGuest) {
                                _showGuestToast();
                              } else {
                                showDialog(context: context, builder: (_) => OrdersAndPaymentsDialog(store: store));
                              }
                              break;
                            case 'voucher':
                              if (isGuest) {
                                _showGuestToast();
                              } else {
                                showDialog(context: context, builder: (_) => RedeemVoucherDialog(store: store));
                              }
                              break;
                            case 'games':
                              if (isGuest) {
                                _showGuestToast();
                              } else {
                                showDialog(context: context, builder: (_) => GamesHubDialog(store: store));
                              }
                              break;
                            case 'groups':
                              if (isGuest) {
                                _showGuestToast();
                              } else {
                                showDialog(context: context, builder: (_) => CommunityGroupsDialog(store: store));
                              }
                              break;
                            case 'saved':
                              setState(() {
                                _selectedIndex = 0;
                                _showBookmarkedOnly = !_showBookmarkedOnly;
                              });
                              break;
                            case 'settings':
                              setState(() => _selectedIndex = tabs.indexWhere((t) => t.route == 'settings'));
                              break;
                            case 'logout':
                              store.logout();
                              break;
                          }
                        },
                        itemBuilder: (ctx) => [
                          PopupMenuItem(
                            value: 'theme',
                            child: ListTile(
                              dense: true,
                              contentPadding: EdgeInsets.zero,
                              leading: Icon(isDark ? Icons.light_mode : Icons.dark_mode, color: isDark ? const Color(0xFFFBBF24) : kFacebookBlue),
                              title: Text(isDark ? 'Chuyển chế độ Sáng' : 'Chuyển chế độ Tối', style: const TextStyle(fontWeight: FontWeight.w600)),
                            ),
                          ),
                          const PopupMenuItem(
                            value: 'reels',
                            child: ListTile(
                              dense: true,
                              contentPadding: EdgeInsets.zero,
                              leading: Icon(Icons.movie, color: Color(0xFFEC4899)),
                              title: Text('Reels • Video ngắn', style: TextStyle(fontWeight: FontWeight.w600)),
                            ),
                          ),
                          const PopupMenuItem(
                            value: 'fanpages',
                            child: ListTile(
                              dense: true,
                              contentPadding: EdgeInsets.zero,
                              leading: Icon(Icons.flag, color: Color(0xFFF97316)),
                              title: Text('Trang', style: TextStyle(fontWeight: FontWeight.w600)),
                            ),
                          ),
                          PopupMenuItem(
                            value: 'orders',
                            child: Opacity(
                              opacity: isGuest ? 0.45 : 1,
                              child: const ListTile(
                                dense: true,
                                contentPadding: EdgeInsets.zero,
                                leading: Icon(Icons.account_balance_wallet, color: kFacebookBlue),
                                title: Text('Đơn hàng và thanh toán', style: TextStyle(fontWeight: FontWeight.w600)),
                              ),
                            ),
                          ),
                          PopupMenuItem(
                            value: 'voucher',
                            child: Opacity(
                              opacity: isGuest ? 0.45 : 1,
                              child: const ListTile(
                                dense: true,
                                contentPadding: EdgeInsets.zero,
                                leading: Icon(Icons.confirmation_number, color: Color(0xFF9333EA)),
                                title: Text('Nhập Voucher', style: TextStyle(fontWeight: FontWeight.w600)),
                              ),
                            ),
                          ),
                          PopupMenuItem(
                            value: 'games',
                            child: Opacity(
                              opacity: isGuest ? 0.45 : 1,
                              child: const ListTile(
                                dense: true,
                                contentPadding: EdgeInsets.zero,
                                leading: Icon(Icons.sports_esports, color: kDangerRed),
                                title: Text('Trò chơi', style: TextStyle(fontWeight: FontWeight.w600)),
                              ),
                            ),
                          ),
                          PopupMenuItem(
                            value: 'groups',
                            child: Opacity(
                              opacity: isGuest ? 0.45 : 1,
                              child: const ListTile(
                                dense: true,
                                contentPadding: EdgeInsets.zero,
                                leading: Icon(Icons.groups, color: kFacebookBlue),
                                title: Text('Hội nhóm cộng đồng', style: TextStyle(fontWeight: FontWeight.w600)),
                              ),
                            ),
                          ),
                          const PopupMenuItem(
                            value: 'saved',
                            child: ListTile(
                              dense: true,
                              contentPadding: EdgeInsets.zero,
                              leading: Icon(Icons.bookmark, color: kAmberAccent),
                              title: Text('Bài viết đã lưu', style: TextStyle(fontWeight: FontWeight.w600)),
                            ),
                          ),
                          PopupMenuItem(
                            value: 'settings',
                            child: ListTile(
                              dense: true,
                              contentPadding: EdgeInsets.zero,
                              leading: Icon(Icons.settings, color: topIconTint),
                              title: const Text('Cài đặt & Bảo mật', style: TextStyle(fontWeight: FontWeight.w600)),
                            ),
                          ),
                          const PopupMenuDivider(),
                          PopupMenuItem(
                            value: 'logout',
                            child: ListTile(
                              dense: true,
                              contentPadding: EdgeInsets.zero,
                              leading: const Icon(Icons.logout, color: kDangerRed),
                              title: Text('Đăng xuất (${user.displayName})', style: const TextStyle(color: kDangerRed, fontWeight: FontWeight.bold)),
                            ),
                          ),
                        ],
                      ),
                      const SizedBox(width: 4),
                      Text(
                        currentTab.label,
                        style: const TextStyle(
                          fontSize: 26,
                          fontWeight: FontWeight.w800,
                          letterSpacing: -0.5,
                          color: kFacebookBlue,
                        ),
                      ),
                      const Spacer(),
                      // Coin Balance Pill
                      if (!isGuest)
                        InkWell(
                          borderRadius: BorderRadius.circular(20),
                          onTap: () => showDialog(context: context, builder: (_) => OrdersAndPaymentsDialog(store: store)),
                          child: Container(
                            padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 6),
                            margin: const EdgeInsets.only(right: 6),
                            decoration: BoxDecoration(
                              color: kAmberAccent.withValues(alpha: 0.14),
                              borderRadius: BorderRadius.circular(20),
                            ),
                            child: Row(
                              mainAxisSize: MainAxisSize.min,
                              children: [
                                const Icon(Icons.monetization_on, size: 16, color: kAmberAccent),
                                const SizedBox(width: 4),
                                Text(
                                  '${store.walletBalance.toInt()} Coin',
                                  style: const TextStyle(fontSize: 12, fontWeight: FontWeight.bold, color: kAmberAccent),
                                ),
                              ],
                            ),
                          ),
                        ),
                      // [+] Tạo bài viết nhanh
                      IconButton(
                        tooltip: 'Tạo bài viết',
                        icon: Icon(Icons.add_box_outlined, size: 26, color: topIconTint),
                        onPressed: () {
                          if (isGuest) {
                            _showGuestToast();
                          } else {
                            _openCreatePostModal();
                          }
                        },
                      ),
                      // [🔍] Tìm kiếm
                      IconButton(
                        tooltip: 'Tìm kiếm',
                        icon: Icon(Icons.search, size: 26, color: _feedSearchExpanded && currentTab.route == 'feed' ? kFacebookBlue : topIconTint),
                        onPressed: () {
                          setState(() {
                            if (_selectedIndex != 0) {
                              _selectedIndex = 0;
                              _feedSearchExpanded = true;
                            } else {
                              _feedSearchExpanded = !_feedSearchExpanded;
                            }
                          });
                        },
                      ),
                      // [💬] Chat nhanh
                      IconButton(
                        tooltip: 'Chat',
                        icon: Icon(Icons.mark_chat_unread, size: 25, color: currentTab.route == 'chat' ? kFacebookBlue : topIconTint),
                        onPressed: () => setState(() => _selectedIndex = tabs.indexWhere((t) => t.route == 'chat')),
                      ),
                    ],
                  ),
                ),

                // Row 2: Facebook Top Navigation Bar (exact Android tabs & bottom blue indicator)
                Row(
                  children: List.generate(tabs.length, (i) {
                    final t = tabs[i];
                    final selected = i == _selectedIndex;
                    final hasBadge = (t.route == 'notifications' && store.friendRequests.isNotEmpty) ||
                        (t.route == 'settings' && (store.updateInfo?.hasUpdate ?? false));
                    return Expanded(
                      child: InkWell(
                        onTap: () => setState(() {
                          _selectedIndex = i;
                          if (t.route != 'feed') _showBookmarkedOnly = false;
                        }),
                        child: Column(
                          mainAxisSize: MainAxisSize.min,
                          children: [
                            Padding(
                              padding: const EdgeInsets.symmetric(vertical: 8),
                              child: Row(
                                mainAxisAlignment: MainAxisAlignment.center,
                                children: [
                                  Stack(
                                    clipBehavior: Clip.none,
                                    children: [
                                      Icon(
                                        selected ? t.icon : t.outlinedIcon,
                                        size: 24,
                                        color: selected ? kFacebookBlue : Colors.grey,
                                      ),
                                      if (hasBadge)
                                        Positioned(
                                          right: -4,
                                          top: -2,
                                          child: Container(
                                            width: 9,
                                            height: 9,
                                            decoration: const BoxDecoration(color: kDangerRed, shape: BoxShape.circle),
                                          ),
                                        ),
                                    ],
                                  ),
                                  const SizedBox(width: 6),
                                  Flexible(
                                    child: Text(
                                      t.label,
                                      overflow: TextOverflow.ellipsis,
                                      style: TextStyle(
                                        fontSize: 13,
                                        fontWeight: selected ? FontWeight.bold : FontWeight.w500,
                                        color: selected ? kFacebookBlue : Colors.grey,
                                      ),
                                    ),
                                  ),
                                ],
                              ),
                            ),
                            Container(
                              height: 3,
                              color: selected ? kFacebookBlue : Colors.transparent,
                            ),
                          ],
                        ),
                      ),
                    );
                  }),
                ),
                Divider(height: 1, thickness: 1, color: isDark ? kDividerDark : kDividerLight),

                // Multi-line Yellow System Announcement Banner with X close button
                if (store.systemAnnouncement.trim().isNotEmpty && store.systemAnnouncement != store.dismissedAnnouncement)
                  Container(
                    width: double.infinity,
                    color: const Color(0xFFFEF3C7),
                    padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 8),
                    child: Row(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Expanded(
                          child: Text(
                            '📢 ${store.systemAnnouncement}',
                            style: const TextStyle(
                              color: Color(0xFF92400E),
                              fontSize: 13,
                              height: 1.4,
                              fontWeight: FontWeight.w600,
                            ),
                          ),
                        ),
                        IconButton(
                          padding: EdgeInsets.zero,
                          constraints: const BoxConstraints(minWidth: 26, minHeight: 26),
                          icon: const Icon(Icons.close, size: 16, color: Color(0xFF92400E)),
                          onPressed: () {
                            store.dismissedAnnouncement = store.systemAnnouncement;
                            setState(() {});
                          },
                        ),
                      ],
                    ),
                  ),
              ],
            ),
          ),

          // Full-width Active Screen Body (NO wasted empty space!)
          Expanded(
            child: _buildBody(currentTab.route),
          ),
        ],
      ),
    );
  }

  Widget _buildBody(String route) {
    final store = widget.store;
    switch (route) {
      case 'feed':
        return SocialFeedScreen(
          store: store,
          searchExpanded: _feedSearchExpanded,
          bookmarkedOnly: _showBookmarkedOnly,
          onToggleBookmarkedOnly: () => setState(() => _showBookmarkedOnly = !_showBookmarkedOnly),
          onOpenGroups: () => showDialog(context: context, builder: (_) => CommunityGroupsDialog(store: store)),
        );
      case 'chat':
        return GlobalChatScreen(store: store);
      case 'notifications':
        return NotificationsScreen(store: store);
      case 'donate':
        return const DonateScreen();
      case 'settings':
        return SettingsScreen(store: store);
      case 'admin':
        return AdminDashboardScreen(store: store);
      case 'profile':
        return ProfileScreen(
          store: store,
          onOpenSettings: () => setState(() => _selectedIndex = 4),
        );
      default:
        return SocialFeedScreen(
          store: store,
          searchExpanded: _feedSearchExpanded,
          bookmarkedOnly: _showBookmarkedOnly,
          onToggleBookmarkedOnly: () => setState(() => _showBookmarkedOnly = !_showBookmarkedOnly),
          onOpenGroups: () => showDialog(context: context, builder: (_) => CommunityGroupsDialog(store: store)),
        );
    }
  }
}
