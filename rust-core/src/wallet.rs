use serde_json::json;

/// Calculate new balance and verify non-negative constraint when debiting
pub fn calc_balance_delta(current_balance: f64, delta: f64) -> Result<f64, String> {
    let next = current_balance + delta;
    if delta < 0.0 && next < 0.0 {
        return Err("Số dư Coin không đủ để thực hiện giao dịch.".to_string());
    }
    Ok(next)
}

/// Validate Coin transfer between two accounts and build dual wallet_transactions payloads
pub fn plan_coin_transfer(
    sender_id: &str,
    sender_username: &str,
    sender_balance: f64,
    target_id: &str,
    target_username: &str,
    amount: f64,
    note: &str,
    now_ms: i64,
) -> String {
    if sender_id.trim().is_empty() || target_id.trim().is_empty() {
        return json!({ "ok": false, "error": "Thông tin tài khoản không hợp lệ." }).to_string();
    }
    if sender_id == target_id {
        return json!({ "ok": false, "error": "Không thể tự chuyển Coin cho chính mình." }).to_string();
    }
    if !amount.is_finite() || amount <= 0.0 {
        return json!({ "ok": false, "error": "Số lượng Coin chuyển phải lớn hơn 0." }).to_string();
    }
    if amount > sender_balance {
        return json!({ "ok": false, "error": "Số dư Coin không đủ để chuyển." }).to_string();
    }
    let clean_note = note.trim();
    let suffix = if clean_note.is_empty() {
        String::new()
    } else {
        format!(": {}", clean_note)
    };
    json!({
        "ok": true,
        "senderNewBalance": sender_balance - amount,
        "amount": amount,
        "senderTx": {
            "userId": sender_id,
            "type": "transfer_out",
            "amount": -amount,
            "description": format!("Chuyển Coin tới {}{}", target_username, suffix),
            "createdAt": now_ms
        },
        "receiverTx": {
            "userId": target_id,
            "type": "transfer_in",
            "amount": amount,
            "description": format!("Nhận Coin từ {}{}", sender_username, suffix),
            "createdAt": now_ms
        }
    })
    .to_string()
}

/// Validate voucher redemption rules (active, single-use per user, maxUses)
pub fn validate_voucher_redeem(
    code: &str,
    user_id: &str,
    amount: f64,
    max_uses: i64,
    used_by: &[String],
    active: bool,
) -> String {
    let clean_code = code.trim().to_uppercase();
    if clean_code.is_empty() {
        return json!({ "ok": false, "error": "Vui lòng nhập mã Voucher." }).to_string();
    }
    if !active {
        return json!({ "ok": false, "error": "Mã Voucher này đã bị vô hiệu hóa." }).to_string();
    }
    if used_by.iter().any(|u| u == user_id) {
        return json!({ "ok": false, "error": "Bạn đã sử dụng mã Voucher này rồi." }).to_string();
    }
    let limit = if max_uses <= 0 { 100 } else { max_uses as usize };
    if used_by.len() >= limit {
        return json!({ "ok": false, "error": "Mã Voucher đã hết lượt sử dụng." }).to_string();
    }
    json!({
        "ok": true,
        "code": clean_code,
        "rewardAmount": amount,
        "description": format!("Nhập mã Voucher {}", clean_code)
    })
    .to_string()
}

/// Calculate installment order plan for wallet_orders
pub fn calc_installment_plan(total_coin: f64, months: i32, interest_rate_pct: f64) -> String {
    let m = months.clamp(1, 36);
    let rate = interest_rate_pct.max(0.0);
    let total_payable = total_coin * (1.0 + (rate / 100.0) * (m as f64 / 12.0));
    let monthly = (total_payable / m as f64).ceil();
    json!({
        "totalCoin": total_coin,
        "months": m,
        "interestRatePct": rate,
        "totalPayable": total_payable.ceil(),
        "monthlyPayment": monthly
    })
    .to_string()
}

pub fn normalize_membership_tier(tier: &str) -> &'static str {
    match tier.trim().to_uppercase().as_str() {
        "PLUS" => "PLUS",
        "PRO" => "PRO",
        "ULTRA" => "ULTRA",
        "ULTIMATE" => "ULTIMATE",
        _ => "FREE",
    }
}

