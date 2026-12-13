import 'dart:async';
import 'dart:convert';
import 'package:crypto/crypto.dart';
import 'package:flutter/foundation.dart';
import 'package:http/http.dart' as http;
import 'package:shared_preferences/shared_preferences.dart';
import 'rust_bridge.dart';

class AppUser {
  final String id;
  final String username;
  final String displayName;
  final String email;
  final String avatarUrl;
  final String bio;
  final String role; // ADMIN, COLLABORATOR, USER, GUEST
  final bool isVerified;
  final bool isBanned;
  final bool twoFactorEnabled;
  final String twoFactorSecret;
  final List<String> friendIds;

  AppUser({
    required this.id,
    required this.username,
    required this.displayName,
    this.email = '',
    this.avatarUrl = '😀',
    this.bio = '',
    this.role = 'USER',
    this.isVerified = false,
    this.isBanned = false,
    this.twoFactorEnabled = false,
    this.twoFactorSecret = '',
    this.friendIds = const [],
  });

  bool get isAdmin => role.toUpperCase() == 'ADMIN';
  bool get isCollaborator => role.toUpperCase() == 'COLLABORATOR';
  bool get isGuest => role.toUpperCase() == 'GUEST';

  Map<String, dynamic> toJson() => {
        'id': id,
        'username': username,
        'displayName': displayName,
        'email': email,
        'avatarUrl': avatarUrl,
        'bio': bio,
        'role': role,
        'isVerified': isVerified,
        'isBanned': isBanned,
        'twoFactorEnabled': twoFactorEnabled,
        'twoFactorSecret': twoFactorSecret,
        'friendIds': friendIds,
      };

  factory AppUser.fromJson(Map<String, dynamic> j) => AppUser(
        id: j['id'] ?? '',
        username: j['username'] ?? '',
        displayName: j['displayName'] ?? j['username'] ?? 'User',
        email: j['email'] ?? '',
        avatarUrl: j['avatarUrl'] ?? '😀',
        bio: j['bio'] ?? '',
        role: (j['role'] ?? 'USER').toString().toUpperCase(),
        isVerified: j['isVerified'] == true,
        isBanned: j['isBanned'] == true,
        twoFactorEnabled: j['twoFactorEnabled'] == true,
        twoFactorSecret: j['twoFactorSecret'] ?? '',
        friendIds: List<String>.from(j['friendIds'] ?? const []),
      );
}

class SocialPostItem {
  final String id;
  final String authorId;
  final String authorName;
  final String authorAvatar;
  final bool authorVerified;
  final String content;
  final String imageUrl;
  final List<String> likedBy;
  final int commentCount;
  final int shareCount;
  final int createdAtMs;

  SocialPostItem({
    required this.id,
    required this.authorId,
    required this.authorName,
    this.authorAvatar = '😀',
    this.authorVerified = false,
    required this.content,
    this.imageUrl = '',
    this.likedBy = const [],
    this.commentCount = 0,
    this.shareCount = 0,
    this.createdAtMs = 0,
  });
}

class PostCommentItem {
  final String id;
  final String authorName;
  final String content;
  final int createdAtMs;
  PostCommentItem({required this.id, required this.authorName, required this.content, this.createdAtMs = 0});
}

class StoryItem {
  final String id;
  final String authorId;
  final String authorName;
  final String content;
  final int createdAtMs;
  StoryItem({required this.id, required this.authorId, required this.authorName, required this.content, this.createdAtMs = 0});
}

class ChatMessageItem {
  final String id;
  final String senderId;
  final String senderName;
  final String text;
  final int createdAtMs;
  ChatMessageItem({required this.id, required this.senderId, required this.senderName, required this.text, this.createdAtMs = 0});
}

class ChatGroupItem {
  final String id;
  final String name;
  final List<String> memberIds;
  ChatGroupItem({required this.id, required this.name, this.memberIds = const []});
}

class WalletTxItem {
  final String id;
  final String userId;
  final String type;
  final double amount;
  final String description;
  final int createdAtMs;
  WalletTxItem({required this.id, required this.userId, required this.type, required this.amount, required this.description, this.createdAtMs = 0});
}

class CommunityGroupItem {
  final String id;
  final String name;
  final String description;
  final List<String> members;
  CommunityGroupItem({required this.id, required this.name, this.description = '', this.members = const []});
}

class FanpageItem {
  final String id;
  final String name;
  final String category;
  final String description;
  final List<String> followers;
  FanpageItem({required this.id, required this.name, this.category = 'Cộng đồng', this.description = '', this.followers = const []});
}

class TienLenRoomItem {
  final String id;
  final String name;
  final String hostName;
  final int maxPlayers;
  final int botCount;
  final double betAmount;
  final List<String> players;
  TienLenRoomItem({
    required this.id,
    required this.name,
    required this.hostName,
    this.maxPlayers = 4,
    this.botCount = 3,
    this.betAmount = 10000,
    this.players = const [],
  });
}

class FriendReqItem {
  final String id;
  final String fromUserId;
  final String fromName;
  final String toUserId;
  FriendReqItem({required this.id, required this.fromUserId, required this.fromName, required this.toUserId});
}

class UpdateInfo {
  final String latestVersion;
  final String downloadUrl;
  final bool hasUpdate;
  UpdateInfo({required this.latestVersion, required this.downloadUrl, required this.hasUpdate});
}

class FirebaseStore extends ChangeNotifier {
  static const String currentVersion = 'v3.3-rust';
  static const String githubRepo = 'NgocNam2006/chat_online_rust';
  static const String donateBankName = 'Vietcombank';
  static const int donateBankBin = 970436;
  static const String donateAccountNo = '1070305973';
  static const String donateAccountName = 'HO NGOC NAM';

