#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chat_online_rust::{auth, doden, firestore, security, smtp, social, tienlen, utils, wallet};
use serde_json::{json, Value};

#[tauri::command]
fn get_firebase_config() -> Value {
    let api_key = option_env!("FIREBASE_API_KEY").unwrap_or("").trim();
    let pkg = option_env!("APP_PACKAGE_ID").unwrap_or("com.chatonline.io").trim();
    let proj = option_env!("FIREBASE_PROJECT_ID").unwrap_or("chat-online-rust-747").trim();
    let sender = option_env!("FIREBASE_SENDER_ID").unwrap_or("573246024457").trim();
    let web_app_id = option_env!("FIREBASE_WEB_APP_ID").unwrap_or("1:573246024457:web:ac67a5a62b40206956c1d8").trim();
    json!({
        "siteDomain": pkg,
        "appVersion": "3.5.2-rust",
        "firebase": {
            "apiKey": api_key,
            "authDomain": format!("{}.firebaseapp.com", proj),
            "projectId": proj,
            "storageBucket": format!("{}.firebasestorage.app", proj),
            "messagingSenderId": sender,
            "appId": web_app_id
        }
    })
}

#[tauri::command]
async fn send_otp_email_rust(
    email: String,
    code: String,
    purpose: String,
    recipient_name: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        smtp::send_otp_email(&email, &code, &purpose, &recipient_name)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
fn verify_totp_rust(secret: String, code: String) -> bool {
    security::verify_totp(&secret, &code)
}

#[tauri::command]
fn sha256_rust(input: String) -> String {
    auth::sha256_hex(&input)
}

#[tauri::command]
fn validate_register_rust(username: String, display_name: String, email: String, password: String, require_email: bool) -> String {
    match auth::validate_register(&username, &display_name, &email, &password, require_email) {
        Ok(data) => format!("{{\"ok\":true,\"data\":{}}}", data),
        Err(e) => json!({ "ok": false, "error": e }).to_string(),
    }
}

#[tauri::command]
fn create_guest_rust(now_ms: i64) -> String {
    auth::create_guest_profile_json(now_ms)
}

#[tauri::command]
fn generate_otp_rust(seed_ms: i64) -> String {
    auth::generate_otp(seed_ms)
}

#[tauri::command]
fn generate_totp_secret_rust(seed_ms: i64) -> String {
    auth::generate_totp_secret(seed_ms)
}

#[tauri::command]
fn plan_coin_transfer_rust(
    sender_id: String,
    sender_name: String,
    sender_balance: f64,
    target_id: String,
    target_name: String,
    amount: f64,
    note: String,
    now_ms: i64,
) -> String {
    wallet::plan_coin_transfer(&sender_id, &sender_name, sender_balance, &target_id, &target_name, amount, &note, now_ms)
}

#[tauri::command]
fn doden_round_state_rust(now_ms: i64) -> String {
    doden::round_state_json(now_ms)
}

#[tauri::command]
fn doden_settle_bet_rust(bet_side: String, bet_amount: f64, d1: i32, d2: i32, d3: i32, player_name: String) -> String {
    doden::settle_bet_json(&bet_side, bet_amount, d1, d2, d3, &player_name)
}

#[tauri::command]
fn tienlen_bot_move(hand: Vec<i32>, table: Vec<i32>) -> Vec<i32> {
    tienlen::choose_bot_move(&hand, &table)
}

#[tauri::command]
fn tienlen_can_beat(play: Vec<i32>, table: Vec<i32>) -> bool {
    tienlen::can_beat(&play, &table)
}

#[tauri::command]
fn tienlen_deal_hands_rust(num_players: usize, seed_ms: u64) -> String {
    tienlen::deal_hands_json(num_players, seed_ms)
}

#[tauri::command]
fn tienlen_calc_payouts_rust(bet_amount: f64, num_players: usize) -> String {
    tienlen::calc_rank_payouts_json(bet_amount, num_players)
}

#[tauri::command]
fn make_private_chat_id_rust(uid_a: String, uid_b: String) -> String {
    social::make_private_chat_id(&uid_a, &uid_b)
}

#[tauri::command]
fn check_access_policy_rust(role: String, is_banned: bool, maint: bool, maint_msg: String) -> String {
    social::check_access_policy(&role, is_banned, maint, &maint_msg)
}

#[tauri::command]
fn build_vietqr_url_rust(bank_bin: String, account_no: String, account_name: String, amount: i64, add_info: String) -> String {
    utils::build_vietqr_url(&bank_bin, &account_no, &account_name, amount, &add_info)
}

#[tauri::command]
fn format_coin_rust(amount: i64) -> String {
    utils::format_coin(amount)
}

#[tauri::command]
fn solar_to_lunar_rust(dd: i32, mm: i32, yy: i32) -> String {
    utils::solar_to_lunar_json(dd, mm, yy)
}

#[tauri::command]
async fn check_github_update_rust(repo: String, current_version: String) -> String {
    tauri::async_runtime::spawn_blocking(move || {
        utils::check_github_update_json(&repo, &current_version, "windows")
    })
    .await
    .unwrap_or_else(|_| "{\"ok\":false}".to_string())
}

#[tauri::command]
async fn firestore_get_doc_rust(project_id: String, api_key: String, doc_path: String) -> String {
    tauri::async_runtime::spawn_blocking(move || {
        firestore::fs_get_doc(&project_id, &api_key, &doc_path)
            .unwrap_or_else(|e| json!({ "error": e }).to_string())
    })
    .await
    .unwrap_or_else(|_| "{\"error\":\"join\"}".to_string())
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("URL không hợp lệ!".into());
    }
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &url])
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn get_membership_plans_rust() -> String {
    wallet::get_membership_plans_json()
}

#[tauri::command]
fn plan_membership_purchase_rust(
    user_id: String,
    username: String,
    current_tier: String,
    target_tier: String,
    duration_months: i32,
    current_balance: f64,
    now_ms: i64,
) -> String {
    wallet::plan_membership_purchase(&user_id, &username, &current_tier, &target_tier, duration_months, current_balance, now_ms)
}

#[tauri::command]
fn format_membership_expiry_rust(tier: String, expires_at_ms: i64, now_ms: i64) -> String {
    wallet::format_membership_expiry_json(&tier, expires_at_ms, now_ms)
}

#[tauri::command]
fn plan_membership_cancel_rust(user_id: String, username: String, current_tier: String, now_ms: i64) -> String {
    wallet::plan_membership_cancel(&user_id, &username, &current_tier, now_ms)
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_firebase_config,
            send_otp_email_rust,
            verify_totp_rust,
            sha256_rust,
            validate_register_rust,
            create_guest_rust,
            generate_otp_rust,
            generate_totp_secret_rust,
            plan_coin_transfer_rust,
            get_membership_plans_rust,
            plan_membership_purchase_rust,
            format_membership_expiry_rust,
            plan_membership_cancel_rust,
            doden_round_state_rust,
            doden_settle_bet_rust,
            tienlen_bot_move,
            tienlen_can_beat,
            tienlen_deal_hands_rust,
            tienlen_calc_payouts_rust,
            make_private_chat_id_rust,
            check_access_policy_rust,
            build_vietqr_url_rust,
            format_coin_rust,
            solar_to_lunar_rust,
            check_github_update_rust,
            firestore_get_doc_rust,
            open_external_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Chat Online Rust");
}
