# Chat Online Rust (`com.chatonline.io` — `v3.1-rust`)

Phiên bản **Chat Online** cho Android (`arm64-v8a` & `armeabi-v7a`), kết hợp giao diện **Jetpack Compose Material3** giống hoàn toàn 100% bản gốc (`chat_online`) cùng lõi **Rust Native (`libchat_online_rust.so`)** qua JNI, kết nối dự án Firebase **`chat-online-rust-747`**.

## Kiến trúc Hybrid Jetpack Compose + Rust Native Core (`v3.1-rust`)
- **Giao diện & Tính năng 1:1 bản gốc (`app/src/main/java/com/chatonline/io/`)**:
  - Giữ nguyên 100% thiết kế Material3, chế độ Sáng/Tối, thanh tiêu đề 2 tầng Facebook-style, Bảng tin, Stories, Reels, Chat (Chung / Riêng 1-1 / Nhóm / Cuộc gọi / Voice / Poll), Hội nhóm cộng đồng, Trang & Quảng cáo, Thông báo & Kết bạn, Trang cá nhân, Cài đặt & Bảo mật 2FA, Admin Control Panel 5 tab, Đơn hàng & Thanh toán (Coin + Cảnh báo tiền ảo + Chuyển tiền + Trả góp + Voucher + Lịch sử), Donate (VietQR + mở trực tiếp Vietcombank), Đỏ Đen multiplayer 20s & Tiến Lên Miền Nam.
- **Lõi Rust Native (`rust-core/src/*.rs` → `libchat_online_rust.so`)**:
  - `tienlen.rs`: Engine luật Tiến Lên Miền Nam & Bot AI native.
  - `security.rs`: Xác thực 2FA TOTP (RFC-6238) native.
  - `smtp.rs`: Gửi OTP qua Gmail SMTP (`lettre` + `rustls` + `webpki-roots`).
  - `lib.rs` ↔ `RustCoreBridge.kt` (Android JNI) & `RustBridge.swift` (iOS C-ABI FFI): Cầu nối tốc độ cao cho Android (`.apk`) và iOS (`.ipa` — `ios/`, biên dịch qua `.github/workflows/ios.yml`).
- **Windows Desktop Thuần Rust 100% (`windows/` — Tauri v2 + Leptos WASM):**
  - Giao diện viết thuần Rust bằng **Leptos 0.7** (`windows/ui/`) + backend **Tauri v2** (`windows/src-tauri/`), dùng chung `rust-core` và kết nối Firebase `chat-online-rust-747`.
  - Đóng gói thành bộ cài đặt chuẩn **NSIS Setup (`.exe`)** qua `.github/workflows/windows.yml` trên `windows-latest`.
