# Chat Online Rust (`v3.5.3-rust`)

Ứng dụng mạng xã hội & trò chơi đa nền tảng với **lõi nghiệp vụ tập trung hoàn toàn trong Rust Core (`rust-core/`)**, dùng chung cho **Android**, **iOS**, và **Windows**, đồng bộ thời gian thực trên **Firebase (`chat-online-rust-747`)**.

## Kiến trúc đa nền tảng (`v3.5.3-rust`)

| Nền tảng | Giao diện & Runtime | Tích hợp Rust Core (`v3.5.3-rust`) | Dữ liệu Firebase (`chat-online-rust-747`) | Định dạng đóng gói |
| :--- | :--- | :--- | :--- | :--- |
| **Android** (`app/`) | Jetpack Compose Material 3 (Kotlin) | `libchat_online_rust.so` (JNI) | Firebase Android SDK + Rust Core | `Chat-Online-Rust-v3.5.3-rust.apk` |
| **iOS** (`ios/`) | **SwiftUI** (chuẩn Apple, iOS 15+, không WebView) | `libchat_online_rust.a` (Static C-ABI) | **Firebase iOS SDK (SPM)** + Rust Core | `Chat-Online-Rust-v3.5.3-rust.ipa` |
| **Windows** (`windows/`) | **Tauri v2** (WebView2 nguyên bản) | `chat_online_rust` (Rust Crate trực tiếp) | Firebase Web SDK + Rust Core | `Chat-Online-Rust-v3.5.3-rust-Setup.exe` (NSIS) |

## Các module nghiệp vụ hợp nhất trong Rust Core (`rust-core/src/`)
1. **Auth, Băm mật khẩu & Phiên (`auth.rs`, `security.rs`, `smtp.rs`):** SHA-256 (`sha2`), validate form đăng nhập/đăng ký, tạo Guest, sinh OTP 6 số & kiểm tra hết hạn, sinh secret Base32 2FA & xác thực TOTP (RFC 6238), gửi email OTP SMTP TLS.
2. **Tầng dữ liệu Firestore (`firestore.rs`):** Client REST API v1 (`ureq` rustls) + bộ mã hoá/giải mã Document cho toàn bộ collection (`users`, `social_posts`, `stories`, `global_chat`, `private_chats`, `group_chats`, `community_groups`, `fanpages`, `friend_requests`, `system/config`, `user_wallets`, `wallet_transactions`, `wallet_orders`, `vouchers`, `doden_*`, `tienlen_rooms`).
3. **Ví Coin, Thanh toán, Gói VIP & Voucher (`wallet.rs`):** Kiểm tra số dư, tính cộng/trừ Coin, lập kế hoạch chuyển Coin 2 chiều (`wallet_transactions`), **quản lý & xác thực mua 5 gói thành viên VIP (`FREE 0 Coin`, `PLUS 200,000 Coin`, `PRO 500,000 Coin`, `ULTRA 1,000,000 Coin`, `ULTIMATE 2,000,000 Coin`) + tự động cấp Tick xanh từ `PLUS` trở lên**, kiểm tra điều kiện/lượt dùng Voucher, tính lịch trả góp (`wallet_orders`).
4. **Trò chơi (`doden.rs`, `tienlen.rs`):**
   - **Đỏ Đen 20s:** Đồng bộ phiên 20 giây, tung 3 xúc xắc, tính Tài/Xỉu, tính tiền thắng/thua & ngưỡng thông báo thắng lớn `>= 50,000,000 Coin`.
   - **Tiến Lên Miền Nam:** Chia 52 lá (2/3/4 người), quản lý lượt/vòng chơi, kiểm tra chặt bài, AI Bot, tính thưởng 4 thứ hạng (`+70%` Nhất / `+30%` Nhì / `-50%` Ba / `-100%` Bét).
5. **Mạng xã hội, Chat & Quản trị (`social.rs`):** Lọc/tìm kiếm/sắp xếp bài viết, tính `chatId` Chat Riêng, đếm badge chưa đọc, kiểm tra `maintenanceMode`, `isBanned` & phân quyền `ADMIN`/`COLLABORATOR`/`USER`/`GUEST`.
6. **Cập nhật & Tiện ích (`utils.rs`):** Gọi GitHub Releases API lọc `.apk`/`.ipa`/`.exe`, tạo URL VietQR (`970436` / `1070305973` / `HO NGOC NAM`), định dạng Coin/thời gian, chuyển đổi **Lịch Âm Việt Nam** (`solar_to_lunar_json`).