pub fn membership_tier_rank(tier: &str) -> i32 {
    match normalize_membership_tier(tier) {
        "FREE" => 0,
        "PLUS" => 1,
        "PRO" => 2,
        "ULTRA" => 3,
        "ULTIMATE" => 4,
        _ => 0,
    }
}

pub fn membership_tier_price(tier: &str) -> f64 {
    match normalize_membership_tier(tier) {
        "FREE" => 0.0,
        "PLUS" => 200_000.0,
        "PRO" => 500_000.0,
        "ULTRA" => 1_000_000.0,
        "ULTIMATE" => 2_000_000.0,
        _ => 0.0,
    }
}

/// Calculate price for 1 month or 12 months (20% discount on 12-month plan)
pub fn membership_tier_price_for_months(tier: &str, duration_months: i32) -> f64 {
    let monthly = membership_tier_price(tier);
    if monthly <= 0.0 {
        return 0.0;
    }
    if duration_months >= 12 {
        (monthly * 12.0 * 0.80).floor()
    } else {
        monthly
    }
}

/// Canonical 5-tier VIP membership catalog with 1-month and 12-month pricing
pub fn get_membership_plans_json() -> String {
    json!([
        {
            "id": "FREE",
            "name": "FREE",
            "priceMonth1": 0,
            "priceMonth12": 0,
            "rank": 0,
            "grantsVerified": false,
            "colors": ["#64748B", "#94A3B8"],
            "borderColor": "#94A3B8",
            "description": "Gói mặc định kích hoạt sẵn (0 Coin) • Bảng hiệu xám"
        },
        {
            "id": "PLUS",
            "name": "PLUS",
            "priceMonth1": 200000,
            "priceMonth12": 1920000,
            "rank": 1,
            "grantsVerified": true,
            "colors": ["#16A34A", "#22C55E"],
            "borderColor": "#4ADE80",
            "description": "200k/tháng • 1,920k/12 tháng (-20%) • Bảng hiệu xanh lá + Tick xanh"
        },
        {
            "id": "PRO",
            "name": "PRO",
            "priceMonth1": 500000,
            "priceMonth12": 4800000,
            "rank": 2,
            "grantsVerified": true,
            "colors": ["#2563EB", "#06B6D4"],
            "borderColor": "#38BDF8",
            "description": "500k/tháng • 4,800k/12 tháng (-20%) • Gradient Xanh Lam-Ngọc + Tick xanh"
        },
        {
            "id": "ULTRA",
            "name": "ULTRA",
            "priceMonth1": 1000000,
            "priceMonth12": 9600000,
            "rank": 3,
            "grantsVerified": true,
            "colors": ["#7C3AED", "#EC4899", "#F43F5E"],
            "borderColor": "#F472B6",
            "description": "1tr/tháng • 9,600k/12 tháng (-20%) • Gradient Tím-Hồng rực rỡ + Tick xanh"
        },
        {
            "id": "ULTIMATE",
            "name": "ULTIMATE",
            "priceMonth1": 2000000,
            "priceMonth12": 19200000,
            "rank": 4,
            "grantsVerified": true,
            "colors": ["#F59E0B", "#EF4444", "#A855F7", "#06B6D4"],
            "borderColor": "#FDE047",
            "description": "2tr/tháng • 19,200k/12 tháng (-20%) • Đa sắc Hoàng Kim + Tick xanh"
        }
    ])
    .to_string()
}

