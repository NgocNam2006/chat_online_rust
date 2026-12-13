use crate::firestore as fs;
use crate::smtp;
use crate::state::{state, UserSession};
use rand::Rng;
use serde_json::json;
use sha2::{Digest, Sha256};

pub fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn is_valid_email(email: &str) -> bool {
    let e = email.trim();
    if e.len() < 5 || !e.contains('@') {
        return false;
    }
    let parts: Vec<&str> = e.split('@').collect();
    parts.len() == 2 && !parts[0].is_empty() && parts[1].contains('.') && !parts[1].starts_with('.')
}

fn sanitize_email_id(email: &str) -> String {
    email
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect()
}

pub fn send_email_otp(email: &str, purpose: &str, recipient_name: &str) -> Result<(), String> {
    let clean = email.trim().to_ascii_lowercase();
    if !is_valid_email(&clean) {
        return Err("Địa chỉ Email không hợp lệ!".to_string());
    }
    let otp: u32 = rand::thread_rng().gen_range(100_000..=999_999);
    let otp_str = otp.to_string();
    let otp_hash = sha256_hex(&format!("{}:{}:{}", purpose, clean, otp_str));
    let doc_id = format!("{}_{}", purpose, sanitize_email_id(&clean));
    let now = fs::now_ms();

    fs::set_doc(
        &format!("email_otp_codes/{}", doc_id),
        json!({
            "email": clean,
            "purpose": purpose,
            "otpHash": otp_hash,
            "expiresAt": now + 5 * 60 * 1000,
            "used": false,
            "createdAt": now
        }),
    )?;

    smtp::send_otp_email(&clean, &otp_str, purpose, recipient_name)?;
    Ok(())
}

pub fn verify_email_otp(email: &str, purpose: &str, raw_code: &str) -> Result<(), String> {
    let clean = email.trim().to_ascii_lowercase();
    let code: String = raw_code.chars().filter(|c| c.is_ascii_digit()).collect();
    if code.len() != 6 {
        return Err("Mã xác nhận phải gồm 6 chữ số!".to_string());
    }
    let doc_id = format!("{}_{}", purpose, sanitize_email_id(&clean));
    let doc = fs::get_doc(&format!("email_otp_codes/{}", doc_id))?
        .ok_or_else(|| "Không tìm thấy mã xác nhận. Vui lòng gửi lại mã!".to_string())?;
    if fs::bool_field(&doc, "used") {
        return Err("Mã xác nhận này đã được sử dụng!".to_string());
    }
    if fs::now_ms() > fs::i64_field(&doc, "expiresAt") {
        return Err("Mã xác nhận đã hết hạn (quá 5 phút)!".to_string());
    }
    let expected = fs::str_field(&doc, "otpHash");
    let got = sha256_hex(&format!("{}:{}:{}", purpose, clean, code));
    if expected != got {
        return Err("Mã xác nhận không chính xác!".to_string());
    }
    let _ = fs::patch_doc(
        &format!("email_otp_codes/{}", doc_id),
        json!({ "used": true, "verifiedAt": fs::now_ms() }),
    );
    Ok(())
}