---

## Cấu trúc thư mục dự án

```text
chat_online_rust/
├── rust-core/                         # Lõi nghiệp vụ Rust dùng chung cho cả 3 nền tảng
│   ├── Cargo.toml                     # crate-type: cdylib, staticlib, rlib (v3.4.0)
│   └── src/
│       ├── lib.rs                     # Export Android JNI (.so), iOS C-ABI (.a) & Rust crate
│       ├── auth.rs                    # SHA-256, validate đăng ký/đăng nhập, Guest, OTP, Base32
│       ├── security.rs                # Xác thực TOTP 2FA (RFC 6238 HMAC-SHA1)
│       ├── smtp.rs                    # Gửi email OTP qua SMTP TLS (lettre + rustls)
│       ├── firestore.rs               # Client Firestore REST API v1 & parser/encoder Document
│       ├── wallet.rs                  # Ví Coin, chuyển Coin 2 chiều, Voucher, trả góp
│       ├── doden.rs                   # Logic Đỏ Đen 20s, 3 xúc xắc, thông báo thắng >= 50M Coin
│       ├── tienlen.rs                 # Chia 52 lá, luật chặt bài, AI Bot & chia thưởng 4 hạng
│       ├── social.rs                  # Lọc/sắp xếp bài viết, chatId, unread, phân quyền Admin
│       └── utils.rs                   # GitHub Update Checker, VietQR, format Coin, Lịch Âm VN
├── app/                               # Ứng dụng Android (Kotlin + Jetpack Compose Material 3)
│   ├── build.gradle.kts               # com.chatonline.io, versionCode 7, versionName 3.4-rust
│   └── src/main/java/com/chatonline/io/
│       ├── MainActivity.kt            # Scaffold 2 hàng kiểu Facebook, Menu 10 mục, Banner
│       ├── data/RustCoreBridge.kt     # Cầu nối JNI gọi libchat_online_rust.so
│       ├── data/AppStorage.kt         # Đồng bộ Firestore & phiên đăng nhập bền vững
│       ├── ui/screens/                # Auth, SocialFeed, GlobalChat, Donate, Profile, Settings, Admin
│       └── ui/components/             # GamesHub, TienLen, OrdersPayments, CommunityGroups, Fanpages
├── ios/                               # Ứng dụng iOS Native (SwiftUI + Firebase iOS SDK SPM)
│   ├── project.yml                    # Cấu hình XcodeGen (iOS 15+, FirebaseCore/Firestore SPM)
│   ├── Info.plist                     # Bundle v3.4.0 (build 7)
│   ├── ChatOnlineRust-Bridging-Header.h
│   └── Sources/
│       ├── ChatOnlineApp.swift        # AuthScreen, Scaffold 2 hàng & Menu 10 mục chuẩn Android
│       ├── FeatureViews.swift         # Feed, Comments, Chat 3 tab, Donate, Profile, Games, Admin
│       ├── FirebaseStore.swift        # SnapshotListener real-time đồng bộ schema Android
│       └── RustBridge.swift           # Wrapper Swift gọi tĩnh libchat_online_rust.a
├── windows/                           # Ứng dụng Windows Desktop (Tauri v2 + WebView2 + Rust Core)
│   ├── src-tauri/                     # Rust backend gọi trực tiếp crate chat_online_rust & NSIS
│   └── dist/                          # Giao diện nguyên bản giống Android (Donate không nút chuyển khoản)
├── .github/workflows/
│   ├── main.yml                       # Build Android APK (workflow_dispatch thủ công)
│   ├── ios.yml                        # Build iOS Unsigned IPA trên macos-latest + kiểm tra otool -L
│   └── windows.yml                    # Build Windows NSIS Setup .exe trên windows-latest
├── firebase.json                      # Cấu hình Firebase project
└── firestore.rules                    # Luật bảo mật Firestore cho chat-online-rust-747
```

---

## Tính năng chính