/// Validate and plan a VIP membership purchase (1 month or 12 months, deducts Coin, sets tier + expiry, enables blue checkmark for PLUS+)
pub fn plan_membership_purchase(
    user_id: &str,
    username: &str,
    current_tier: &str,
    target_tier: &str,
    duration_months: i32,
    current_balance: f64,
    now_ms: i64,
) -> String {
    if user_id.trim().is_empty() {
        return json!({ "ok": false, "error": "Vui lòng đăng nhập tài khoản chính để mua gói." }).to_string();
    }
    let cur = normalize_membership_tier(current_tier);
    let tgt = normalize_membership_tier(target_tier);
    let cur_rank = membership_tier_rank(cur);
    let tgt_rank = membership_tier_rank(tgt);
    let months = if duration_months >= 12 { 12 } else { 1 };

    if tgt == "FREE" {
        return json!({ "ok": false, "error": "Gói FREE đã được kích hoạt sẵn miễn phí (0 Coin)." }).to_string();
    }
    if tgt_rank < cur_rank {
        return json!({ "ok": false, "error": format!("Bạn đang dùng gói {} cao hơn gói {}.", cur, tgt) }).to_string();
    }

    let price = membership_tier_price_for_months(tgt, months);
    if !current_balance.is_finite() || current_balance < price {
        return json!({
            "ok": false,
            "error": format!("Số dư không đủ! Cần {} Coin để mua gói {} ({} tháng).", price as i64, tgt, months)
        })
        .to_string();
    }

    let grants_verified = tgt_rank >= 1;
    let new_balance = current_balance - price;
    let days: i64 = if months == 12 { 365 } else { 30 };
    let expires_at_ms = now_ms + days * 86_400_000;
    let duration_label = if months == 12 { "12 tháng" } else { "1 tháng" };

    json!({
        "ok": true,
        "targetTier": tgt,
        "durationMonths": months,
        "durationLabel": duration_label,
        "expiresAtMs": expires_at_ms,
        "priceCoin": price,
        "newBalance": new_balance,
        "grantsVerified": grants_verified,
        "txDoc": {
            "userId": user_id,
            "type": "membership_purchase",
            "amount": -price,
            "description": format!("Mua gói {} ({}) — {}", tgt, duration_label, username),
            "createdAt": now_ms
        },
        "userPatch": {
            "membershipTier": tgt,
            "membershipDurationMonths": months,
            "membershipExpiresAt": expires_at_ms,
            "isVerified": grants_verified
        }
    })
    .to_string()
}

/// Format remaining membership validity (HSD còn lại) in Rust Core
pub fn format_membership_expiry_json(tier: &str, expires_at_ms: i64, now_ms: i64) -> String {
    let norm = normalize_membership_tier(tier);
    if norm == "FREE" {
        return json!({
            "tier": "FREE",
            "status": "FREE",
            "isExpired": false,
            "remainingDays": -1,
            "remainingText": "Vĩnh viễn (Gói FREE)"
        })
        .to_string();
    }
    if expires_at_ms <= 0 {
        return json!({
            "tier": norm,
            "status": "PERMANENT",
            "isExpired": false,
            "remainingDays": -1,
            "remainingText": "Không giới hạn (Admin cấp)"
        })
        .to_string();
    }
    let diff = expires_at_ms - now_ms;
    if diff <= 0 {
        return json!({
            "tier": norm,
            "status": "EXPIRED",
            "isExpired": true,
            "remainingDays": 0,
            "remainingText": "Đã hết hạn"
        })
        .to_string();
    }
    let total_mins = diff / 60_000;
    let days = total_mins / (60 * 24);
    let hours = (total_mins % (60 * 24)) / 60;
    let mins = total_mins % 60;
    let remaining_text = if days > 0 {
        format!("Còn {} ngày {} giờ", days, hours)
    } else if hours > 0 {
        format!("Còn {} giờ {} phút", hours, mins)
    } else {
        format!("Còn {} phút", mins.max(1))
    };
    json!({
        "tier": norm,
        "status": "ACTIVE",
        "isExpired": false,
        "remainingDays": days,
        "remainingHours": hours,
        "remainingMinutes": mins,
        "expiresAtMs": expires_at_ms,
        "remainingText": remaining_text
    })
    .to_string()
}

/// Validate and plan cancelling an active VIP membership (reverts to FREE, clears expiry & blue checkmark)
pub fn plan_membership_cancel(
    user_id: &str,
    username: &str,
    current_tier: &str,
    now_ms: i64,
) -> String {
    if user_id.trim().is_empty() {
        return json!({ "ok": false, "error": "Vui lòng đăng nhập tài khoản chính." }).to_string();
    }
    let cur = normalize_membership_tier(current_tier);
    if cur == "FREE" {
        return json!({ "ok": false, "error": "Bạn đang dùng gói FREE, không có gói trả phí để hủy." }).to_string();
    }
    json!({
        "ok": true,
        "cancelledTier": cur,
        "newTier": "FREE",
        "grantsVerified": false,
        "txDoc": {
            "userId": user_id,
            "type": "membership_cancel",
            "amount": 0.0,
            "description": format!("Hủy gói {} — {}", cur, username),
            "createdAt": now_ms
        },
        "userPatch": {
            "membershipTier": "FREE",
            "membershipDurationMonths": 0,
            "membershipExpiresAt": 0,
            "isVerified": false
        }
    })
    .to_string()
}



