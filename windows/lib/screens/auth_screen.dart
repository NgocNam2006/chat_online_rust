import 'package:flutter/material.dart';
import '../main.dart';
import '../services/firebase_store.dart';
import '../services/rust_bridge.dart';

class AuthScreen extends StatefulWidget {
  final FirebaseStore store;
  const AuthScreen({super.key, required this.store});

  @override
  State<AuthScreen> createState() => _AuthScreenState();
}

class _AuthScreenState extends State<AuthScreen> {
  bool _isRegister = false;
  bool _obscurePassword = true;
  bool _requires2FA = false;
  String? _feedback;
  bool _isError = false;

  final _usernameCtrl = TextEditingController();
  final _displayNameCtrl = TextEditingController();
  final _emailCtrl = TextEditingController();
  final _passwordCtrl = TextEditingController();
  final _totpCtrl = TextEditingController();

  @override
  void dispose() {
    _usernameCtrl.dispose();
    _displayNameCtrl.dispose();
    _emailCtrl.dispose();
    _passwordCtrl.dispose();
    _totpCtrl.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    setState(() {
      _feedback = null;
      _isError = false;
    });
    if (_isRegister) {
      final (ok, msg) = await widget.store.register(
        _usernameCtrl.text,
        _displayNameCtrl.text,
        _emailCtrl.text,
        _passwordCtrl.text,
      );
      if (!mounted) return;
      setState(() {
        _isError = !ok;
        _feedback = msg;
      });
    } else {
      final (ok, msg) = await widget.store.login(
        _usernameCtrl.text,
        _passwordCtrl.text,
        totpCode: _totpCtrl.text,
      );
      if (!mounted) return;
      if (msg == 'REQUIRE_2FA') {
        setState(() {
          _requires2FA = true;
          _isError = false;
          _feedback = 'Tài khoản bật bảo mật 2FA. Vui lòng nhập mã 6 số.';
        });
      } else {
        setState(() {
          _isError = !ok;
          _feedback = msg;
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final isDark = Theme.of(context).brightness == Brightness.dark;
    return Scaffold(
      body: Container(
        width: double.infinity,
        height: double.infinity,
        decoration: BoxDecoration(
          gradient: LinearGradient(
            begin: Alignment.topCenter,
            end: Alignment.bottomCenter,
            colors: isDark
                ? const [Color(0xFF18191A), Color(0xFF1F2229), Color(0xFF18191A)]
                : const [Color(0xFFEEF2FF), Color(0xFFF0FDFA), Color(0xFFF8FAFC)],
          ),
        ),
        child: Center(
          child: SingleChildScrollView(
            padding: const EdgeInsets.symmetric(horizontal: 22, vertical: 24),
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 460),
              child: Column(
                mainAxisAlignment: MainAxisAlignment.center,
                children: [
                  Container(
                    width: 76,
                    height: 76,
                    decoration: BoxDecoration(
                      shape: BoxShape.circle,
                      color: kFacebookBlue.withValues(alpha: 0.14),
                    ),
                    child: const Icon(Icons.forum, color: kFacebookBlue, size: 38),
                  ),
                  const SizedBox(height: 14),
                  Text(
                    'Chat Online',
                    style: TextStyle(
                      fontSize: 28,
                      fontWeight: FontWeight.w800,
                      color: isDark ? Colors.white : const Color(0xFF0F172A),
                    ),
                  ),
                  const SizedBox(height: 4),
                  const Text(
                    'Mạng xã hội & Trò chuyện cộng đồng trực tuyến',
                    style: TextStyle(fontSize: 13, color: Color(0xFF64748B)),
                    textAlign: TextAlign.center,
                  ),
                  const SizedBox(height: 4),
                  Text(
                    'Flutter Windows Native • ${RustBridge.engineVersion()}',
                    style: const TextStyle(fontSize: 11, color: Color(0xFF94A3B8)),
                  ),
                  const SizedBox(height: 22),
                  Card(
                    elevation: 6,
                    shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(24)),
                    child: Padding(
                      padding: const EdgeInsets.all(20),
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.stretch,
                        children: [
                          Row(
                            children: [
                              Expanded(
                                child: ChoiceChip(
                                  selected: !_isRegister,
                                  label: const Center(child: Text('Đăng nhập', style: TextStyle(fontWeight: FontWeight.bold))),
                                  onSelected: (_) => setState(() {
                                    _isRegister = false;
                                    _feedback = null;
                                  }),
                                ),
                              ),
                              const SizedBox(width: 8),
                              Expanded(
                                child: ChoiceChip(
                                  selected: _isRegister,
                                  label: const Center(child: Text('Đăng ký mới', style: TextStyle(fontWeight: FontWeight.bold))),
                                  onSelected: (_) => setState(() {
                                    _isRegister = true;
                                    _requires2FA = false;
                                    _feedback = null;
                                  }),
                                ),
                              ),
                            ],
                          ),
                          const SizedBox(height: 14),
                          if (_isRegister) ...[
                            TextField(
                              controller: _displayNameCtrl,
                              decoration: InputDecoration(
                                labelText: 'Tên hiển thị',
                                prefixIcon: const Icon(Icons.badge),
                                border: OutlineInputBorder(borderRadius: BorderRadius.circular(14)),
                              ),
                            ),
                            const SizedBox(height: 12),
                            TextField(
                              controller: _emailCtrl,
                              decoration: InputDecoration(
                                labelText: 'Email (bắt buộc để nhận mã xác nhận)',
                                hintText: 'example@gmail.com',
                                prefixIcon: const Icon(Icons.email),
                                border: OutlineInputBorder(borderRadius: BorderRadius.circular(14)),
                              ),
                            ),
                            const SizedBox(height: 12),
                          ],
                          TextField(
                            controller: _usernameCtrl,
                            decoration: InputDecoration(
                              labelText: _isRegister ? 'Tên đăng nhập' : 'Tên đăng nhập hoặc Email',
                              prefixIcon: const Icon(Icons.person),
                              border: OutlineInputBorder(borderRadius: BorderRadius.circular(14)),
                            ),
                          ),
                          const SizedBox(height: 12),
                          TextField(
                            controller: _passwordCtrl,
                            obscureText: _obscurePassword,
                            onSubmitted: (_) => _submit(),
                            decoration: InputDecoration(
                              labelText: 'Mật khẩu',
                              prefixIcon: const Icon(Icons.lock),
                              suffixIcon: IconButton(
                                icon: Icon(_obscurePassword ? Icons.visibility : Icons.visibility_off),
                                onPressed: () => setState(() => _obscurePassword = !_obscurePassword),
                              ),
                              border: OutlineInputBorder(borderRadius: BorderRadius.circular(14)),
                            ),
                          ),
                          if (_requires2FA && !_isRegister) ...[
                            const SizedBox(height: 12),
                            TextField(
                              controller: _totpCtrl,
                              keyboardType: TextInputType.number,
                              decoration: InputDecoration(
                                labelText: 'Mã xác thực 2FA (6 số)',
                                prefixIcon: const Icon(Icons.security),
                                border: OutlineInputBorder(borderRadius: BorderRadius.circular(14)),
                              ),
                            ),
                          ],
                          if (_feedback != null) ...[
                            const SizedBox(height: 10),
                            Text(
                              _feedback!,
                              textAlign: TextAlign.center,
                              style: TextStyle(
                                fontSize: 13,
                                fontWeight: FontWeight.w600,
                                color: _isError ? kDangerRed : Colors.green,
                              ),
                            ),
                          ],
                          const SizedBox(height: 16),
                          FilledButton(
                            onPressed: widget.store.isLoading ? null : _submit,
                            style: FilledButton.styleFrom(
                              backgroundColor: kFacebookBlue,
                              padding: const EdgeInsets.symmetric(vertical: 14),
                              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
                            ),
                            child: widget.store.isLoading
                                ? const SizedBox(width: 20, height: 20, child: CircularProgressIndicator(strokeWidth: 2, color: Colors.white))
                                : Text(
                                    _isRegister ? 'Đăng ký tài khoản' : (_requires2FA ? 'Xác nhận 2FA' : 'Đăng nhập'),
                                    style: const TextStyle(fontSize: 15, fontWeight: FontWeight.bold, color: Colors.white),
                                  ),
                          ),
                          const SizedBox(height: 10),
                          OutlinedButton.icon(
                            onPressed: widget.store.isLoading ? null : () => widget.store.loginAsGuest(),
                            icon: const Icon(Icons.person_outline),
                            label: const Text('Trải nghiệm với tư cách Khách'),
                            style: OutlinedButton.styleFrom(
                              padding: const EdgeInsets.symmetric(vertical: 12),
                              shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
                            ),
                          ),
                        ],
                      ),
                    ),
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