pub fn register_user(
    username: &str,
    display_name: &str,
    email: &str,
    password: &str,
    otp_code: &str,
) -> Result<UserSession, String> {
    let uname = username.trim().to_ascii_lowercase();
    let dname = if display_name.trim().is_empty() {
        username.trim()
    } else {
        display_name.trim()
    };
    let clean_email = email.trim().to_ascii_lowercase();

    if uname.len() < 3 {
        return Err("Tên đăng nhập tối thiểu 3 ký tự!".to_string());
    }
    if password.len() < 6 {
        return Err("Mật khẩu tối thiểu 6 ký tự!".to_string());
    }
    verify_email_otp(&clean_email, "register", otp_code)?;

    let existing = fs::query_eq("users", "username", &json!(uname))?;
    if !existing.is_empty() {
        return Err("Tên đăng nhập đã tồn tại!".to_string());
    }

    let uid = fs::gen_id("u");
    let now = fs::now_ms();
    let role = if uname == "admin" { "ADMIN" } else { "USER" };
    let pass_hash = sha256_hex(password);

    fs::set_doc(
        &format!("users/{}", uid),
        json!({
            "username": uname,
            "passwordHash": pass_hash,
            "displayName": dname,
            "email": clean_email,
            "avatarUrl": "",
            "coverUrl": "",
            "thoughtNote": "",
            "bio": "Thành viên Chat Online Rust",
            "role": role,
            "isBanned": false,
            "isChatBanned": false,
            "friendIds": [],
            "followerIds": [],
            "blockedIds": [],
            "bookmarkedPostIds": [],
            "lastActive": now,
            "createdAt": now
        }),
    )?;

    let _ = fs::set_doc(
        &format!("user_wallets/{}", uid),
        json!({
            "userId": uid,
            "balanceVnd": 100000,
            "debtVnd": 0,
            "debtDueAt": 0,
            "debtMonthsTotal": 0,
            "debtMonthsRemaining": 0,
            "debtMonthlyDueVnd": 0,
            "debtInterestRatePercent": 0,
            "badDebtFlag": false,
            "updatedAt": now
        }),
    );

    let session = UserSession {
        id: uid,
        username: uname,
        display_name: dname.to_string(),
        email: clean_email,
        role: role.to_string(),
        avatar_url: String::new(),
        is_guest: false,
    };
    if let Ok(mut s) = state().write() {
        s.user = Some(session.clone());
    }
    Ok(session)
}

pub fn login_user(username: &str, password: &str) -> Result<UserSession, String> {
    let uname = username.trim().to_ascii_lowercase();
    if uname.is_empty() || password.is_empty() {
        return Err("Vui lòng nhập đầy đủ tên đăng nhập và mật khẩu!".to_string());
    }
    let docs = fs::query_eq("users", "username", &json!(uname))?;
    let user_doc = docs
        .into_iter()
        .next()
        .ok_or_else(|| "Tài khoản không tồn tại!".to_string())?;

    if fs::bool_field(&user_doc, "isBanned") {
        return Err("Tài khoản của bạn đã bị khóa bởi Quản trị viên!".to_string());
    }
    let stored_hash = fs::str_field(&user_doc, "passwordHash");
    let input_hash = sha256_hex(password);
    if stored_hash != input_hash && stored_hash != password {
        return Err("Mật khẩu không chính xác!".to_string());
    }

    let uid = fs::str_field(&user_doc, "_id").to_string();
    let _ = fs::patch_doc(&format!("users/{}", uid), json!({ "lastActive": fs::now_ms() }));

    let session = UserSession {
        id: uid,
        username: fs::str_field(&user_doc, "username").to_string(),
        display_name: fs::str_field(&user_doc, "displayName").to_string(),
        email: fs::str_field(&user_doc, "email").to_string(),
        role: fs::str_field(&user_doc, "role").to_string(),
        avatar_url: fs::str_field(&user_doc, "avatarUrl").to_string(),
        is_guest: false,
    };
    if let Ok(mut s) = state().write() {
        s.user = Some(session.clone());
    }
    Ok(session)
}

pub fn login_guest() -> UserSession {
    let session = UserSession {
        id: "guest_rust".to_string(),
        username: "guest".to_string(),
        display_name: "Khách (Guest)".to_string(),
        email: String::new(),
        role: "GUEST".to_string(),
        avatar_url: String::new(),
        is_guest: true,
    };
    if let Ok(mut s) = state().write() {
        s.user = Some(session.clone());
    }
    session
}

pub fn reset_password(email: &str, otp_code: &str, new_password: &str) -> Result<(), String> {
    let clean = email.trim().to_ascii_lowercase();
    if new_password.len() < 6 {
        return Err("Mật khẩu mới tối thiểu 6 ký tự!".to_string());
    }
    verify_email_otp(&clean, "forgot", otp_code)?;
    let docs = fs::query_eq("users", "email", &json!(clean))?;
    let user_doc = docs
        .into_iter()
        .next()
        .ok_or_else(|| "Không tìm thấy tài khoản nào gắn với Email này!".to_string())?;
    let uid = fs::str_field(&user_doc, "_id");
    fs::patch_doc(
        &format!("users/{}", uid),
        json!({ "passwordHash": sha256_hex(new_password) }),
    )?;
    Ok(())
}

pub fn logout() {
    if let Ok(mut s) = state().write() {
        s.user = None;
    }
}
