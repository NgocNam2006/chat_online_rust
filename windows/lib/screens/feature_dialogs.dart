import 'dart:async';
import 'dart:math';
import 'package:flutter/material.dart';
import '../main.dart';
import '../services/firebase_store.dart';
import '../services/rust_bridge.dart';

// ==================== 1. ORDERS & PAYMENTS (COIN TRANSFER + WARNING + HISTORY) ====================

class OrdersAndPaymentsDialog extends StatefulWidget {
  final FirebaseStore store;
  const OrdersAndPaymentsDialog({super.key, required this.store});

  @override
  State<OrdersAndPaymentsDialog> createState() => _OrdersAndPaymentsDialogState();
}

class _OrdersAndPaymentsDialogState extends State<OrdersAndPaymentsDialog> {
  final _toCtrl = TextEditingController();
  final _amtCtrl = TextEditingController();
  final _noteCtrl = TextEditingController();
  String _status = '';

  @override
  void dispose() {
    _toCtrl.dispose();
    _amtCtrl.dispose();
    _noteCtrl.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final store = widget.store;
    return Dialog(
      child: SizedBox(
        width: 680,
        height: 580,
        child: DefaultTabController(
          length: 2,
          child: Column(
            children: [
              AppBar(
                title: const Text('Đơn hàng và thanh toán (Coin)', style: TextStyle(fontWeight: FontWeight.bold)),
                automaticallyImplyLeading: false,
                actions: [IconButton(icon: const Icon(Icons.close), onPressed: () => Navigator.pop(context))],
              ),
              Container(
                width: double.infinity,
                color: kAmberAccent.withValues(alpha: 0.16),
                padding: const EdgeInsets.all(10),
                child: const Text(
                  '⚠️ Cảnh báo: đây là tiền ảo không liên quan đến tiền thật, nếu mất tiền chúng tôi không chịu trách nhiệm',
                  style: TextStyle(fontWeight: FontWeight.w600, fontSize: 13, color: Color(0xFFB45309)),
                ),
              ),
              Padding(
                padding: const EdgeInsets.all(12),
                child: Text(
                  'Số dư hiện tại: ${store.walletBalance.toInt()} Coin',
                  style: const TextStyle(fontSize: 22, fontWeight: FontWeight.w800, color: kAmberAccent),
                ),
              ),
              const TabBar(
                tabs: [
                  Tab(text: 'Chuyển Coin', icon: Icon(Icons.send)),
                  Tab(text: 'Lịch sử giao dịch', icon: Icon(Icons.history)),
                ],
              ),
              Expanded(
                child: TabBarView(
                  children: [
                    ListView(
                      padding: const EdgeInsets.all(16),
                      children: [
                        TextField(controller: _toCtrl, decoration: const InputDecoration(labelText: 'Username người nhận', border: OutlineInputBorder())),
                        const SizedBox(height: 10),
                        TextField(controller: _amtCtrl, keyboardType: TextInputType.number, decoration: const InputDecoration(labelText: 'Số lượng Coin', border: OutlineInputBorder())),
                        const SizedBox(height: 10),
                        TextField(controller: _noteCtrl, decoration: const InputDecoration(labelText: 'Lời nhắn (tuỳ chọn)', border: OutlineInputBorder())),
                        const SizedBox(height: 14),
                        FilledButton(
                          onPressed: () async {
                            final amt = double.tryParse(_amtCtrl.text) ?? 0;
                            final (ok, msg) = await store.transferCoin(_toCtrl.text, amt, _noteCtrl.text);
                            setState(() => _status = msg);
                            if (ok) {
                              _toCtrl.clear();
                              _amtCtrl.clear();
                              _noteCtrl.clear();
                            }
                          },
                          child: const Text('Xác nhận chuyển Coin'),
                        ),
                        if (_status.isNotEmpty) Padding(padding: const EdgeInsets.only(top: 10), child: Text(_status, style: const TextStyle(fontWeight: FontWeight.bold))),
                      ],
                    ),
                    ListView.builder(
                      itemCount: store.transactions.length,
                      itemBuilder: (_, i) {
                        final tx = store.transactions[i];
                        return ListTile(
                          title: Text(tx.description),
                          trailing: Text(
                            '${tx.amount >= 0 ? '+' : ''}${tx.amount.toInt()} Coin',
                            style: TextStyle(fontWeight: FontWeight.bold, color: tx.amount >= 0 ? Colors.green : kDangerRed),
                          ),
                        );
                      },
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

// ==================== 2. GAMES HUB (ĐỎ ĐEN 20s + TIẾN LÊN MIỀN NAM RUST AI) ====================

class GamesHubDialog extends StatefulWidget {
  final FirebaseStore store;
  const GamesHubDialog({super.key, required this.store});

  @override
  State<GamesHubDialog> createState() => _GamesHubDialogState();
}

class _GamesHubDialogState extends State<GamesHubDialog> {
  // Do Den state
  Timer? _timer;
  int _countdown = 20;
  List<int> _dice = [1, 2, 3];
  String _selectedSide = 'TÀI';
  String? _betSide;
  double _betAmount = 0;
  String _ddResult = 'Đặt cược TÀI hoặc XỈU (phiên 20 giây)!';
  final List<String> _history = [];
  final _betCtrl = TextEditingController(text: '10000');
  final _ddChatCtrl = TextEditingController();

  // Tien Len state
  final _roomNameCtrl = TextEditingController();
  final _tlBetCtrl = TextEditingController(text: '10000');
  int _maxPlayers = 4;
  int _botCount = 3;
  bool _inMatch = false;
  List<int> _hand = [];
  final Set<int> _selectedCards = {};
  List<int> _tableCards = [];
  String _tlLog = 'Tiến Lên Miền Nam (Rust AI Engine • 4 hạng: Nhất +70% / Nhì +30% / Ba -50% / Bét -100%)';

  @override
  void initState() {
    super.initState();
    _timer = Timer.periodic(const Duration(seconds: 1), (_) => _onTick());
  }

  @override
  void dispose() {
    _timer?.cancel();
    _betCtrl.dispose();
    _ddChatCtrl.dispose();
    _roomNameCtrl.dispose();
    _tlBetCtrl.dispose();
    super.dispose();
  }

  Future<void> _onTick() async {
    if (!mounted) return;
    if (_countdown > 1) {
      setState(() => _countdown--);
    } else {
      final rng = Random();
      final d = [rng.nextInt(6) + 1, rng.nextInt(6) + 1, rng.nextInt(6) + 1];
      final sum = d[0] + d[1] + d[2];
      final outcome = sum >= 11 ? 'TÀI' : 'XỈU';
      String resText = 'Ra $outcome ($sum)';
      if (_betSide != null && _betAmount > 0) {
        if (_betSide == outcome) {
          final win = _betAmount * 2;
          await widget.store.adjustBalance(win, 'Thắng Đỏ Đen ($outcome)', type: 'doden_win');
          resText = '🎉 THẮNG +${win.toInt()} Coin ($outcome - $sum)';
          if (win >= 50000000) {
            await widget.store.postDoDenAnnouncement('${widget.store.currentUser!.displayName} vừa thắng lớn ${win.toInt()} Coin tại Đỏ Đen!');
          }
        } else {
          resText = '😢 Thua ${_betAmount.toInt()} Coin (Ra $outcome - $sum)';
        }
        _betSide = null;
        _betAmount = 0;
      }
      if (!mounted) return;
      setState(() {
        _dice = d;
        _ddResult = resText;
        _history.insert(0, resText);
        _countdown = 20;
      });
    }
  }

  String _cardLabel(int id) {
    const ranks = ['3', '4', '5', '6', '7', '8', '9', '10', 'J', 'Q', 'K', 'A', '2'];
    const suits = ['♠', '♣', '♦', '♥'];
    return '${ranks[(id ~/ 4).clamp(0, 12)]}${suits[(id % 4).clamp(0, 3)]}';
  }

  void _startTienLen() {
    final deck = List<int>.generate(52, (i) => i)..shuffle();
    setState(() {
      _hand = deck.take(13).toList()..sort();
      _selectedCards.clear();
      _tableCards = [];
      _inMatch = true;
      _tlLog = 'Ván mới bắt đầu! Chọn bài để đánh.';
    });
  }

  Future<void> _playCards() async {
    final play = _selectedCards.toList()..sort();
    if (play.isEmpty) return;
    if (!RustBridge.tienLenCanBeat(play, _tableCards)) {
      setState(() => _tlLog = '❌ Bộ bài không hợp lệ hoặc nhỏ hơn bài trên bàn!');
      return;
    }
    setState(() {
      _hand.removeWhere((c) => _selectedCards.contains(c));
      _selectedCards.clear();
      _tableCards = play;
    });
    if (_hand.isEmpty) {
      final bet = double.tryParse(_tlBetCtrl.text) ?? 10000;
      final prize = bet * _maxPlayers * 0.70;
      await widget.store.adjustBalance(prize, 'Về Nhất Tiến Lên Miền Nam (+70%)', type: 'tienlen_win');
      setState(() => _tlLog = '🏆 Bạn về Nhất! Nhận +${prize.toInt()} Coin!');
      return;
    }
    final botHand = List<int>.generate(52, (i) => i).where((c) => !_hand.contains(c) && !_tableCards.contains(c)).take(8).toList();
    final botMove = RustBridge.tienLenChooseBotMove(botHand, _tableCards);
    setState(() {
      if (botMove.isEmpty) {
        _tableCards = [];
        _tlLog = '🤖 Bot bỏ lượt! Bạn đánh tự do.';
      } else {
        _tableCards = botMove;
        _tlLog = '🤖 Bot đánh: ${botMove.map(_cardLabel).join(' ')}';
      }
    });
  }

  @override
  Widget build(BuildContext context) {
    final store = widget.store;
    return Dialog(
      child: SizedBox(
        width: 780,
        height: 640,
        child: DefaultTabController(
          length: 2,
          child: Column(
            children: [
              AppBar(
                title: const Text('Trò chơi giải trí (Rust Core)', style: TextStyle(fontWeight: FontWeight.bold)),
                automaticallyImplyLeading: false,
                actions: [IconButton(icon: const Icon(Icons.close), onPressed: () => Navigator.pop(context))],
              ),
              const TabBar(
                tabs: [
                  Tab(text: '🎲 Đỏ Đen (Tài Xỉu 20s)'),
                  Tab(text: '🃏 Tiến Lên Miền Nam'),
                ],
              ),
              Expanded(
                child: TabBarView(
                  children: [
                    // TAB 1: ĐỎ ĐEN
                    ListView(
                      padding: const EdgeInsets.all(16),
                      children: [
                        if (store.dodenAnnouncements.isNotEmpty)
                          Container(
                            padding: const EdgeInsets.all(8),
                            margin: const EdgeInsets.only(bottom: 10),
                            decoration: BoxDecoration(color: const Color(0xFFFEF3C7), borderRadius: BorderRadius.circular(10)),
                            child: Text('🏆 ${store.dodenAnnouncements.first}', style: const TextStyle(fontWeight: FontWeight.bold, color: Color(0xFF92400E))),
                          ),
                        Card(
                          child: Padding(
                            padding: const EdgeInsets.all(16),
                            child: Column(
                              children: [
                                Text('Đếm ngược: ${_countdown}s', style: TextStyle(fontSize: 20, fontWeight: FontWeight.bold, color: _countdown <= 5 ? kDangerRed : null)),
                                const SizedBox(height: 10),
                                Row(
                                  mainAxisAlignment: MainAxisAlignment.center,
                                  children: _dice
                                      .map((v) => Container(
                                            width: 54,
                                            height: 54,
                                            margin: const EdgeInsets.symmetric(horizontal: 6),
                                            alignment: Alignment.center,
                                            decoration: BoxDecoration(color: kDangerRed.withValues(alpha: 0.14), borderRadius: BorderRadius.circular(12)),
                                            child: Text('$v', style: const TextStyle(fontSize: 24, fontWeight: FontWeight.bold)),
                                          ))
                                      .toList(),
                                ),
                                const SizedBox(height: 8),
                                Text(_ddResult, style: const TextStyle(fontWeight: FontWeight.w600)),
                              ],
                            ),
                          ),
                        ),
                        const SizedBox(height: 10),
                        Row(
                          children: [
                            Expanded(
                              child: FilledButton(
                                style: FilledButton.styleFrom(backgroundColor: _selectedSide == 'TÀI' ? kDangerRed : Colors.grey),
                                onPressed: () => setState(() => _selectedSide = 'TÀI'),
                                child: const Text('TÀI (11-18)', style: TextStyle(color: Colors.white)),
                              ),
                            ),
                            const SizedBox(width: 10),
                            Expanded(
                              child: FilledButton(
                                style: FilledButton.styleFrom(backgroundColor: _selectedSide == 'XỈU' ? Colors.black87 : Colors.grey),
                                onPressed: () => setState(() => _selectedSide = 'XỈU'),
                                child: const Text('XỈU (3-10)', style: TextStyle(color: Colors.white)),
                              ),
                            ),
                          ],
                        ),
                        const SizedBox(height: 10),
                        Row(
                          children: [
                            Expanded(child: TextField(controller: _betCtrl, keyboardType: TextInputType.number, decoration: const InputDecoration(labelText: 'Số Coin cược', border: OutlineInputBorder()))),
                            const SizedBox(width: 8),
                            FilledButton(
                              style: FilledButton.styleFrom(backgroundColor: kAmberAccent),
                              onPressed: () => _betCtrl.text = store.walletBalance.toInt().toString(),
                              child: const Text('ALL IN', style: TextStyle(color: Colors.white)),
                            ),
                            const SizedBox(width: 8),
                            FilledButton(
                              onPressed: () async {
                                final amt = double.tryParse(_betCtrl.text) ?? 0;
                                if (amt <= 0 || amt > store.walletBalance) {
                                  setState(() => _ddResult = '❌ Số dư Coin không đủ!');
                                  return;
                                }
                                _betSide = _selectedSide;
                                _betAmount = amt;
                                await store.adjustBalance(-amt, 'Cược Đỏ Đen ($_selectedSide)', type: 'doden_bet');
                                setState(() => _ddResult = '✅ Đã đặt ${amt.toInt()} Coin vào $_selectedSide!');
                              },
                              child: const Text('Đặt cược'),
                            ),
                          ],
                        ),
                        if (_history.isNotEmpty) ...[
                          const SizedBox(height: 12),
                          const Text('Lịch sử phiên:', style: TextStyle(fontWeight: FontWeight.bold)),
                          ..._history.take(5).map((h) => Text('• $h')),
                        ],
                        const Divider(height: 24),
                        const Text('Chat phòng Đỏ Đen:', style: TextStyle(fontWeight: FontWeight.bold)),
                        ...store.dodenChat.reversed.take(6).map((m) => Text('${m.senderName}: ${m.text}', style: const TextStyle(fontSize: 13))),
                        const SizedBox(height: 8),
                        Row(
                          children: [
                            Expanded(child: TextField(controller: _ddChatCtrl, decoration: const InputDecoration(hintText: 'Chat trò chơi...', isDense: true, border: OutlineInputBorder()))),
                            const SizedBox(width: 8),
                            FilledButton(
                              onPressed: () async {
                                await store.sendDoDenChat(_ddChatCtrl.text);
                                _ddChatCtrl.clear();
                              },
                              child: const Text('Gửi'),
                            ),
                          ],
                        ),
                      ],
                    ),

                    // TAB 2: TIẾN LÊN MIỀN NAM
                    ListView(
                      padding: const EdgeInsets.all(16),
                      children: [
                        if (!_inMatch) ...[
                          TextField(controller: _roomNameCtrl, decoration: const InputDecoration(labelText: 'Tên phòng', border: OutlineInputBorder())),
                          const SizedBox(height: 8),
                          Row(
                            children: [
                              Expanded(
                                child: DropdownButtonFormField<int>(
                                  value: _maxPlayers,
                                  decoration: const InputDecoration(labelText: 'Số người chơi', border: OutlineInputBorder()),
                                  items: const [2, 3, 4].map((n) => DropdownMenuItem(value: n, child: Text('$n người'))).toList(),
                                  onChanged: (v) => setState(() {
                                    _maxPlayers = v ?? 4;
                                    if (_botCount >= _maxPlayers) _botCount = _maxPlayers - 1;
                                  }),
                                ),
                              ),
                              const SizedBox(width: 8),
                              Expanded(
                                child: TextField(controller: _tlBetCtrl, keyboardType: TextInputType.number, decoration: const InputDecoration(labelText: 'Tiền cược (Coin)', border: OutlineInputBorder())),
                              ),
                            ],
                          ),
                          const SizedBox(height: 10),
                          FilledButton.icon(
                            onPressed: () async {
                              await store.createTienLenRoom(_roomNameCtrl.text, _maxPlayers, _botCount, double.tryParse(_tlBetCtrl.text) ?? 10000);
                              _startTienLen();
                            },
                            icon: const Icon(Icons.play_arrow),
                            label: const Text('Tạo phòng & Chơi ngay (Rust AI)'),
                          ),
                          const SizedBox(height: 12),
                          Text('Phòng đang mở (${store.tienLenRooms.length}):', style: const TextStyle(fontWeight: FontWeight.bold)),
                          ...store.tienLenRooms.map(
                            (r) => ListTile(
                              title: Text(r.name),
                              subtitle: Text('Cược: ${r.betAmount.toInt()} Coin • ${r.players.length}/${r.maxPlayers} người'),
                              trailing: FilledButton(onPressed: _startTienLen, child: const Text('Vào')),
                            ),
                          ),
                        ] else ...[
                          Row(
                            children: [
                              Expanded(child: Text(_tlLog, style: const TextStyle(fontWeight: FontWeight.bold))),
                              TextButton(onPressed: () => setState(() => _inMatch = false), child: const Text('Rời bàn', style: TextStyle(color: kDangerRed))),
                            ],
                          ),
                          Container(
                            padding: const EdgeInsets.all(16),
                            margin: const EdgeInsets.symmetric(vertical: 10),
                            decoration: BoxDecoration(color: Colors.green.withValues(alpha: 0.14), borderRadius: BorderRadius.circular(14)),
                            child: Center(
                              child: Text(
                                _tableCards.isEmpty ? 'Bài trên bàn: Trống (Đánh tự do)' : 'Bài trên bàn: ${_tableCards.map(_cardLabel).join('  ')}',
                                style: const TextStyle(fontSize: 18, fontWeight: FontWeight.bold),
                              ),
                            ),
                          ),
                          Wrap(
                            spacing: 6,
                            runSpacing: 6,
                            children: _hand.map((c) {
                              final picked = _selectedCards.contains(c);
                              return ChoiceChip(
                                label: Text(_cardLabel(c), style: TextStyle(fontWeight: FontWeight.bold, color: picked ? Colors.white : (c % 4 >= 2 ? kDangerRed : null))),
                                selected: picked,
                                selectedColor: kFacebookBlue,
                                onSelected: (_) => setState(() {
                                  if (picked) {
                                    _selectedCards.remove(c);
                                  } else {
                                    _selectedCards.add(c);
                                  }
                                }),
                              );
                            }).toList(),
                          ),
                          const SizedBox(height: 14),
                          Row(
                            children: [
                              Expanded(child: FilledButton(onPressed: _playCards, child: const Text('Đánh bài'))),
                              const SizedBox(width: 10),
                              Expanded(
                                child: OutlinedButton(
                                  onPressed: () => setState(() {
                                    _tableCards = [];
                                    _selectedCards.clear();
                                    _tlLog = 'Bạn bỏ lượt. Vòng mới bắt đầu!';
                                  }),
                                  child: const Text('Bỏ lượt'),
                                ),
                              ),
                            ],
                          ),
                        ],
                      ],
                    ),
                  ],
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}

// ==================== 3. COMMUNITY GROUPS, FANPAGES, REELS, VOUCHER ====================

class CommunityGroupsDialog extends StatefulWidget {
  final FirebaseStore store;
  const CommunityGroupsDialog({super.key, required this.store});

  @override
  State<CommunityGroupsDialog> createState() => _CommunityGroupsDialogState();
}

class _CommunityGroupsDialogState extends State<CommunityGroupsDialog> {
  final _nameCtrl = TextEditingController();
  final _descCtrl = TextEditingController();

  @override
  Widget build(BuildContext context) {
    final store = widget.store;
    return Dialog(
      child: SizedBox(
        width: 620,
        height: 540,
        child: Column(
          children: [
            AppBar(
              title: const Text('Hội nhóm cộng đồng', style: TextStyle(fontWeight: FontWeight.bold)),
              automaticallyImplyLeading: false,
              actions: [IconButton(icon: const Icon(Icons.close), onPressed: () => Navigator.pop(context))],
            ),
            Padding(
              padding: const EdgeInsets.all(12),
              child: Row(
                children: [
                  Expanded(child: TextField(controller: _nameCtrl, decoration: const InputDecoration(hintText: 'Tên hội nhóm...', isDense: true, border: OutlineInputBorder()))),
                  const SizedBox(width: 8),
                  Expanded(child: TextField(controller: _descCtrl, decoration: const InputDecoration(hintText: 'Mô tả...', isDense: true, border: OutlineInputBorder()))),
                  const SizedBox(width: 8),
                  FilledButton(
                    onPressed: () async {
                      await store.createCommunityGroup(_nameCtrl.text, _descCtrl.text);
                      _nameCtrl.clear();
                      _descCtrl.clear();
                      setState(() {});
                    },
                    child: const Text('Tạo'),
                  ),
                ],
              ),
            ),
            Expanded(
              child: ListView.builder(
                itemCount: store.communityGroups.length,
                itemBuilder: (_, i) {
                  final g = store.communityGroups[i];
                  final joined = g.members.contains(store.currentUser!.id);
                  return ListTile(
                    leading: const CircleAvatar(child: Icon(Icons.groups)),
                    title: Text(g.name, style: const TextStyle(fontWeight: FontWeight.bold)),
                    subtitle: Text('${g.members.length} thành viên • ${g.description}'),
                    trailing: FilledButton.tonal(
                      onPressed: () async {
                        await store.toggleJoinCommunityGroup(g);
                        setState(() {});
                      },
                      child: Text(joined ? 'Đã tham gia' : 'Tham gia'),
                    ),
                  );
                },
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class FanpagesHubDialog extends StatefulWidget {
  final FirebaseStore store;
  const FanpagesHubDialog({super.key, required this.store});

  @override
  State<FanpagesHubDialog> createState() => _FanpagesHubDialogState();
}

class _FanpagesHubDialogState extends State<FanpagesHubDialog> {
  final _nameCtrl = TextEditingController();
  final _descCtrl = TextEditingController();

  @override
  Widget build(BuildContext context) {
    final store = widget.store;
    return Dialog(
      child: SizedBox(
        width: 620,
        height: 520,
        child: Column(
          children: [
            AppBar(
              title: const Text('Trang (Fanpages)', style: TextStyle(fontWeight: FontWeight.bold)),
              automaticallyImplyLeading: false,
              actions: [IconButton(icon: const Icon(Icons.close), onPressed: () => Navigator.pop(context))],
            ),
            Padding(
              padding: const EdgeInsets.all(12),
              child: Row(
                children: [
                  Expanded(child: TextField(controller: _nameCtrl, decoration: const InputDecoration(hintText: 'Tên Fanpage...', isDense: true, border: OutlineInputBorder()))),
                  const SizedBox(width: 8),
                  Expanded(child: TextField(controller: _descCtrl, decoration: const InputDecoration(hintText: 'Giới thiệu...', isDense: true, border: OutlineInputBorder()))),
                  const SizedBox(width: 8),
                  FilledButton(
                    onPressed: () async {
                      await store.createFanpage(_nameCtrl.text, 'Cộng đồng', _descCtrl.text);
                      _nameCtrl.clear();
                      _descCtrl.clear();
                      setState(() {});
                    },
                    child: const Text('Tạo Trang'),
                  ),
                ],
              ),
            ),
            Expanded(
              child: ListView.builder(
                itemCount: store.fanpages.length,
                itemBuilder: (_, i) {
                  final p = store.fanpages[i];
                  return ListTile(
                    leading: const CircleAvatar(child: Icon(Icons.flag)),
                    title: Text(p.name, style: const TextStyle(fontWeight: FontWeight.bold)),
                    subtitle: Text('${p.category} • ${p.followers.length} theo dõi • ${p.description}'),
                  );
                },
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class ReelsScreenDialog extends StatelessWidget {
  final FirebaseStore store;
  const ReelsScreenDialog({super.key, required this.store});

  @override
  Widget build(BuildContext context) {
    return Dialog(
      child: SizedBox(
        width: 520,
        height: 600,
        child: Column(
          children: [
            AppBar(
              title: const Text('Reels • Video ngắn', style: TextStyle(fontWeight: FontWeight.bold)),
              automaticallyImplyLeading: false,
              actions: [IconButton(icon: const Icon(Icons.close), onPressed: () => Navigator.pop(context))],
            ),
            Expanded(
              child: PageView.builder(
                scrollDirection: Axis.vertical,
                itemCount: store.posts.isEmpty ? 1 : store.posts.length,
                itemBuilder: (_, i) {
                  if (store.posts.isEmpty) return const Center(child: Text('Chưa có Reels nào.'));
                  final p = store.posts[i];
                  return Container(
                    margin: const EdgeInsets.all(14),
                    padding: const EdgeInsets.all(24),
                    decoration: BoxDecoration(
                      borderRadius: BorderRadius.circular(20),
                      gradient: const LinearGradient(colors: [Color(0xFF7C3AED), Color(0xFF1877F2)], begin: Alignment.topLeft, end: Alignment.bottomRight),
                    ),
                    child: Column(
                      mainAxisAlignment: MainAxisAlignment.end,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text('@${p.authorName}', style: const TextStyle(color: Colors.white, fontSize: 18, fontWeight: FontWeight.bold)),
                        const SizedBox(height: 8),
                        Text(p.content, style: const TextStyle(color: Colors.white, fontSize: 15)),
                      ],
                    ),
                  );
                },
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class RedeemVoucherDialog extends StatefulWidget {
  final FirebaseStore store;
  const RedeemVoucherDialog({super.key, required this.store});

  @override
  State<RedeemVoucherDialog> createState() => _RedeemVoucherDialogState();
}

class _RedeemVoucherDialogState extends State<RedeemVoucherDialog> {
  final _ctrl = TextEditingController();
  String _msg = '';

  @override
  Widget build(BuildContext context) {
    return AlertDialog(
      title: const Text('Nhập mã Voucher', style: TextStyle(fontWeight: FontWeight.bold)),
      content: SizedBox(
        width: 400,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(controller: _ctrl, decoration: const InputDecoration(labelText: 'Mã Voucher', border: OutlineInputBorder())),
            if (_msg.isNotEmpty) Padding(padding: const EdgeInsets.only(top: 10), child: Text(_msg, style: const TextStyle(fontWeight: FontWeight.bold))),
          ],
        ),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.pop(context), child: const Text('Đóng')),
        FilledButton(
          onPressed: () async {
            final (_, msg) = await widget.store.redeemVoucher(_ctrl.text);
            setState(() => _msg = msg);
          },
          child: const Text('Đổi mã'),
        ),
      ],
    );
  }
}
