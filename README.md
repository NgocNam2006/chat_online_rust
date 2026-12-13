# Chat Online Rust (`com.chatonline.io` — `v3.0-rust`)

Phiên bản **Chat Online** viết **thuần bằng Rust** cho Android (`arm64-v8a` & `armeabi-v7a`), đồng bộ 1:1 kiến trúc tính năng và bố cục theo bản app Android gốc (`chat_online`), kết nối trực tiếp dự án Firebase **`chat-online-rust-747`**.

## Kiến trúc Pure Rust (`v3.0-rust`)
- **Không dùng bất kỳ mã nguồn nào của bản Web**: 100% logic, kết nối Firestore REST API, Auth + Email OTP, Chat (Chung/Riêng/Nhóm), Thông báo, Hồ sơ cá nhân, Cài đặt, Quản trị Admin 5 tab, Ví Coin, Voucher, Trò chơi (Đỏ Đen & Tiến Lên) và giao diện đều viết bằng **Rust Native (`rust-core/src/*.rs`)**.
- **Giao diện & điều hướng giống app Android gốc**:
  - Thanh tiêu đề 2 tầng kiểu Facebook (`[≡] [Tên tab] [+] [🔍] [💬]` + thanh tab trên: `Bảng tin | Chat | Thông báo | Donate | Cài đặt | Admin | Cá nhân`).
  - Hỗ trợ chuyển đổi chế độ **Sáng / Tối** ngay trong menu `≡`.
  - Menu `≡` đầy đủ: Reels, Trang, Đơn hàng và thanh toán, Nhập Voucher, Trò chơi, Hội nhóm cộng đồng, Bài viết đã lưu, Cài đặt & Bảo mật, Đăng xuất.
