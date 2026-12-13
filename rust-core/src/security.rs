use data_encoding::BASE32_NOPAD;
use hmac::{Hmac, Mac};
use sha1::Sha1;
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha1 = Hmac<Sha1>;

pub fn totp_for_step(secret_base32: &str, step: u64) -> Option<String> {
    let cleaned: String = secret_base32
        .trim()
        .to_uppercase()
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '=')
        .collect();
    let key = BASE32_NOPAD.decode(cleaned.as_bytes()).ok()?;
    let mut mac = HmacSha1::new_from_slice(&key).ok()?;
    mac.update(&step.to_be_bytes());
    let result = mac.finalize().into_bytes();
    let offset = (result[19] & 0x0f) as usize;
    let bin_code: u32 = (((result[offset] & 0x7f) as u32) << 24)
        | (((result[offset + 1] & 0xff) as u32) << 16)
        | (((result[offset + 2] & 0xff) as u32) << 8)
        | ((result[offset + 3] & 0xff) as u32);
    Some(format!("{:06}", bin_code % 1_000_000))
}

pub fn verify_totp(secret_base32: &str, code: &str) -> bool {
    let target = code.trim();
    if target.len() != 6 || !target.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let step = now / 30;
    for delta in [-1i64, 0, 1] {
        let s = (step as i64 + delta).max(0) as u64;
        if let Some(expected) = totp_for_step(secret_base32, s) {
            if expected == target {
                return true;
            }
        }
    }
    false
}
