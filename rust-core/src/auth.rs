use data_encoding::BASE32_NOPAD;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// SHA-256 hex digest (replaces MessageDigest, CryptoKit, SubtleCrypto across all 3 platforms)
pub fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

pub fn verify_password(raw_password: &str, stored_hash: &str) -> bool {
    if raw_password.is_empty() || stored_hash.is_empty() {
        return false;
    }
    let hashed = sha256_hex(raw_password);
    hashed.eq_ignore_ascii_case(stored_hash) || raw_password == stored_hash
}

pub fn is_valid_email(email: &str) -> bool {
    let e = email.trim();
    if e.len() < 5 || e.contains(' ') {
        return false;
    }
    if let Some((local, domain)) = e.split_once('@') {
        !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.')
    } else {
        false
    }
}

pub fn validate_login(username: &str, password: &str) -> Result<(), String> {
    if username.trim().is_empty() || password.is_empty() {
        return Err("Vui lòng nhập đầy đủ tên đăng nhập và mật khẩu.".to_string());
    }
    Ok(())
}

pub fn validate_register(
    username: &str,
    display_name: &str,
    email: &str,
    password: &str,
    require_email: bool,
) -> Result<String, String> {
    let clean_u = username.trim().to_lowercase();
    if clean_u.len() < 3 {
        return Err("Tên đăng nhập tối thiểu 3 ký tự.".to_string());
    }
    if !clean_u
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
    {
        return Err("Tên đăng nhập chỉ được chứa chữ, số, dấu chấm và gạch dưới.".to_string());
    }
    let clean_e = email.trim().to_lowercase();
    if require_email || !clean_e.is_empty() {
        if !is_valid_email(&clean_e) {
            return Err("Vui lòng nhập địa chỉ Email hợp lệ.".to_string());
        }
    }
    if password.len() < 6 {
        return Err("Mật khẩu tối thiểu 6 ký tự.".to_string());
    }
    let clean_name = if display_name.trim().is_empty() {
        clean_u.clone()
    } else {
        display_name.trim().to_string()
    };
    Ok(json!({
        "username": clean_u,
        "displayName": clean_name,
        "email": clean_e,
        "passwordHash": sha256_hex(password),
    })
    .to_string())
}

pub fn create_guest_profile_json(now_ms: i64) -> String {
    let ts = if now_ms > 0 { now_ms } else { now_millis() };
    let suffix = (ts.abs() % 10000) as u64;
    let gid = format!("guest_{}", ts);
    json!({
        "id": gid,
        "username": gid,
        "displayName": format!("Khách ({:04})", suffix),
        "email": "",
        "avatarUrl": "😀",
        "role": "GUEST",
        "isVerified": false,
        "isBanned": false,
        "friendIds": [],
        "createdAt": ts
    })
    .to_string()
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

/// Generate a 6-digit numeric OTP
pub fn generate_otp(seed_ms: i64) -> String {
    let base = if seed_ms > 0 { seed_ms as u64 } else { now_millis() as u64 };
    let n = splitmix64(base ^ 0xA5A5_5A5A_1234_5678) % 1_000_000;
    format!("{:06}", n)
}

/// Verify whether an OTP is still within its TTL window (e.g., 300_000 ms = 5 min)
pub fn verify_otp_expiry(created_ms: i64, now_ms: i64, ttl_ms: i64) -> bool {
    let now = if now_ms > 0 { now_ms } else { now_millis() };
    let ttl = if ttl_ms > 0 { ttl_ms } else { 300_000 };
    created_ms > 0 && now >= created_ms && (now - created_ms) <= ttl
}

/// Generate a 16-character RFC 4648 Base32 secret for Google Authenticator / TOTP 2FA
pub fn generate_totp_secret(seed_ms: i64) -> String {
    let mut state = if seed_ms > 0 { seed_ms as u64 } else { now_millis() as u64 };
    let mut bytes = [0u8; 10];
    for chunk in bytes.chunks_mut(8) {
        state = splitmix64(state);
        let b = state.to_le_bytes();
        let len = chunk.len();
        chunk.copy_from_slice(&b[..len]);
    }
    BASE32_NOPAD.encode(&bytes)
}