- **Tài khoản & Bảo mật:** Đăng nhập (Username hoặc Email), Đăng ký, chế độ Khách (Guest), lưu phiên đăng nhập bền vững khi thoát app, xác thực 2FA TOTP (Rust), gửi OTP qua email SMTP TLS.
- **Mạng xã hội:** Bảng tin, Stories, Tìm kiếm, Bộ lọc (*Tất cả / Mới nhất / Phổ biến / Đã lưu*), Thích, Bình luận, Trang cá nhân, Hội nhóm cộng đồng, Fanpages, Reels.
- **Nhắn tin thời gian thực:** 3 chế độ **Chat Chung**, **Chat Riêng** (`chatId` chuẩn hoá từ Rust Core) và **Nhóm Chat** (`group_chats`).
- **Ví Coin, Đơn hàng & Voucher:** Đơn vị tiền ảo **Coin** (kèm cảnh báo tiền ảo rõ ràng), chuyển Coin giữa tài khoản có ghi lịch sử trừ/cộng (`wallet_transactions`), đổi mã Voucher, quản lý đơn hàng/trả góp (`wallet_orders`).
- **Trung tâm Trò chơi:**
  - **Đỏ Đen (Tài Xỉu 20s):** Đếm ngược 20 giây liên tục, đặt Tài/Xỉu tùy chọn mức cược + `ALL IN`, lịch sử phiên, chat phòng chung và thông báo tổng khi thắng `>= 50,000,000 Coin`.
  - **Tiến Lên Miền Nam:** Tạo/vào phòng 2–4 người, tùy chọn Bot AI (Rust) hoặc người chơi, chat riêng phòng, đánh phân đủ 4 hạng (Nhất `+70%`, Nhì `+30%`, Ba `-50%`, Bét `-100%`).
- **Donate & Cập nhật:** Tạo mã VietQR trực tiếp (`Vietcombank • 1070305973 • HO NGOC NAM`), hỗ trợ mở nhanh app Vietcombank trên Android/iOS (Windows chỉ hiển thị QR & sao chép STK), kiểm tra cập nhật tự động từ GitHub Releases cho đúng nền tảng (`.apk` / `.ipa` / `.exe`).
- **Quản trị viên (Admin / CTV):** Phát/xoá thông báo toàn hệ thống (hỗ trợ xuống dòng & nút ẩn `×`), bật/tắt chế độ bảo trì, cấp/gỡ Tích xanh, khoá/mở khoá tài khoản, tạo mã Voucher.

---

## Cấu hình Firebase & GitHub Actions Secrets

Toàn bộ thông tin nhạy cảm (App ID, Project ID, Package ID, API Key, SMTP) **không lưu trong mã nguồn** mà được cấu hình tại:
> **GitHub Repo → `Settings` → `Secrets and variables` → `Actions` → `Repository secrets`**

| Tên Secret | Mô tả & Giá trị mẫu | Nền tảng / Workflow sử dụng |
| :--- | :--- | :--- |
| `APP_PACKAGE_ID` | Package / Bundle ID của ứng dụng (VD: `com.chatonline.io`) | Android (`main.yml`), iOS (`ios.yml`), Windows (`windows.yml`) |
| `FIREBASE_PROJECT_ID` | Project ID trên Firebase Console (VD: `chat-online-rust-747`) | Android, iOS, Windows |
| `FIREBASE_SENDER_ID` | Messaging Sender ID (Project Number trên Firebase) | Android, iOS, Windows |
| `FIREBASE_API_KEY` | Firebase API Key (dùng cho Android & Windows Web SDK) | Android (`main.yml`), Windows (`windows.yml`) |
| `FIREBASE_ANDROID_APP_ID` | App ID của ứng dụng Android (`1:...:android:...`) | Android (`main.yml` → `BuildConfig`) |
| `FIREBASE_IOS_APP_ID` | App ID của ứng dụng iOS (`1:...:ios:...`) | iOS (`ios.yml` → tạo `GoogleService-Info.plist`) |
| `FIREBASE_IOS_API_KEY` | API Key riêng cho ứng dụng iOS trên Firebase | iOS (`ios.yml` → tạo `GoogleService-Info.plist`) |
| `FIREBASE_WEB_APP_ID` | App ID của ứng dụng Web (`1:...:web:...`) | Windows Tauri v2 (`windows.yml` → `main.rs`) |
| `FIREBASE_WINDOWS_APP_ID` | App ID riêng của ứng dụng Windows trên Firebase (dự phòng/mở rộng) | Firebase Project `chat-online-rust-747` |
| `SMTP_EMAIL` | Địa chỉ Gmail dùng để gửi mã OTP xác thực | Rust Core (`smtp.rs`) — Android, iOS, Windows |
| `SMTP_APP_PASSWORD` | Mật khẩu ứng dụng (Google App Password 16 ký tự) | Rust Core (`smtp.rs`) — Android, iOS, Windows |

> **Lưu ý khi đổi Project Firebase hoặc tên gói:** Chỉ cần sửa giá trị các Secret tương ứng trên GitHub rồi chạy lại workflow (`main.yml`, `ios.yml`, `windows.yml`) — không cần chỉnh sửa mã nguồn.