  static const String projectId = String.fromEnvironment('FIREBASE_PROJECT_ID', defaultValue: 'chat-online-rust-747');
  static const String apiKey = String.fromEnvironment('FIREBASE_API_KEY', defaultValue: '');
  static const String windowsAppId = String.fromEnvironment('FIREBASE_WINDOWS_APP_ID', defaultValue: '');

  static const String _sessionKey = 'chat_online_flutter_session_v33';
  static const String _darkKey = 'chat_online_flutter_dark_v33';
  static const String _savedPostsKey = 'chat_online_flutter_saved_v33';

  AppUser? currentUser;
  bool isDarkMode = false;
  bool isLoading = false;
  bool maintenanceMode = false;
  String maintenanceMessage = 'Hệ thống đang bảo trì nâng cấp máy chủ. Vui lòng quay lại sau!';
  String systemAnnouncement = '';
  String dismissedAnnouncement = '';

  double walletBalance = 0;
  List<AppUser> allUsers = [];
  List<SocialPostItem> posts = [];
  List<StoryItem> stories = [];
  List<ChatMessageItem> globalMessages = [];
  List<ChatMessageItem> privateMessages = [];
  List<ChatGroupItem> chatGroups = [];
  List<ChatMessageItem> groupMessages = [];
  List<WalletTxItem> transactions = [];
  List<CommunityGroupItem> communityGroups = [];
  List<FanpageItem> fanpages = [];
  List<String> dodenAnnouncements = [];
  List<ChatMessageItem> dodenChat = [];
  List<TienLenRoomItem> tienLenRooms = [];
  List<FriendReqItem> friendRequests = [];
  Set<String> bookmarkedPostIds = {};
  UpdateInfo? updateInfo;

  Timer? _syncTimer;

  String get _base => 'https://firestore.googleapis.com/v1/projects/$projectId/databases/(default)/documents';
  Uri _uri(String path, [Map<String, String>? extraQuery]) {
    final q = <String, String>{...?extraQuery};
    if (apiKey.isNotEmpty) q['key'] = apiKey;
    return Uri.parse('$_base$path').replace(queryParameters: q.isEmpty ? null : q);
  }

  static String sha256Hex(String input) => sha256.convert(utf8.encode(input)).toString();

  Future<void> init() async {
    final prefs = await SharedPreferences.getInstance();
    isDarkMode = prefs.getBool(_darkKey) ?? false;
    bookmarkedPostIds = (prefs.getStringList(_savedPostsKey) ?? const []).toSet();
    final savedJson = prefs.getString(_sessionKey);
    if (savedJson != null && savedJson.isNotEmpty) {
      try {
        currentUser = AppUser.fromJson(jsonDecode(savedJson));
      } catch (_) {}
    }
    notifyListeners();
    await refreshAll();
    checkForUpdate();
    _syncTimer?.cancel();
    _syncTimer = Timer.periodic(const Duration(seconds: 6), (_) => refreshAll());
  }

  @override
  void dispose() {
    _syncTimer?.cancel();
    super.dispose();
  }

  Future<void> toggleDarkMode() async {
    isDarkMode = !isDarkMode;
    notifyListeners();
    final prefs = await SharedPreferences.getInstance();
    await prefs.setBool(_darkKey, isDarkMode);
  }

  Future<void> toggleBookmark(String postId) async {
    if (bookmarkedPostIds.contains(postId)) {
      bookmarkedPostIds.remove(postId);
    } else {
      bookmarkedPostIds.add(postId);
    }
    notifyListeners();
    final prefs = await SharedPreferences.getInstance();
    await prefs.setStringList(_savedPostsKey, bookmarkedPostIds.toList());
  }

