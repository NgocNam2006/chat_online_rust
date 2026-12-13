#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod firestore;

use chat_online_rust::{security, smtp, tienlen};
use firestore as fs;
use rand::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserSession {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub email: String,
    pub role: String,
    pub avatar_url: String,
    pub is_guest: bool,
}

fn sha256_hex(s: &str) -> String {
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    h.finalize().iter().map(|b| format!("{:02x}", b)).collect()
}

fn session_file() -> PathBuf {
    let mut p = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    p.push("com.chatonline.io");
    let _ = std::fs::create_dir_all(&p);
    p.push("session.json");
    p
}

fn load_session() -> Option<UserSession> {
    let raw = std::fs::read_to_string(session_file()).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_session(s: Option<&UserSession>) {
    let p = session_file();
    if let Some(u) = s {
        if let Ok(raw) = serde_json::to_string_pretty(u) {
            let _ = std::fs::write(p, raw);
        }
    } else {
        let _ = std::fs::remove_file(p);
    }
}

fn sanitize_email(e: &str) -> String {
    e.trim().to_ascii_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}

#[tauri::command]
fn get_session() -> Option<UserSession> {
    load_session()
}

#[tauri::command]
fn logout() {
    save_session(None);
}

#[tauri::command]
fn login_guest() -> UserSession {
    let u = UserSession {
        id: "guest_win".into(),
        username: "guest".into(),
        display_name: "Khách (Guest)".into(),
        email: String::new(),
        role: "GUEST".into(),
        avatar_url: "😀".into(),
        is_guest: true,
    };
    save_session(Some(&u));
    u
}

#[tauri::command]
async fn send_otp(email: String, purpose: String, recipient_name: String) -> Result<String, String> {
    let clean = email.trim().to_ascii_lowercase();
    if !clean.contains('@') || !clean.contains('.') {
        return Err("Địa chỉ Email không hợp lệ!".into());
    }
    let otp: u32 = rand::thread_rng().gen_range(100_000..=999_999);
    let otp_str = otp.to_string();
    let hash = sha256_hex(&format!("{}:{}:{}", purpose, clean, otp_str));
    let doc_id = format!("{}_{}", purpose, sanitize_email(&clean));
    let now = fs::now_ms();
    fs::set_doc(
        &format!("email_otp_codes/{}", doc_id),
        json!({
            "email": clean, "purpose": purpose, "otpHash": hash,
            "expiresAt": now + 300_000, "used": false, "createdAt": now
        }),
    )
    .await?;

    let to = clean.clone();
    let p = purpose.clone();
    let r = recipient_name.clone();
    tauri::async_runtime::spawn_blocking(move || smtp::send_otp_email(&to, &otp_str, &p, &r))
        .await
        .map_err(|e| e.to_string())??;
    Ok(format!("Đã gửi mã OTP 6 số tới {}!", clean))
}

#[tauri::command]
async fn register_user(
    username: String,
    display_name: String,
    email: String,
    password: String,
    otp: String,
) -> Result<UserSession, String> {
    let uname = username.trim().to_ascii_lowercase();
    let clean_email = email.trim().to_ascii_lowercase();
    let dname = if display_name.trim().is_empty() { uname.clone() } else { display_name.trim().to_string() };
    if uname.len() < 3 { return Err("Tên đăng nhập tối thiểu 3 ký tự!".into()); }
    if password.len() < 6 { return Err("Mật khẩu tối thiểu 6 ký tự!".into()); }

    let doc_id = format!("register_{}", sanitize_email(&clean_email));
    let otp_doc = fs::get_doc(&format!("email_otp_codes/{}", doc_id)).await?
        .ok_or_else(|| "Vui lòng gửi mã OTP trước!".to_string())?;
    let expected = fs::str_f(&otp_doc, "otpHash");
    let got = sha256_hex(&format!("register:{}:{}", clean_email, otp.trim()));
    if expected != got { return Err("Mã OTP không chính xác!".into()); }

    let exist = fs::query_eq("users", "username", json!(uname)).await?;
    if !exist.is_empty() { return Err("Tên đăng nhập đã tồn tại!".into()); }

    let uid = fs::gen_id("u");
    let now = fs::now_ms();
    let role = if uname == "admin" { "ADMIN" } else { "USER" };
    fs::set_doc(
        &format!("users/{}", uid),
        json!({
            "username": uname, "passwordHash": sha256_hex(&password),
            "displayName": dname, "email": clean_email, "emailVerified": true,
            "avatarUrl": "😀", "bio": "", "role": role, "isBanned": false,
            "isChatBanned": false, "friendIds": [], "followerIds": [],
            "blockedIds": [], "bookmarkedPostIds": [], "lastActive": now, "createdAt": now
        }),
    )
    .await?;

    let _ = fs::set_doc(
        &format!("user_wallets/{}", uid),
        json!({
            "userId": uid, "balanceVnd": 100000, "debtVnd": 0,
            "debtMonthsTotal": 0, "debtMonthsRemaining": 0,
            "debtMonthlyDueVnd": 0, "debtInterestRatePercent": 0,
            "badDebtFlag": false, "updatedAt": now
        }),
    )
    .await;

    let session = UserSession {
        id: uid, username: uname, display_name: dname, email: clean_email,
        role: role.into(), avatar_url: "😀".into(), is_guest: false,
    };
    save_session(Some(&session));
    Ok(session)
}

#[tauri::command]
async fn login_user(username: String, password: String) -> Result<UserSession, String> {
    let uname = username.trim().to_ascii_lowercase();
    let docs = fs::query_eq("users", "username", json!(uname)).await?;
    let doc = docs.into_iter().next().ok_or_else(|| "Tài khoản không tồn tại!".to_string())?;
    if fs::bool_f(&doc, "isBanned") {
        return Err("Tài khoản của bạn đã bị khóa!".into());
    }
    let stored = fs::str_f(&doc, "passwordHash");
    if stored != sha256_hex(&password) && stored != password {
        return Err("Mật khẩu không chính xác!".into());
    }
    let session = UserSession {
        id: fs::str_f(&doc, "_id").into(),
        username: fs::str_f(&doc, "username").into(),
        display_name: fs::str_f(&doc, "displayName").into(),
        email: fs::str_f(&doc, "email").into(),
        role: fs::str_f(&doc, "role").into(),
        avatar_url: fs::str_f(&doc, "avatarUrl").into(),
        is_guest: false,
    };
    save_session(Some(&session));
    Ok(session)
}

#[tauri::command]
async fn get_wallet(uid: String) -> Result<Value, String> {
    if uid == "guest_win" || uid.is_empty() {
        return Ok(json!({ "balanceVnd": 0, "debtVnd": 0 }));
    }
    if let Some(w) = fs::get_doc(&format!("user_wallets/{}", uid)).await? {
        return Ok(w);
    }
    let now = fs::now_ms();
    let w = json!({
        "userId": uid, "balanceVnd": 100000, "debtVnd": 0,
        "debtMonthsTotal": 0, "debtMonthsRemaining": 0,
        "debtMonthlyDueVnd": 0, "debtInterestRatePercent": 0,
        "badDebtFlag": false, "updatedAt": now
    });
    let _ = fs::set_doc(&format!("user_wallets/{}", uid), w.clone()).await;
    Ok(w)
}

async fn adjust_coin(uid: &str, actor: &str, delta: i64, tx_type: &str, title: &str, note: &str) -> Result<i64, String> {
    let w = get_wallet(uid.into()).await?;
    let cur = fs::i64_f(&w, "balanceVnd");
    let next = cur + delta;
    if next < 0 { return Err("Số dư Coin không đủ!".into()); }
    let now = fs::now_ms();
    fs::patch_doc(&format!("user_wallets/{}", uid), json!({ "balanceVnd": next, "updatedAt": now })).await?;
    let _ = fs::set_doc(
        &format!("wallet_transactions/{}", fs::gen_id("tx")),
        json!({
            "userId": uid, "type": tx_type, "amountVnd": delta, "balanceAfterVnd": next,
            "debtAfterVnd": fs::i64_f(&w, "debtVnd"), "title": title, "note": note,
            "actorName": actor, "timestamp": now
        }),
    )
    .await;
    Ok(next)
}

#[tauri::command]
async fn list_collection(name: String, limit: usize) -> Result<Vec<Value>, String> {
    fs::list_docs(&name, limit).await
}

#[tauri::command]
async fn create_post(content: String) -> Result<String, String> {
    let u = load_session().ok_or("Chưa đăng nhập!")?;
    if u.is_guest { return Err("Tài khoản Khách không thể đăng bài!".into()); }
    let txt = content.trim();
    if txt.is_empty() { return Err("Nội dung bài viết trống!".into()); }
    fs::set_doc(
        &format!("social_posts/{}", fs::gen_id("p")),
        json!({
            "authorId": u.id, "authorName": u.display_name, "authorAvatar": u.avatar_url,
            "content": txt, "imageUrl": "", "likedBy": [], "boostedLikes": 0,
            "commentCount": 0, "shareCount": 0, "timestamp": fs::now_ms()
        }),
    )
    .await?;
    Ok("Đã đăng bài viết!".into())
}

#[tauri::command]
async fn send_chat(content: String) -> Result<String, String> {
    let u = load_session().ok_or("Chưa đăng nhập!")?;
    let txt = content.trim();
    if txt.is_empty() { return Err("Tin nhắn trống!".into()); }
    fs::set_doc(
        &format!("global_chat/{}", fs::gen_id("m")),
        json!({
            "senderId": u.id, "senderName": u.display_name, "senderAvatar": u.avatar_url,
            "senderRole": u.role, "content": txt, "imageUrl": "", "reactions": {},
            "pollQuestion": "", "pollOptions": [], "timestamp": fs::now_ms(), "isPinned": false
        }),
    )
    .await?;
    Ok("OK".into())
}

#[tauri::command]
async fn transfer_coin(to_username: String, amount: i64, note: String) -> Result<String, String> {
    let u = load_session().ok_or("Chưa đăng nhập!")?;
    if u.is_guest { return Err("Tài khoản Khách không thể chuyển Coin!".into()); }
    if amount <= 0 { return Err("Số Coin phải > 0!".into()); }
    let target = to_username.trim().to_ascii_lowercase();
    let docs = fs::query_eq("users", "username", json!(target)).await?;
    let doc = docs.into_iter().next().ok_or_else(|| format!("Không tìm thấy @{}!", target))?;
    let tid = fs::str_f(&doc, "_id").to_string();
    if tid == u.id { return Err("Không thể tự chuyển cho chính mình!".into()); }
    adjust_coin(&u.id, &u.display_name, -amount, "TRANSFER_OUT", &format!("Chuyển Coin cho @{}", target), &note).await?;
    adjust_coin(&tid, &u.display_name, amount, "TRANSFER_IN", &format!("Nhận Coin từ {}", u.display_name), &note).await?;
    Ok(format!("Đã chuyển {} Coin cho @{}!", amount, target))
}

#[tauri::command]
async fn redeem_voucher(code: String) -> Result<String, String> {
    let u = load_session().ok_or("Chưa đăng nhập!")?;
    if u.is_guest { return Err("Tài khoản Khách không thể nhập Voucher!".into()); }
    let c = code.trim().to_ascii_uppercase();
    let v = fs::get_doc(&format!("vouchers/{}", c)).await?.ok_or("Mã Voucher không tồn tại!")?;
    if !fs::bool_f(&v, "isActive") { return Err("Mã Voucher đã hết hiệu lực!".into()); }
    let mut used = fs::vec_f(&v, "usedByUserIds");
    if used.contains(&u.id) { return Err("Bạn đã dùng mã này rồi!".into()); }
    used.push(u.id.clone());
    fs::patch_doc(&format!("vouchers/{}", c), json!({ "usedByUserIds": used })).await?;
    let val = fs::i64_f(&v, "value");
    adjust_coin(&u.id, &u.display_name, val, "VOUCHER", &format!("Nhập Voucher {}", c), fs::str_f(&v, "description")).await?;
    Ok(format!("Nhận thành công +{} Coin!", val))
}

#[tauri::command]
async fn play_doden(side: String, amount: i64) -> Result<String, String> {
    let u = load_session().ok_or("Chưa đăng nhập!")?;
    if u.is_guest { return Err("Hãy đăng nhập để chơi Đỏ Đen!".into()); }
    if amount <= 0 { return Err("Số Coin cược phải > 0!".into()); }
    let (d1, d2, d3) = {
        let mut rng = rand::thread_rng();
        (rng.gen_range(1..=6u8), rng.gen_range(1..=6u8), rng.gen_range(1..=6u8))
    };
    let sum = d1 + d2 + d3;
    let is_tai = sum >= 11;
    let won = (side == "TAI" && is_tai) || (side == "XIU" && !is_tai);
    let delta = if won { amount } else { -amount };
    adjust_coin(&u.id, &u.display_name, delta, if won { "GAME_WIN" } else { "GAME_BET" }, &format!("Đỏ Đen ({})", side), &format!("{}-{}-{} ({})", d1, d2, d3, sum)).await?;
    Ok(format!("🎲 {}-{}-{} ({} - {}) → {}", d1, d2, d3, sum, if is_tai { "TÀI" } else { "XỈU" }, if won { format!("THẮNG +{} Coin!", amount) } else { format!("THUA -{} Coin", amount) }))
}

#[tauri::command]
fn tienlen_bot_demo(hand: Vec<i32>, table: Vec<i32>) -> Vec<i32> {
    tienlen::choose_bot_move(&hand, &table)
}

#[tauri::command]
fn verify_totp_rust(secret: String, code: String) -> bool {
    security::verify_totp(&secret, &code)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_session,
            logout,
            login_guest,
            send_otp,
            register_user,
            login_user,
            get_wallet,
            list_collection,
            create_post,
            send_chat,
            transfer_coin,
            redeem_voucher,
            play_doden,
            tienlen_bot_demo,
            verify_totp_rust,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Chat Online Rust");
}