---

## Quy trình CI/CD (GitHub Actions)

- **Android (`.github/workflows/main.yml`):** Chỉ chạy khi kích hoạt thủ công (`workflow_dispatch`). Biên dịch `rust-core` cho `arm64-v8a` & `armeabi-v7a` bằng `cargo-ndk`, sau đó build APK bằng Gradle.
- **iOS (`.github/workflows/ios.yml`):** Chạy trên `macos-latest`. Biên dịch `libchat_online_rust.a` (`aarch64-apple-ios`), tạo `GoogleService-Info.plist` từ Secrets, sinh dự án Xcode bằng `xcodegen`, giải quyết Firebase iOS SDK qua SPM, kiểm tra `otool -L` đảm bảo liên kết tĩnh 100%, rồi đóng gói `ChatOnlineRust.ipa` (unsigned).
- **Windows (`.github/workflows/windows.yml`):** Chạy trên `windows-latest`. Biên dịch `windows/src-tauri` liên kết trực tiếp crate `chat_online_rust` và đóng gói bộ cài đặt NSIS (`*-setup.exe`).

---

## Gói thành viên VIP (trong mục Đơn hàng và thanh toán)

Mỗi tài khoản hiển thị bảng hiệu gói ngay cạnh tên theo định dạng **`Tên | [BẢNG HIỆU] | ✓ Tick xanh`** trên cả **Bảng tin, Bình luận, Trang cá nhân, Chat (Chat Chung, Chat Riêng, Nhóm Chat, Voice)** và **Control Panel** trên cả 3 nền tảng Android, iOS và Windows (toàn bộ logic xác thực, tính giá 1 tháng / 12 tháng, tính **HSD còn lại** và **hủy gói** tập trung trong `rust-core/src/wallet.rs`). Người dùng có thể xem trực tiếp **HSD còn lại & ngày hết hạn**, nút **Gia hạn** đặt phía trên nút **Hủy gói** (có hộp thoại xác nhận), mọi giao dịch trừ Coin đều yêu cầu **xác thực mật khẩu** (Android & iOS có thêm tùy chọn **vân tay / Face ID**), và Quản trị viên (`ADMIN`) có thể chỉnh sửa trực tiếp gói thành viên của bất kỳ tài khoản nào trong **Control Panel**. Cả 3 nền tảng Android, iOS và Windows sử dụng đồng bộ chung một biểu tượng ứng dụng.

| Gói | Giá 1 tháng | Giá 12 tháng (-20%) | Bảng hiệu cạnh tên | Quyền lợi Tick xanh |
| :--- | :--- | :--- | :--- | :--- |
| **FREE** | `0 Coin` (kích hoạt sẵn) | `0 Coin` (kích hoạt sẵn) | Nền xám (`#64748B → #94A3B8`) | Không |
| **PLUS** | `200,000 Coin` | `1,920,000 Coin` | Nền xanh lá (`#16A34A → #22C55E`) | ✅ Tự động kích hoạt |
| **PRO** | `500,000 Coin` | `4,800,000 Coin` | Gradient Xanh Lam–Ngọc (`#2563EB → #06B6D4`) | ✅ Tự động kích hoạt |
| **ULTRA** | `1,000,000 Coin` | `9,600,000 Coin` | Gradient Tím–Hồng rực rỡ (`#7C3AED → #EC4899 → #F43F5E`) | ✅ Tự động kích hoạt |
| **ULTIMATE** | `2,000,000 Coin` | `19,200,000 Coin` | Gradient Đa sắc Hoàng Kim viền vàng (`#F59E0B → #EF4444 → #A855F7 → #06B6D4`) | ✅ Tự động kích hoạt |

---

## Tải xuống & Cài đặt (`v3.5.3-rust`)

Tải trực tiếp các bản phát hành mới nhất tại [GitHub Releases (`v3.5.3-rust`)](https://github.com/NgocNam2006/chat_online_rust/releases/tag/v3.5.3-rust):

- **Android:** Tải `Chat-Online-Rust-v3.5.3-rust.apk` và cài đặt trực tiếp.
- **iOS:** Tải `Chat-Online-Rust-v3.5.3-rust.ipa` (unsigned) và cài qua AltStore / SideStore / Sideloadly / TrollStore.
- **Windows:** Tải `Chat-Online-Rust-v3.5.3-rust-Setup.exe` và chạy trình cài đặt NSIS.
