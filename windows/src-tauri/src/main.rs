#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use chat_online_rust::{security, smtp, tienlen};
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
        "appVersion": "3.2-rust",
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
fn tienlen_bot_move(hand: Vec<i32>, table: Vec<i32>) -> Vec<i32> {
    tienlen::choose_bot_move(&hand, &table)
}

#[tauri::command]
fn tienlen_can_beat(play: Vec<i32>, table: Vec<i32>) -> bool {
    tienlen::can_beat(&play, &table)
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

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_firebase_config,
            send_otp_email_rust,
            verify_totp_rust,
            tienlen_bot_move,
            tienlen_can_beat,
            open_external_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Chat Online Rust");
}
