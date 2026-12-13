use crate::firestore as fs;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstallmentPlan {
    pub principal_coin: i64,
    pub months: i32,
    pub interest_rate_percent: f64,
    pub total_payable_coin: i64,
    pub monthly_due_coin: i64,
}

pub fn calc_installment_plan(principal_coin: i64, months: i32) -> InstallmentPlan {
    let m = months.clamp(1, 24);
    let rate = match m {
        1..=3 => 2.5,
        4..=6 => 4.5,
        7..=12 => 7.0,
        _ => 10.0,
    };
    let interest = ((principal_coin as f64) * (rate / 100.0)).round() as i64;
    let total = principal_coin + interest;
    let monthly = (total + (m as i64) - 1) / (m as i64);
    InstallmentPlan {
        principal_coin,
        months: m,
        interest_rate_percent: rate,
        total_payable_coin: total,
        monthly_due_coin: monthly,
    }
}

pub fn format_coin(n: i64) -> String {
    let neg = n < 0;
    let s = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    let formatted: String = out.chars().rev().collect();
    if neg {
        format!("-{} Coin", formatted)
    } else {
        format!("{} Coin", formatted)
    }
}

pub fn get_wallet(uid: &str) -> Value {
    if uid == "guest_rust" || uid.is_empty() {
        return json!({
            "userId": uid,
            "balanceVnd": 0,
            "debtVnd": 0,
            "debtMonthsRemaining": 0,
            "debtMonthlyDueVnd": 0
        });
    }
    match fs::get_doc(&format!("user_wallets/{}", uid)) {
        Ok(Some(doc)) => doc,
        _ => {
            let now = fs::now_ms();
            let w = json!({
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
            });
            let _ = fs::set_doc(&format!("user_wallets/{}", uid), w.clone());
            w
        }
    }
}

pub fn adjust_balance(
    uid: &str,
    delta: i64,
    tx_type: &str,
    title: &str,
    note: &str,
    actor_name: &str,
) -> Result<i64, String> {
    if uid == "guest_rust" || uid.is_empty() {
        return Err("Tài khoản Khách không thể thực hiện giao dịch Coin!".to_string());
    }
    let w = get_wallet(uid);
    let cur = fs::i64_field(&w, "balanceVnd");
    let debt = fs::i64_field(&w, "debtVnd");
    let next = cur + delta;
    if next < 0 {
        return Err(format!("Số dư không đủ! Hiện có {}.", format_coin(cur)));
    }
    let now = fs::now_ms();
    fs::patch_doc(
        &format!("user_wallets/{}", uid),
        json!({ "balanceVnd": next, "updatedAt": now }),
    )?;
    let _ = fs::add_doc(
        "wallet_transactions",
        None,
        json!({
            "userId": uid,
            "type": tx_type,
            "amountVnd": delta,
            "balanceAfterVnd": next,
            "debtAfterVnd": debt,
            "title": title,
            "note": note,
            "actorName": actor_name,
            "timestamp": now
        }),
    );
    Ok(next)
}

pub fn transfer_coin(
    from_uid: &str,
    from_name: &str,
    to_username: &str,
    amount: i64,
    note: &str,
) -> Result<String, String> {
    if amount <= 0 {
        return Err("Số Coin chuyển phải lớn hơn 0!".to_string());
    }
    let target_uname = to_username.trim().to_ascii_lowercase();
    if target_uname.is_empty() {
        return Err("Vui lòng nhập tên đăng nhập người nhận!".to_string());
    }
    let docs = fs::query_eq("users", "username", &json!(target_uname))?;
    let target = docs
        .into_iter()
        .next()
        .ok_or_else(|| format!("Không tìm thấy người dùng '{}'!", target_uname))?;
    let to_uid = fs::str_field(&target, "_id").to_string();
    let to_name = fs::str_field(&target, "displayName").to_string();
    if to_uid == from_uid {
        return Err("Không thể tự chuyển Coin cho chính mình!".to_string());
    }

    adjust_balance(
        from_uid,
        -amount,
        "TRANSFER_OUT",
        &format!("Chuyển Coin cho {} (@{})", to_name, target_uname),
        note,
        from_name,
    )?;
    adjust_balance(
        &to_uid,
        amount,
        "TRANSFER_IN",
        &format!("Nhận Coin từ {}", from_name),
        note,
        from_name,
    )?;
    Ok(format!(
        "Đã chuyển thành công {} cho {} (@{})!",
        format_coin(amount),
        to_name,
        target_uname
    ))
}

pub fn redeem_voucher(uid: &str, uname: &str, raw_code: &str) -> Result<String, String> {
    if uid == "guest_rust" || uid.is_empty() {
        return Err("Tài khoản Khách không thể nhập Voucher!".to_string());
    }
    let code = raw_code.trim().to_ascii_uppercase();
    if code.is_empty() {
        return Err("Vui lòng nhập mã Voucher!".to_string());
    }
    let v = fs::get_doc(&format!("vouchers/{}", code))?
        .ok_or_else(|| format!("Mã Voucher '{}' không tồn tại!", code))?;
    if !fs::bool_field(&v, "isActive") {
        return Err("Mã Voucher này đã hết hiệu lực!".to_string());
    }
    let mut used_by = fs::str_vec_field(&v, "usedByUserIds");
    if used_by.contains(&uid.to_string()) {
        return Err("Bạn đã sử dụng mã Voucher này rồi!".to_string());
    }
    let max_uses = fs::i64_field(&v, "maxUses");
    if max_uses > 0 && (used_by.len() as i64) >= max_uses {
        return Err("Mã Voucher này đã hết lượt sử dụng!".to_string());
    }
    let val = fs::i64_field(&v, "value").max(0);
    used_by.push(uid.to_string());
    fs::patch_doc(&format!("vouchers/{}", code), json!({ "usedByUserIds": used_by }))?;
    if val > 0 {
        adjust_balance(
            uid,
            val,
            "VOUCHER",
            &format!("Nhập mã Voucher {}", code),
            fs::str_field(&v, "description"),
            uname,
        )?;
    }
    Ok(format!("Áp dụng Voucher '{}' thành công (+{})!", code, format_coin(val)))
}

