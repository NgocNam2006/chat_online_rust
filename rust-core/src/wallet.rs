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
