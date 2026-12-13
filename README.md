# Chat Online Rust (`v3.4-rust`)

Ứng dụng mạng xã hội & trò chơi đa nền tảng với **lõi nghiệp vụ tập trung hoàn toàn trong Rust Core (`rust-core/`)**, dùng chung cho **Android**, **iOS**, và **Windows**, đồng bộ thời gian thực trên **Firebase (`chat-online-rust-747`)**.

## Kiến trúc đa nền tảng (`v3.4-rust`)

| Nền tảng | Giao diện & Runtime | Tích hợp Rust Core (`v3.4-rust`) | Dữ liệu Firebase (`chat-online-rust-747`) | Định dạng đóng gói |
| :--- | :--- | :--- | :--- | :--- |
| **Android** (`app/`) | Jetpack Compose Material 3 (Kotlin) | `libchat_online_rust.so` (JNI) | Firebase Android SDK + Rust Core | `Chat-Online-Rust-v3.4-rust.apk` |
| **iOS** (`ios/`) | **SwiftUI** (chuẩn Apple, iOS 15+, không WebView) | `libchat_online_rust.a` (Static C-ABI) | **Firebase iOS SDK (SPM)** + Rust Core | `Chat-Online-Rust-v3.4-rust.ipa` |
| **Windows** (`windows/`) | **Tauri v2** (WebView2 nguyên bản) | `chat_online_rust` (Rust Crate trực tiếp) | Firebase Web SDK + Rust Core | `Chat-Online-Rust-v3.4-rust-Setup.exe` (NSIS) |

## Các module nghiệp vụ hợp nhất trong Rust Core (`rust-core/src/`)
1. **Auth, Băm mật khẩu & Phiên (`auth.rs`, `security.rs`, `smtp.rs`):** SHA-256 (`sha2`), validate form đăng nhập/đăng ký, tạo Guest, sinh OTP 6 số & kiểm tra hết hạn, sinh secret Base32 2FA & xác thực TOTP (RFC 6238), gửi email OTP SMTP TLS.
2. **Tầng dữ liệu Firestore (`firestore.rs`):** Client REST API v1 (`ureq` rustls) + bộ mã hoá/giải mã Document cho toàn bộ collection (`users`, `social_posts`, `stories`, `global_chat`, `private_chats`, `group_chats`, `community_groups`, `fanpages`, `friend_requests`, `system/config`, `user_wallets`, `wallet_transactions`, `wallet_orders`, `vouchers`, `doden_*`, `tienlen_rooms`).
3. **Ví Coin, Thanh toán & Voucher (`wallet.rs`):** Kiểm tra số dư, tính cộng/trừ Coin, lập kế hoạch chuyển Coin 2 chiều (`wallet_transactions`), kiểm tra điều kiện/lượt dùng Voucher, tính lịch trả góp (`wallet_orders`).
4. **Trò chơi (`doden.rs`, `tienlen.rs`):**
   - **Đỏ Đen 20s:** Đồng bộ phiên 20 giây, tung 3 xúc xắc, tính Tài/Xỉu, tính tiền thắng/thua & ngưỡng thông báo thắng lớn `>= 50,000,000 Coin`.
   - **Tiến Lên Miền Nam:** Chia 52 lá (2/3/4 người), quản lý lượt/vòng chơi, kiểm tra chặt bài, AI Bot, tính thưởng 4 thứ hạng (`+70%` Nhất / `+30%` Nhì / `-50%` Ba / `-100%` Bét).
5. **Mạng xã hội, Chat & Quản trị (`social.rs`):** Lọc/tìm kiếm/sắp xếp bài viết, tính `chatId` Chat Riêng, đếm badge chưa đọc, kiểm tra `maintenanceMode`, `isBanned` & phân quyền `ADMIN`/`COLLABORATOR`/`USER`/`GUEST`.
6. **Cập nhật & Tiện ích (`utils.rs`):** Gọi GitHub Releases API lọc `.apk`/`.ipa`/`.exe`, tạo URL VietQR (`970436` / `1070305973` / `HO NGOC NAM`), định dạng Coin/thời gian, chuyển đổi **Lịch Âm Việt Nam** (`solar_to_lunar_json`).