pub fn create_voucher(admin_name: &str, code: &str, value: i64, max_uses: i64, desc: &str) -> Result<String, String> {
    let clean = code.trim().to_ascii_uppercase();
    if clean.len() < 3 {
        return Err("Mã Voucher tối thiểu 3 ký tự!".to_string());
    }
    fs::set_doc(
        &format!("vouchers/{}", clean),
        json!({
            "code": clean,
            "type": "COIN",
            "value": value.max(1000),
            "maxUses": max_uses.max(1),
            "usedByUserIds": [],
            "isActive": true,
            "description": if desc.trim().is_empty() { "Quà tặng từ Quản trị viên" } else { desc.trim() },
            "createdBy": admin_name,
            "createdAt": fs::now_ms()
        }),
    )?;
    Ok(format!("Đã tạo Voucher '{}' trị giá {}!", clean, format_coin(value.max(1000))))
}

pub fn create_order(
    uid: &str,
    uname: &str,
    service_detail: &str,
    amount: i64,
    payment_mode: &str,
    months: i32,
) -> Result<String, String> {
    if amount <= 0 {
        return Err("Số tiền đơn hàng không hợp lệ!".to_string());
    }
    let now = fs::now_ms();
    if payment_mode == "INSTALLMENT" {
        let plan = calc_installment_plan(amount, months);
        let w = get_wallet(uid);
        let cur_debt = fs::i64_field(&w, "debtVnd");
        let new_debt = cur_debt + plan.total_payable_coin;
        fs::patch_doc(
            &format!("user_wallets/{}", uid),
            json!({
                "debtVnd": new_debt,
                "debtMonthsTotal": plan.months,
                "debtMonthsRemaining": plan.months,
                "debtMonthlyDueVnd": plan.monthly_due_coin,
                "debtInterestRatePercent": plan.interest_rate_percent,
                "updatedAt": now
            }),
        )?;
        let _ = fs::add_doc(
            "wallet_transactions",
            None,
            json!({
                "userId": uid,
                "type": "INSTALLMENT_CREATE",
                "amountVnd": 0,
                "balanceAfterVnd": fs::i64_field(&w, "balanceVnd"),
                "debtAfterVnd": new_debt,
                "title": format!("Trả góp {} ({} tháng)", service_detail, plan.months),
                "note": format!("Tổng phải trả: {}", format_coin(plan.total_payable_coin)),
                "actorName": uname,
                "timestamp": now
            }),
        );
    } else {
        adjust_balance(
            uid,
            -amount,
            "ORDER_PAY",
            &format!("Thanh toán {}", service_detail),
            "Thanh toán ngay bằng Coin",
            uname,
        )?;
    }
    let _ = fs::add_doc(
        "wallet_orders",
        None,
        json!({
            "userId": uid,
            "userName": uname,
            "orderType": "SERVICE",
            "targetId": uid,
            "targetName": uname,
            "serviceDetail": service_detail,
            "quantity": 1,
            "amountVnd": amount,
            "paymentMode": payment_mode,
            "status": "COMPLETED",
            "timestamp": now
        }),
    );
    Ok(format!("Đặt đơn '{}' thành công!", service_detail))
}

pub fn repay_debt(uid: &str, uname: &str, amount: i64) -> Result<String, String> {
    if amount <= 0 {
        return Err("Số Coin thanh toán phải lớn hơn 0!".to_string());
    }
    let w = get_wallet(uid);
    let debt = fs::i64_field(&w, "debtVnd");
    if debt <= 0 {
        return Err("Bạn không có dư nợ trả góp nào!".to_string());
    }
    let pay = amount.min(debt);
    adjust_balance(
        uid,
        -pay,
        "DEBT_REPAY",
        "Thanh toán dư nợ trả góp",
        &format!("Giảm nợ {}", format_coin(pay)),
        uname,
    )?;
    let remain = debt - pay;
    fs::patch_doc(
        &format!("user_wallets/{}", uid),
        json!({
            "debtVnd": remain,
            "debtMonthsRemaining": if remain == 0 { 0 } else { fs::i64_field(&w, "debtMonthsRemaining") },
            "updatedAt": fs::now_ms()
        }),
    )?;
    Ok(format!("Đã thanh toán {} dư nợ!", format_coin(pay)))
}

pub fn list_my_transactions(uid: &str) -> Vec<Value> {
    let mut rows = fs::query_eq("wallet_transactions", "userId", &json!(uid)).unwrap_or_default();
    rows.sort_by(|a, b| fs::i64_field(b, "timestamp").cmp(&fs::i64_field(a, "timestamp")));
    rows
}

pub fn list_all_orders() -> Vec<Value> {
    let mut rows = fs::list_docs("wallet_orders", 40).unwrap_or_default();
    rows.sort_by(|a, b| fs::i64_field(b, "timestamp").cmp(&fs::i64_field(a, "timestamp")));
    rows
}
