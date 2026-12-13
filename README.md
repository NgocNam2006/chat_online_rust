# Chat Online Rust (`com.chatonline.io` • `v1.0-rust`)

Phiên bản **Rust Native Core** của ứng dụng mạng xã hội & trò chơi **Chat Online**, kết nối với dự án Firebase riêng **`chat-online-rust-747`**.

## Kiến trúc
- **`rust-core/`**: Thư viện Rust biên dịch sang `.so` (`arm64-v8a`, `armeabi-v7a`) qua `cargo-ndk`:
  - `src/server.rs`: Embedded HTTP server (`tiny_http`) đóng gói toàn bộ tài nguyên giao diện vào binary Rust & cung cấp API cục bộ.
  - `src/tienlen.rs`: Bộ luật Tiến Lên Miền Nam + AI Bot viết bằng Rust thuần.
  - `src/wallet.rs`: Bộ tính toán trả góp (1/3/5/7/9 tháng) & lãi suất Coin bằng Rust.
  - `src/security.rs`: Xác thực 2FA RFC-6238 TOTP (Google Authenticator) bằng Rust.
  - `src/smtp.rs`: Gửi mã OTP qua Gmail SMTP (Rust `lettre` + `rustls-tls`).
- **`app/`**: Lớp vỏ Android siêu nhẹ (`com.chatonline.io`, `versionName = "1.0-rust"`) nạp `libchat_online_rust.so` qua JNI (`RustBridge`), hỗ trợ chọn ảnh native và mở ứng dụng ngân hàng (`com.VCB`).
- **`firestore.rules`**: Luật bảo mật Cloud Firestore cho project **`chat-online-rust-747`**.
