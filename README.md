# Chat Online Rust (`v3.3-rust`)

Ứng dụng mạng xã hội & trò chơi đa nền tảng chia sẻ chung lõi **Rust Core (`rust-core/`)** và dữ liệu thời gian thực trên **Firebase (`chat-online-rust-747`)**.

## Kiến trúc đa nền tảng (`v3.3-rust`)

| Nền tảng | Giao diện & Runtime | Tích hợp Rust Core | Dữ liệu Firebase (`chat-online-rust-747`) | Định dạng đóng gói |
| :--- | :--- | :--- | :--- | :--- |
| **Android** (`app/`) | Jetpack Compose Material 3 (Kotlin) | `libchat_online_rust.so` (JNI) | Firebase Android SDK (`Firestore`) | `Chat-Online-Rust-v3.3-rust.apk` |
| **iOS** (`ios/`) | **SwiftUI** (chuẩn Apple, iOS 15+) | `libchat_online_rust.a` (Static C-ABI) | **Firebase iOS SDK (SPM)** (`FirebaseCore`, `FirebaseFirestore`) | `Chat-Online-Rust-v3.3-rust.ipa` |
| **Windows** (`windows/`) | **Tauri v2 (WebView2 nguyên bản v3.2-rust)** | `chat_online_rust` (Rust Crate trực tiếp) | Firebase Web SDK (`Firestore`) | `Chat-Online-Rust-v3.3-rust-Setup.exe` (NSIS) |

## Rust Core (`rust-core/`)
- Xác thực 2FA TOTP (RFC 6238 HMAC-SHA1 Base32).
- Gửi email OTP qua SMTP TLS (`lettre`).
- Động cơ luật chơi & AI Bot **Tiến Lên Miền Nam** (`tienlen_can_beat`, `tienlen_choose_bot_move`).

## Cấu hình GitHub Actions Secrets
Toàn bộ thông tin nhạy cảm (`APP_PACKAGE_ID`, `FIREBASE_PROJECT_ID`, `FIREBASE_ANDROID_APP_ID`, `FIREBASE_IOS_APP_ID`, `FIREBASE_IOS_API_KEY`, `FIREBASE_WEB_APP_ID`, `FIREBASE_SENDER_ID`, `FIREBASE_API_KEY`, `SMTP_EMAIL`, `SMTP_APP_PASSWORD`) được quản lý qua GitHub Actions Secrets và tự động tiêm vào quá trình build CI/CD.
