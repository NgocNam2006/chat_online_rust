# Chat Online Rust (`com.chatonline.io` — `v2.0-rust`)

Phiên bản **Chat Online** viết **thuần bằng Rust** cho Android (`arm64-v8a` & `armeabi-v7a`), liên kết trực tiếp với dự án Firebase **`chat-online-rust-747`**.

## Kiến trúc Pure Rust (`v2.0-rust`)
- **Không JavaScript / Không Kotlin / Không file CSS-HTML ngoài**: Toàn bộ logic ứng dụng, giao tiếp Firebase Firestore, xác thực SHA-256 + Email OTP, Ví Coin, Trò chơi và bộ dựng giao diện đều nằm trong `rust-core/src/*.rs`:
  - `rust-core/src/firestore.rs`: Pure Rust Firebase Firestore REST API v1 client (`reqwest` + `rustls-tls-webpki-roots`).
  - `rust-core/src/auth.rs` & `smtp.rs`: Đăng ký / Đăng nhập / Quên mật khẩu, băm SHA-256, gửi OTP qua Gmail SMTP bằng Rust thuần (`lettre`).
  - `rust-core/src/social.rs`: Bảng tin, Stories, Reels, Đã lưu, Bạn bè, Chat tổng, Hội nhóm cộng đồng, Trang & Quảng cáo, Quản trị Admin.
  - `rust-core/src/wallet.rs`: Ví Coin, cảnh báo tiền ảo, Chuyển Coin giữa người dùng, Đặt đơn hàng, Trả góp, Lịch sử giao dịch, Donate VietQR & Vietcombank.
  - `rust-core/src/games.rs` & `tienlen.rs`: Đỏ Đen multiplayer 20 giây (thông báo thắng ≥ 50 triệu Coin + chat live) & Tiến Lên Miền Nam (2/3/4 người + Bot AI + phân hạng Nhất 70% / Nhì 30% / Ba hoàn 50% / Bét mất 100% + chat phòng).
  - `rust-core/src/security.rs`: Xác thực 2FA TOTP (RFC-6238).
  - `rust-core/src/ui.rs` & `server.rs`: Bộ dựng giao diện và HTTP router nhúng (`tiny_http`) chạy cục bộ trong `libchat_online_rust.so`.
- **Android JNI Shell**: Chỉ gồm duy nhất `MainActivity.java` tối giản (~70 dòng) để khởi động `libchat_online_rust.so` và hỗ trợ mở ứng dụng Vietcombank / chọn tệp native.