  Future<void> _saveSession(AppUser user) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(_sessionKey, jsonEncode(user.toJson()));
  }

  Future<void> logout() async {
    currentUser = null;
    walletBalance = 0;
    transactions = [];
    notifyListeners();
    final prefs = await SharedPreferences.getInstance();
    await prefs.remove(_sessionKey);
  }

  // MARK: - Firestore JSON Parsers

  static String _str(Map<String, dynamic> f, String k, [String def = '']) {
    final v = f[k];
    if (v is Map) {
      if (v['stringValue'] != null) return v['stringValue'].toString();
    }
    return def;
  }

  static bool _bool(Map<String, dynamic> f, String k) {
    final v = f[k];
    if (v is Map && v['booleanValue'] is bool) return v['booleanValue'] as bool;
    return false;
  }

  static double _num(Map<String, dynamic> f, String k) {
    final v = f[k];
    if (v is Map) {
      if (v['doubleValue'] is num) return (v['doubleValue'] as num).toDouble();
      if (v['integerValue'] != null) return double.tryParse(v['integerValue'].toString()) ?? 0;
    }
    return 0;
  }

  static int _int(Map<String, dynamic> f, String k) => _num(f, k).toInt();

  static List<String> _strList(Map<String, dynamic> f, String k) {
    final v = f[k];
    if (v is Map && v['arrayValue'] is Map && v['arrayValue']['values'] is List) {
      return (v['arrayValue']['values'] as List)
          .whereType<Map>()
          .map((e) => e['stringValue']?.toString() ?? '')
          .where((s) => s.isNotEmpty)
          .toList();
    }
    return [];
  }

  static String _docId(Map<String, dynamic> doc) {
    final name = doc['name']?.toString() ?? '';
    final idx = name.lastIndexOf('/');
    return idx >= 0 ? name.substring(idx + 1) : name;
  }

  static int _tsMs(Map<String, dynamic> f, String k) {
    final v = f[k];
    if (v is Map) {
      if (v['integerValue'] != null) return int.tryParse(v['integerValue'].toString()) ?? 0;
      if (v['timestampValue'] != null) {
        return DateTime.tryParse(v['timestampValue'].toString())?.millisecondsSinceEpoch ?? 0;
      }
    }
    return 0;
  }

  static AppUser _parseUser(String id, Map<String, dynamic> f) => AppUser(
        id: id,
        username: _str(f, 'username'),
        displayName: _str(f, 'displayName', _str(f, 'username', 'Người dùng')),
        email: _str(f, 'email'),
        avatarUrl: _str(f, 'avatarUrl', '😀'),
        bio: _str(f, 'bio'),
        role: _str(f, 'role', 'USER').toUpperCase(),
        isVerified: _bool(f, 'isVerified'),
        isBanned: _bool(f, 'isBanned'),
        twoFactorEnabled: _bool(f, 'twoFactorEnabled'),
        twoFactorSecret: _str(f, 'twoFactorSecret'),
        friendIds: _strList(f, 'friendIds'),
      );

  // MARK: - Auth

  Future<(bool, String)> login(String username, String password, {String totpCode = ''}) async {
    final clean = username.trim().toLowerCase();
    if (clean.isEmpty || password.isEmpty) {
      return (false, 'Vui lòng nhập đầy đủ tên đăng nhập và mật khẩu.');
    }
    isLoading = true;
    notifyListeners();
    try {
      final resp = await http.get(_uri('/users', {'pageSize': '200'}));
      if (resp.statusCode != 200) return (false, 'Không kết nối được Firebase (${resp.statusCode}).');
      final body = jsonDecode(resp.body) as Map<String, dynamic>;
      final docs = (body['documents'] as List?) ?? const [];
      for (final d in docs) {
        final f = (d['fields'] as Map<String, dynamic>?) ?? const {};
        final uName = _str(f, 'username').toLowerCase();
        final uEmail = _str(f, 'email').toLowerCase();
        if (uName == clean || (uEmail.isNotEmpty && uEmail == clean)) {
          final storedHash = _str(f, 'passwordHash', _str(f, 'password'));
          final inHash = sha256Hex(password);
          if (storedHash != inHash && storedHash != password) {
            return (false, 'Mật khẩu không chính xác.');
          }
          final user = _parseUser(_docId(d), f);
          if (user.isBanned) return (false, 'Tài khoản của bạn đã bị khóa bởi Quản trị viên.');
          if (user.twoFactorEnabled && user.twoFactorSecret.isNotEmpty) {
            if (totpCode.trim().isEmpty) return (false, 'REQUIRE_2FA');
            if (!RustBridge.verifyTotp(user.twoFactorSecret, totpCode.trim())) {
              return (false, 'Mã xác thực 2FA không hợp lệ.');
            }
          }
          currentUser = user;
          await _saveSession(user);
          await refreshAll();
          return (true, 'Đăng nhập thành công!');
        }
      }
      return (false, 'Tài khoản không tồn tại.');
    } catch (e) {
      return (false, 'Lỗi kết nối: $e');
    } finally {
      isLoading = false;
      notifyListeners();
    }
  }

  Future<(bool, String)> register(String username, String displayName, String email, String password) async {
    final clean = username.trim().toLowerCase();
    final cleanName = displayName.trim().isEmpty ? clean : displayName.trim();
    final cleanEmail = email.trim().toLowerCase();
    if (clean.length < 3 || password.length < 6) {
      return (false, 'Tên đăng nhập ≥ 3 ký tự và mật khẩu ≥ 6 ký tự.');
    }
    isLoading = true;
    notifyListeners();
    try {
      await _fetchUsers();
      if (allUsers.any((u) => u.username.toLowerCase() == clean)) {
        return (false, 'Tên đăng nhập "$clean" đã tồn tại.');
      }
      final uid = DateTime.now().microsecondsSinceEpoch.toRadixString(16) + clean.hashCode.abs().toRadixString(16);
      final nowMs = DateTime.now().millisecondsSinceEpoch;
      final role = allUsers.isEmpty ? 'ADMIN' : 'USER';
      final payload = {
        'fields': {
          'username': {'stringValue': clean},
          'displayName': {'stringValue': cleanName},
          'email': {'stringValue': cleanEmail},
          'passwordHash': {'stringValue': sha256Hex(password)},
          'avatarUrl': {'stringValue': '😀'},
          'bio': {'stringValue': ''},
          'role': {'stringValue': role},
          'isVerified': {'booleanValue': false},
          'isBanned': {'booleanValue': false},
          'twoFactorEnabled': {'booleanValue': false},
          'twoFactorSecret': {'stringValue': ''},
          'friendIds': {'arrayValue': {'values': []}},
          'createdAt': {'integerValue': nowMs.toString()},
        }
      };
      final r = await http.patch(
        _uri('/users/$uid'),
        headers: {'Content-Type': 'application/json'},
        body: jsonEncode(payload),
      );
      if (r.statusCode >= 300) return (false, 'Lỗi đăng ký (${r.statusCode}).');
      await _setWalletBalance(uid, 100000);
      currentUser = AppUser(id: uid, username: clean, displayName: cleanName, email: cleanEmail, role: role);
      await _saveSession(currentUser!);
      walletBalance = 100000;
      await refreshAll();
      return (true, 'Đăng ký thành công! Tặng 100,000 Coin khởi đầu.');
    } catch (e) {
      return (false, 'Lỗi đăng ký: $e');
    } finally {
      isLoading = false;
      notifyListeners();
    }
  }

  Future<void> loginAsGuest() async {
    final gid = 'guest_${DateTime.now().millisecondsSinceEpoch}';
    currentUser = AppUser(id: gid, username: gid, displayName: 'Khách (${gid.substring(gid.length - 4)})', role: 'GUEST');
    await _saveSession(currentUser!);
    await refreshAll();
  }

  // MARK: - Sync All Collections

  Future<void> refreshAll() async {
    await Future.wait([
      _fetchSystemConfig(),
      _fetchUsers(),
      _fetchPosts(),
      _fetchStories(),
      _fetchGlobalChat(),
      _fetchChatGroups(),
      _fetchCommunityGroups(),
      _fetchFanpages(),
      _fetchDoDen(),
      _fetchTienLenRooms(),
      if (currentUser != null && !currentUser!.isGuest) ...[
        _fetchWallet(),
        _fetchTransactions(),
        _fetchFriendRequests(),
      ]
    ]);
    notifyListeners();
  }

  Future<void> _fetchSystemConfig() async {
    try {
      final r = await http.get(_uri('/system/config'));
      if (r.statusCode == 200) {
        final f = (jsonDecode(r.body)['fields'] as Map<String, dynamic>?) ?? const {};
        final ann = _str(f, 'announcement', _str(f, 'globalAnnouncement'));
        systemAnnouncement = ann;
        maintenanceMode = _bool(f, 'maintenanceMode');
        final mm = _str(f, 'maintenanceMessage');
        if (mm.isNotEmpty) maintenanceMessage = mm;
      }
    } catch (_) {}
  }

  Future<void> _fetchUsers() async {
    try {
      final r = await http.get(_uri('/users', {'pageSize': '200'}));
      if (r.statusCode == 200) {
        final docs = (jsonDecode(r.body)['documents'] as List?) ?? const [];
        allUsers = docs.map((d) => _parseUser(_docId(d), d['fields'] ?? const {})).toList();
        if (currentUser != null) {
          final updated = allUsers.where((u) => u.id == currentUser!.id).firstOrNull;
          if (updated != null) {
            currentUser = updated;
            _saveSession(updated);
          }
        }
      }
    } catch (_) {}
  }

  Future<void> _fetchPosts() async {
    try {
      final r = await http.get(_uri('/social_posts', {'pageSize': '60'}));
      if (r.statusCode == 200) {
        final docs = (jsonDecode(r.body)['documents'] as List?) ?? const [];
        posts = docs.map((d) {
          final f = (d['fields'] as Map<String, dynamic>?) ?? const {};
          final likes = _strList(f, 'likedBy');
          final fallbackLikes = likes.isEmpty ? _strList(f, 'likes') : likes;
          return SocialPostItem(
            id: _docId(d),
            authorId: _str(f, 'authorId'),
            authorName: _str(f, 'authorName', 'Người dùng'),
            authorAvatar: _str(f, 'authorAvatar', '😀'),
            authorVerified: _bool(f, 'authorVerified'),
            content: _str(f, 'content'),
            imageUrl: _str(f, 'imageUrl'),
            likedBy: fallbackLikes,
            commentCount: _int(f, 'commentCount'),
            shareCount: _int(f, 'shareCount'),
            createdAtMs: _tsMs(f, 'createdAt'),
          );
        }).toList()
          ..sort((a, b) => b.createdAtMs.compareTo(a.createdAtMs));
      }
    } catch (_) {}
  }

  Future<void> _fetchStories() async {
    try {
      final r = await http.get(_uri('/stories', {'pageSize': '30'}));
      if (r.statusCode == 200) {
        final docs = (jsonDecode(r.body)['documents'] as List?) ?? const [];
        stories = docs.map((d) {
          final f = (d['fields'] as Map<String, dynamic>?) ?? const {};
          return StoryItem(
            id: _docId(d),
            authorId: _str(f, 'authorId'),
            authorName: _str(f, 'authorName', 'User'),
            content: _str(f, 'content', _str(f, 'caption')),
            createdAtMs: _tsMs(f, 'createdAt'),
          );
        }).toList()
          ..sort((a, b) => b.createdAtMs.compareTo(a.createdAtMs));
      }
    } catch (_) {}
  }

  Future<void> _fetchGlobalChat() async {
    try {
      final r = await http.get(_uri('/global_chat', {'pageSize': '80'}));
      if (r.statusCode == 200) {
        final docs = (jsonDecode(r.body)['documents'] as List?) ?? const [];
        globalMessages = docs.map((d) {
          final f = (d['fields'] as Map<String, dynamic>?) ?? const {};
          return ChatMessageItem(
            id: _docId(d),
            senderId: _str(f, 'senderId'),
            senderName: _str(f, 'senderName', 'User'),
            text: _str(f, 'text', _str(f, 'content')),
            createdAtMs: _tsMs(f, 'createdAt'),
          );
        }).toList()
          ..sort((a, b) => a.createdAtMs.compareTo(b.createdAtMs));
      }
    } catch (_) {}
  }

  Future<void> _fetchChatGroups() async {
    try {
      final r = await http.get(_uri('/group_chats', {'pageSize': '50'}));
      if (r.statusCode == 200) {
        final docs = (jsonDecode(r.body)['documents'] as List?) ?? const [];
        chatGroups = docs.map((d) {
          final f = (d['fields'] as Map<String, dynamic>?) ?? const {};
          return ChatGroupItem(id: _docId(d), name: _str(f, 'name', 'Nhóm Chat'), memberIds: _strList(f, 'memberIds'));
        }).toList();
      }
    } catch (_) {}
  }

  Future<void> fetchPrivateMessages(String peerId) async {
    if (currentUser == null) return;
    final ids = [currentUser!.id, peerId]..sort();
    final chatId = ids.join('_');
    try {
      final r = await http.get(_uri('/private_chats/$chatId/messages', {'pageSize': '80'}));
      if (r.statusCode == 200) {
        final docs = (jsonDecode(r.body)['documents'] as List?) ?? const [];
        privateMessages = docs.map((d) {
          final f = (d['fields'] as Map<String, dynamic>?) ?? const {};
          return ChatMessageItem(
            id: _docId(d),
            senderId: _str(f, 'senderId'),
            senderName: _str(f, 'senderName', 'User'),
            text: _str(f, 'text', _str(f, 'content')),
            createdAtMs: _tsMs(f, 'createdAt'),
          );
        }).toList()
          ..sort((a, b) => a.createdAtMs.compareTo(b.createdAtMs));
        notifyListeners();
      }
    } catch (_) {}
  }

  Future<void> fetchGroupMessages(String groupId) async {
    try {
      final r = await http.get(_uri('/group_chats/$groupId/messages', {'pageSize': '80'}));
      if (r.statusCode == 200) {
        final docs = (jsonDecode(r.body)['documents'] as List?) ?? const [];
        groupMessages = docs.map((d) {
          final f = (d['fields'] as Map<String, dynamic>?) ?? const {};
          return ChatMessageItem(
            id: _docId(d),
            senderId: _str(f, 'senderId'),
            senderName: _str(f, 'senderName', 'User'),
            text: _str(f, 'text', _str(f, 'content')),
            createdAtMs: _tsMs(f, 'createdAt'),
          );
        }).toList()
          ..sort((a, b) => a.createdAtMs.compareTo(b.createdAtMs));
        notifyListeners();
      }
    } catch (_) {}
  }

  Future<void> _fetchWallet() async {
    if (currentUser == null) return;
    try {
      final r = await http.get(_uri('/user_wallets/${currentUser!.id}'));
      if (r.statusCode == 200) {
        final f = (jsonDecode(r.body)['fields'] as Map<String, dynamic>?) ?? const {};
        walletBalance = _num(f, 'balance');
      }
    } catch (_) {}
  }

  Future<void> _fetchTransactions() async {
    if (currentUser == null) return;
    try {
      final r = await http.get(_uri('/wallet_transactions', {'pageSize': '100'}));
      if (r.statusCode == 200) {
        final docs = (jsonDecode(r.body)['documents'] as List?) ?? const [];
        transactions = docs.map((d) {
          final f = (d['fields'] as Map<String, dynamic>?) ?? const {};
          return WalletTxItem(
            id: _docId(d),
            userId: _str(f, 'userId'),
            type: _str(f, 'type'),
            amount: _num(f, 'amount'),
            description: _str(f, 'description', _str(f, 'note')),
            createdAtMs: _tsMs(f, 'createdAt'),
          );
        }).where((t) => t.userId == currentUser!.id).toList()
          ..sort((a, b) => b.createdAtMs.compareTo(a.createdAtMs));
      }
    } catch (_) {}
  }

  Future<void> _fetchCommunityGroups() async {
    try {
      final r = await http.get(_uri('/community_groups', {'pageSize': '50'}));
      if (r.statusCode == 200) {
        final docs = (jsonDecode(r.body)['documents'] as List?) ?? const [];
        communityGroups = docs.map((d) {
          final f = (d['fields'] as Map<String, dynamic>?) ?? const {};
          return CommunityGroupItem(
            id: _docId(d),
            name: _str(f, 'name', 'Hội nhóm'),
            description: _str(f, 'description'),
            members: _strList(f, 'members'),
          );
        }).toList();
      }
    } catch (_) {}
  }

  Future<void> _fetchFanpages() async {
    try {
      final r = await http.get(_uri('/fanpages', {'pageSize': '50'}));
      if (r.statusCode == 200) {
        final docs = (jsonDecode(r.body)['documents'] as List?) ?? const [];
        fanpages = docs.map((d) {
          final f = (d['fields'] as Map<String, dynamic>?) ?? const {};
          return FanpageItem(
            id: _docId(d),
            name: _str(f, 'name', 'Fanpage'),
            category: _str(f, 'category', 'Cộng đồng'),
            description: _str(f, 'description'),
            followers: _strList(f, 'followers'),
          );
        }).toList();
      }
    } catch (_) {}
  }

  Future<void> _fetchDoDen() async {
    try {
      final r1 = await http.get(_uri('/doden_announcements', {'pageSize': '15'}));
      if (r1.statusCode == 200) {
        final docs = (jsonDecode(r1.body)['documents'] as List?) ?? const [];
        dodenAnnouncements = docs.map((d) => _str(d['fields'] ?? const {}, 'text')).where((s) => s.isNotEmpty).toList();
      }
      final r2 = await http.get(_uri('/doden_chat', {'pageSize': '50'}));
      if (r2.statusCode == 200) {
        final docs = (jsonDecode(r2.body)['documents'] as List?) ?? const [];
        dodenChat = docs.map((d) {
          final f = (d['fields'] as Map<String, dynamic>?) ?? const {};
          return ChatMessageItem(
            id: _docId(d),
            senderId: _str(f, 'senderId'),
            senderName: _str(f, 'senderName', 'Người chơi'),
            text: _str(f, 'text', _str(f, 'message')),
            createdAtMs: _tsMs(f, 'createdAt'),
          );
        }).toList()
          ..sort((a, b) => a.createdAtMs.compareTo(b.createdAtMs));
      }
    } catch (_) {}
  }

  Future<void> _fetchTienLenRooms() async {
    try {
      final r = await http.get(_uri('/tienlen_rooms', {'pageSize': '30'}));
      if (r.statusCode == 200) {
        final docs = (jsonDecode(r.body)['documents'] as List?) ?? const [];
        tienLenRooms = docs.map((d) {
          final f = (d['fields'] as Map<String, dynamic>?) ?? const {};
          return TienLenRoomItem(
            id: _docId(d),
            name: _str(f, 'name', 'Phòng Tiến Lên'),
            hostName: _str(f, 'hostName', 'Host'),
            maxPlayers: _int(f, 'maxPlayers') == 0 ? 4 : _int(f, 'maxPlayers'),
            botCount: _int(f, 'botCount'),
            betAmount: _num(f, 'betAmount') == 0 ? 10000 : _num(f, 'betAmount'),
            players: _strList(f, 'players'),
          );
        }).toList();
      }
    } catch (_) {}
  }

  Future<void> _fetchFriendRequests() async {
    if (currentUser == null) return;
    try {
      final r = await http.get(_uri('/friend_requests', {'pageSize': '50'}));
      if (r.statusCode == 200) {
        final docs = (jsonDecode(r.body)['documents'] as List?) ?? const [];
        friendRequests = docs.map((d) {
          final f = (d['fields'] as Map<String, dynamic>?) ?? const {};
          return FriendReqItem(
            id: _docId(d),
            fromUserId: _str(f, 'fromUserId'),
            fromName: _str(f, 'fromName', 'Người dùng'),
            toUserId: _str(f, 'toUserId'),
          );
        }).where((q) => q.toUserId == currentUser!.id).toList();
      }
    } catch (_) {}
  }

  // MARK: - Mutations

  Future<void> createPost(String content) async {
    if (currentUser == null || content.trim().isEmpty) return;
    final nowMs = DateTime.now().millisecondsSinceEpoch;
    await http.post(
      _uri('/social_posts'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'authorId': {'stringValue': currentUser!.id},
          'authorName': {'stringValue': currentUser!.displayName},
          'authorAvatar': {'stringValue': currentUser!.avatarUrl},
          'authorVerified': {'booleanValue': currentUser!.isVerified},
          'content': {'stringValue': content.trim()},
          'likedBy': {'arrayValue': {'values': []}},
          'commentCount': {'integerValue': '0'},
          'shareCount': {'integerValue': '0'},
          'createdAt': {'integerValue': nowMs.toString()},
        }
      }),
    );
    await _fetchPosts();
    notifyListeners();
  }

  Future<void> toggleLike(SocialPostItem post) async {
    if (currentUser == null) return;
    final next = List<String>.from(post.likedBy);
    if (next.contains(currentUser!.id)) {
      next.remove(currentUser!.id);
    } else {
      next.add(currentUser!.id);
    }
    await http.patch(
      _uri('/social_posts/${post.id}', {'updateMask.fieldPaths': 'likedBy'}),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'likedBy': {
            'arrayValue': {'values': next.map((e) => {'stringValue': e}).toList()}
          }
        }
      }),
    );
    await _fetchPosts();
    notifyListeners();
  }

  Future<List<PostCommentItem>> fetchComments(String postId) async {
    try {
      final r = await http.get(_uri('/social_posts/$postId/comments', {'pageSize': '50'}));
      if (r.statusCode == 200) {
        final docs = (jsonDecode(r.body)['documents'] as List?) ?? const [];
        return docs.map((d) {
          final f = (d['fields'] as Map<String, dynamic>?) ?? const {};
          return PostCommentItem(
            id: _docId(d),
            authorName: _str(f, 'authorName', 'User'),
            content: _str(f, 'content'),
            createdAtMs: _tsMs(f, 'createdAt'),
          );
        }).toList()
          ..sort((a, b) => a.createdAtMs.compareTo(b.createdAtMs));
      }
    } catch (_) {}
    return [];
  }

  Future<void> addComment(SocialPostItem post, String text) async {
    if (currentUser == null || text.trim().isEmpty) return;
    final nowMs = DateTime.now().millisecondsSinceEpoch;
    await http.post(
      _uri('/social_posts/${post.id}/comments'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'authorId': {'stringValue': currentUser!.id},
          'authorName': {'stringValue': currentUser!.displayName},
          'content': {'stringValue': text.trim()},
          'createdAt': {'integerValue': nowMs.toString()},
        }
      }),
    );
    await http.patch(
      _uri('/social_posts/${post.id}', {'updateMask.fieldPaths': 'commentCount'}),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'commentCount': {'integerValue': (post.commentCount + 1).toString()}
        }
      }),
    );
    await _fetchPosts();
    notifyListeners();
  }

  Future<void> createStory(String content) async {
    if (currentUser == null || content.trim().isEmpty) return;
    await http.post(
      _uri('/stories'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'authorId': {'stringValue': currentUser!.id},
          'authorName': {'stringValue': currentUser!.displayName},
          'content': {'stringValue': content.trim()},
          'createdAt': {'integerValue': DateTime.now().millisecondsSinceEpoch.toString()},
        }
      }),
    );
    await _fetchStories();
    notifyListeners();
  }

  Future<void> sendGlobalMessage(String text) async {
    if (currentUser == null || text.trim().isEmpty) return;
    await http.post(
      _uri('/global_chat'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'senderId': {'stringValue': currentUser!.id},
          'senderName': {'stringValue': currentUser!.displayName},
          'text': {'stringValue': text.trim()},
          'createdAt': {'integerValue': DateTime.now().millisecondsSinceEpoch.toString()},
        }
      }),
    );
    await _fetchGlobalChat();
    notifyListeners();
  }

  Future<void> sendPrivateMessage(String peerId, String text) async {
    if (currentUser == null || text.trim().isEmpty) return;
    final ids = [currentUser!.id, peerId]..sort();
    final chatId = ids.join('_');
    await http.post(
      _uri('/private_chats/$chatId/messages'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'senderId': {'stringValue': currentUser!.id},
          'senderName': {'stringValue': currentUser!.displayName},
          'text': {'stringValue': text.trim()},
          'createdAt': {'integerValue': DateTime.now().millisecondsSinceEpoch.toString()},
        }
      }),
    );
    await fetchPrivateMessages(peerId);
  }

  Future<void> createChatGroup(String name) async {
    if (currentUser == null || name.trim().isEmpty) return;
    await http.post(
      _uri('/group_chats'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'name': {'stringValue': name.trim()},
          'memberIds': {
            'arrayValue': {'values': [{'stringValue': currentUser!.id}]}
          },
          'createdAt': {'integerValue': DateTime.now().millisecondsSinceEpoch.toString()},
        }
      }),
    );
    await _fetchChatGroups();
    notifyListeners();
  }

  Future<void> sendGroupMessage(String groupId, String text) async {
    if (currentUser == null || text.trim().isEmpty) return;
    await http.post(
      _uri('/group_chats/$groupId/messages'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'senderId': {'stringValue': currentUser!.id},
          'senderName': {'stringValue': currentUser!.displayName},
          'text': {'stringValue': text.trim()},
          'createdAt': {'integerValue': DateTime.now().millisecondsSinceEpoch.toString()},
        }
      }),
    );
    await fetchGroupMessages(groupId);
  }

  Future<void> _setWalletBalance(String uid, double bal) async {
    await http.patch(
      _uri('/user_wallets/$uid'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'balance': {'doubleValue': bal},
          'updatedAt': {'integerValue': DateTime.now().millisecondsSinceEpoch.toString()},
        }
      }),
    );
  }

  Future<void> adjustBalance(double delta, String description, {String type = 'game'}) async {
    if (currentUser == null || currentUser!.isGuest) return;
    await _fetchWallet();
    walletBalance += delta;
    await _setWalletBalance(currentUser!.id, walletBalance);
    await http.post(
      _uri('/wallet_transactions'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'userId': {'stringValue': currentUser!.id},
          'type': {'stringValue': type},
          'amount': {'doubleValue': delta},
          'description': {'stringValue': description},
          'createdAt': {'integerValue': DateTime.now().millisecondsSinceEpoch.toString()},
        }
      }),
    );
    await _fetchTransactions();
    notifyListeners();
  }

  Future<(bool, String)> transferCoin(String toUsername, double amount, String note) async {
    if (currentUser == null || currentUser!.isGuest) return (false, 'Tài khoản khách không thể chuyển Coin.');
    await _fetchWallet();
    if (amount <= 0 || amount > walletBalance) return (false, 'Số Coin không hợp lệ hoặc vượt quá số dư.');
    await _fetchUsers();
    final target = allUsers.where((u) => u.username.toLowerCase() == toUsername.trim().toLowerCase()).firstOrNull;
    if (target == null) return (false, 'Không tìm thấy người nhận "$toUsername".');
    if (target.id == currentUser!.id) return (false, 'Không thể tự chuyển Coin cho chính mình.');

    await adjustBalance(-amount, 'Chuyển Coin tới ${target.username}: $note', type: 'transfer_out');

    double targetBal = 0;
    final r = await http.get(_uri('/user_wallets/${target.id}'));
    if (r.statusCode == 200) {
      targetBal = _num((jsonDecode(r.body)['fields'] as Map<String, dynamic>?) ?? const {}, 'balance');
    }
    await _setWalletBalance(target.id, targetBal + amount);
    await http.post(
      _uri('/wallet_transactions'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'userId': {'stringValue': target.id},
          'type': {'stringValue': 'transfer_in'},
          'amount': {'doubleValue': amount},
          'description': {'stringValue': 'Nhận Coin từ ${currentUser!.username}: $note'},
          'createdAt': {'integerValue': DateTime.now().millisecondsSinceEpoch.toString()},
        }
      }),
    );
    return (true, 'Đã chuyển ${amount.toInt()} Coin tới ${target.username}!');
  }

  Future<(bool, String)> redeemVoucher(String code) async {
    if (currentUser == null || currentUser!.isGuest) return (false, 'Vui lòng đăng nhập tài khoản chính.');
    final c = code.trim().toUpperCase();
    if (c.isEmpty) return (false, 'Vui lòng nhập mã Voucher.');
    final r = await http.get(_uri('/vouchers/$c'));
    if (r.statusCode != 200) return (false, 'Mã Voucher "$c" không tồn tại.');
    final f = (jsonDecode(r.body)['fields'] as Map<String, dynamic>?) ?? const {};
    final usedBy = _strList(f, 'usedBy');
    final maxUses = _int(f, 'maxUses') == 0 ? 100 : _int(f, 'maxUses');
    final amount = _num(f, 'amount');
    if (usedBy.contains(currentUser!.id)) return (false, 'Bạn đã sử dụng mã này rồi.');
    if (usedBy.length >= maxUses) return (false, 'Mã Voucher đã hết lượt.');
    usedBy.add(currentUser!.id);
    await http.patch(
      _uri('/vouchers/$c', {'updateMask.fieldPaths': 'usedBy'}),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'usedBy': {'arrayValue': {'values': usedBy.map((e) => {'stringValue': e}).toList()}}
        }
      }),
    );
    await adjustBalance(amount, 'Nhập mã Voucher $c', type: 'voucher');
    return (true, 'Nhận thành công +${amount.toInt()} Coin!');
  }

  Future<void> createVoucher(String code, double amount, int maxUses) async {
    final c = code.trim().toUpperCase();
    if (c.isEmpty || amount <= 0) return;
    await http.patch(
      _uri('/vouchers/$c'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'code': {'stringValue': c},
          'amount': {'doubleValue': amount},
          'maxUses': {'integerValue': maxUses.toString()},
          'usedBy': {'arrayValue': {'values': []}},
          'active': {'booleanValue': true},
        }
      }),
    );
  }

  Future<void> sendDoDenChat(String text) async {
    if (currentUser == null || text.trim().isEmpty) return;
    await http.post(
      _uri('/doden_chat'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'senderId': {'stringValue': currentUser!.id},
          'senderName': {'stringValue': currentUser!.displayName},
          'text': {'stringValue': text.trim()},
          'createdAt': {'integerValue': DateTime.now().millisecondsSinceEpoch.toString()},
        }
      }),
    );
    await _fetchDoDen();
    notifyListeners();
  }

  Future<void> postDoDenAnnouncement(String text) async {
    await http.post(
      _uri('/doden_announcements'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'text': {'stringValue': text},
          'createdAt': {'integerValue': DateTime.now().millisecondsSinceEpoch.toString()},
        }
      }),
    );
    await _fetchDoDen();
    notifyListeners();
  }

  Future<void> createTienLenRoom(String name, int maxPlayers, int botCount, double betAmount) async {
    if (currentUser == null) return;
    await http.post(
      _uri('/tienlen_rooms'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'name': {'stringValue': name.trim().isEmpty ? 'Phòng của ${currentUser!.displayName}' : name.trim()},
          'hostId': {'stringValue': currentUser!.id},
          'hostName': {'stringValue': currentUser!.displayName},
          'maxPlayers': {'integerValue': maxPlayers.toString()},
          'botCount': {'integerValue': botCount.toString()},
          'betAmount': {'doubleValue': betAmount},
          'players': {'arrayValue': {'values': [{'stringValue': currentUser!.displayName}]}},
          'createdAt': {'integerValue': DateTime.now().millisecondsSinceEpoch.toString()},
        }
      }),
    );
    await _fetchTienLenRooms();
    notifyListeners();
  }

  Future<void> createCommunityGroup(String name, String desc) async {
    if (currentUser == null || name.trim().isEmpty) return;
    await http.post(
      _uri('/community_groups'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'name': {'stringValue': name.trim()},
          'description': {'stringValue': desc.trim()},
          'members': {'arrayValue': {'values': [{'stringValue': currentUser!.id}]}},
          'createdBy': {'stringValue': currentUser!.id},
        }
      }),
    );
    await _fetchCommunityGroups();
    notifyListeners();
  }

  Future<void> toggleJoinCommunityGroup(CommunityGroupItem g) async {
    if (currentUser == null) return;
    final next = List<String>.from(g.members);
    if (next.contains(currentUser!.id)) {
      next.remove(currentUser!.id);
    } else {
      next.add(currentUser!.id);
    }
    await http.patch(
      _uri('/community_groups/${g.id}', {'updateMask.fieldPaths': 'members'}),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'members': {'arrayValue': {'values': next.map((e) => {'stringValue': e}).toList()}}
        }
      }),
    );
    await _fetchCommunityGroups();
    notifyListeners();
  }

  Future<void> createFanpage(String name, String category, String desc) async {
    if (currentUser == null || name.trim().isEmpty) return;
    await http.post(
      _uri('/fanpages'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'name': {'stringValue': name.trim()},
          'category': {'stringValue': category.trim().isEmpty ? 'Cộng đồng' : category.trim()},
          'description': {'stringValue': desc.trim()},
          'followers': {'arrayValue': {'values': [{'stringValue': currentUser!.id}]}},
          'ownerId': {'stringValue': currentUser!.id},
        }
      }),
    );
    await _fetchFanpages();
    notifyListeners();
  }

  Future<void> updateProfile(String displayName, String bio) async {
    if (currentUser == null || currentUser!.isGuest) return;
    await http.patch(
      Uri.parse('$_base/users/${currentUser!.id}?updateMask.fieldPaths=displayName&updateMask.fieldPaths=bio${apiKey.isNotEmpty ? '&key=$apiKey' : ''}'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'displayName': {'stringValue': displayName.trim()},
          'bio': {'stringValue': bio.trim()},
        }
      }),
    );
    await _fetchUsers();
    notifyListeners();
  }

  Future<void> updateTwoFactor(bool enabled, String secret) async {
    if (currentUser == null || currentUser!.isGuest) return;
    await http.patch(
      Uri.parse('$_base/users/${currentUser!.id}?updateMask.fieldPaths=twoFactorEnabled&updateMask.fieldPaths=twoFactorSecret${apiKey.isNotEmpty ? '&key=$apiKey' : ''}'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'twoFactorEnabled': {'booleanValue': enabled},
          'twoFactorSecret': {'stringValue': secret},
        }
      }),
    );
    await _fetchUsers();
    notifyListeners();
  }

  Future<void> updateSystemAnnouncement(String text) async {
    await http.patch(
      Uri.parse('$_base/system/config?updateMask.fieldPaths=announcement${apiKey.isNotEmpty ? '&key=$apiKey' : ''}'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {'announcement': {'stringValue': text}}
      }),
    );
    systemAnnouncement = text;
    notifyListeners();
  }

  Future<void> updateMaintenance(bool enabled, String message) async {
    await http.patch(
      Uri.parse('$_base/system/config?updateMask.fieldPaths=maintenanceMode&updateMask.fieldPaths=maintenanceMessage${apiKey.isNotEmpty ? '&key=$apiKey' : ''}'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {
          'maintenanceMode': {'booleanValue': enabled},
          'maintenanceMessage': {'stringValue': message},
        }
      }),
    );
    maintenanceMode = enabled;
    maintenanceMessage = message;
    notifyListeners();
  }

  Future<void> toggleUserField(AppUser target, String field, bool nextVal) async {
    await http.patch(
      _uri('/users/${target.id}', {'updateMask.fieldPaths': field}),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'fields': {field: {'booleanValue': nextVal}}
      }),
    );
    await _fetchUsers();
    notifyListeners();
  }

  Future<UpdateInfo> checkForUpdate() async {
    final fallback = UpdateInfo(
      latestVersion: currentVersion,
      downloadUrl: 'https://github.com/$githubRepo/releases/latest',
      hasUpdate: false,
    );
    try {
      final r = await http.get(
        Uri.parse('https://api.github.com/repos/$githubRepo/releases/latest'),
        headers: {'User-Agent': 'ChatOnlineRust-Flutter/$currentVersion'},
      );
      if (r.statusCode == 200) {
        final j = jsonDecode(r.body) as Map<String, dynamic>;
        final tag = (j['tag_name'] ?? currentVersion).toString();
        String dl = (j['html_url'] ?? fallback.downloadUrl).toString();
        final assets = (j['assets'] as List?) ?? const [];
        for (final a in assets) {
          final name = (a['name'] ?? '').toString().toLowerCase();
          if (name.endsWith('.exe')) {
            dl = (a['browser_download_url'] ?? dl).toString();
            break;
          }
        }
        updateInfo = UpdateInfo(latestVersion: tag, downloadUrl: dl, hasUpdate: tag != currentVersion);
        notifyListeners();
        return updateInfo!;
      }
    } catch (_) {}
    updateInfo = fallback;
    return fallback;
  }
}
