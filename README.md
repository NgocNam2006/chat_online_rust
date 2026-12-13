# Chat Online Rust (`v3.3-rust`)

Ứng dụng mạng xã hội & trò chơi đa nền tảng **100% Native** (tuyệt đối **không dùng WebView**), đồng bộ giao diện Material 3 và tính năng giống nhau trên cả 3 nền tảng, chia sẻ chung lõi **Rust Core (`rust-core/`)** và dữ liệu thời gian thực trên **Firebase (`chat-online-rust-747`)**.

## Kiến trúc đa nền tảng (`v3.3-rust`)

| Nền tảng | UI Native | Tích hợp Rust Core | Dữ liệu Firebase (`chat-online-rust-747`) | Định dạng đóng gói |
| :--- | :--- | :--- | :--- | :--- |
| **Android** (`app/`) | Jetpack Compose Material 3 (Kotlin) | `libchat_online_rust.so` (JNI) | Firebase Android SDK (`Firestore`) | `Chat-Online-Rust-v3.3-rust.apk` |
| **iOS** (`ios/`) | **SwiftUI** (chuẩn Apple, iOS 15+) | `libchat_online_rust.a` (Static C-ABI) | **Firebase iOS SDK (SPM)** (`FirebaseCore`, `FirebaseFirestore`) | `Chat-Online-Rust-v3.3-rust.ipa` |
| **Windows** (`windows/`) | **Flutter Desktop** (Material 3 giống 100% Android) | `chat_online_rust.dll` (`dart:ffi`) | Firebase Windows App (`Chat Online Rust Windows (Flutter)`) + Firestore | `Chat-Online-Rust-v3.3-rust-Setup.exe` (NSIS) |

## Rust Core (`rust-core/`)
- Xác thực 2FA TOTP (RFC 6238 HMAC-SHA1 Base32).
- Gửi email OTP qua SMTP TLS (`lettre`).
- Động cơ luật chơi & AI Bot **Tiến Lên Miền Nam** (`tienlen_can_beat`, `tienlen_choose_bot_move`).

## Cấu hình GitHub Actions Secrets
Toàn bộ thông tin nhạy cảm (`APP_PACKAGE_ID`, `FIREBASE_PROJECT_ID`, `FIREBASE_ANDROID_APP_ID`, `FIREBASE_IOS_APP_ID`, `FIREBASE_IOS_API_KEY`, `FIREBASE_WINDOWS_APP_ID`, `FIREBASE_WEB_APP_ID`, `FIREBASE_SENDER_ID`, `FIREBASE_API_KEY`, `SMTP_EMAIL`, `SMTP_APP_PASSWORD`) được quản lý qua GitHub Actions Secrets và tự động tiêm vào quá trình build CI/CD.
