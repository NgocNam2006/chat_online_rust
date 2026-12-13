## Chat Online Rust v3.1-rust (`com.chatonline.io`)

Phiên bản đa nền tảng (**Android • iOS • Windows**) đồng bộ **100% giao diện & tính năng nguyên bản** kết hợp lõi **Rust Native (`rust-core`)** và dự án Firebase **`chat-online-rust-747`**.

### Các tệp tải về trong bản phát hành này
| Nền tảng | Tệp cài đặt | Kiến trúc & Ghi chú |
| :--- | :--- | :--- |
| **Android** | `Chat-Online-Rust-v3.1-rust.apk` | Jetpack Compose Material3 + Rust Native JNI (`arm64-v8a` & `armeabi-v7a`) |
| **iOS** | `Chat-Online-Rust-v3.1-rust.ipa` | iOS `arm64` unsigned (cài qua TrollStore / AltStore / Sideloadly / ESign) + Embedded Rust Server |
| **Windows** | `Chat-Online-Rust-v3.1-rust-Setup.exe` | Trình cài đặt chuẩn NSIS (Tauri v2 + Rust Core, tạo shortcut Start Menu/Desktop & gỡ cài đặt) |

### Tính năng & Nâng cấp trong v3.1-rust
- **Đồng bộ 100% giao diện & tính năng giữa cả 3 nền tảng:**
  - Mạng xã hội đầy đủ: Bảng tin, Stories 24h, Bộ lọc bài viết, Reels, Bài viết đã lưu, Bạn bè & Tìm kiếm, Thông báo & Lời mời kết bạn, Hồ sơ cá nhân, Chế độ Sáng/Tối.
  - Chat realtime (Firebase `chat-online-rust-747`): Chat Chung, Chat Riêng 1-1, Chat Nhóm, Bình chọn, Phản hồi & Ghim tin nhắn.
  - Hội nhóm cộng đồng (giao diện 1:1 Facebook), Trang & Quảng cáo, Trung tâm Bảo mật 2FA TOTP, Admin Control Panel 5 tab.
  - Đơn hàng & Thanh toán (đơn vị **Coin**, cảnh báo tiền ảo, Chuyển Coin có lịch sử, Trả góp, Nhập Voucher, Lịch sử giao dịch).
  - Kho trò chơi: **Đỏ Đen** multiplayer 20 giây (thông báo toàn server thắng >= 50 triệu Coin + chat live + lịch sử cược) và **Tiến Lên Miền Nam** (2/3/4 người + Bot AI Rust + phân hạng Nhất 70% / Nhì 30% / Ba hoàn 50% / Bét mất 100% + chat riêng từng phòng).
  - Trang **Donate** tích hợp mã **VietQR** (bản Android & iOS có nút mở trực tiếp app Vietcombank; bản Windows hiển thị mã VietQR & sao chép STK).
- **Lõi Rust Native (`rust-core`):** Xử lý gửi mã OTP qua Email SMTP (`lettre` + `rustls`), xác thực 2FA TOTP (RFC-6238), Bot AI & luật Tiến Lên Miền Nam.
- **Sửa triệt để lỗi tự đăng xuất khi thoát ứng dụng** trên cả Android, iOS và Windows.
