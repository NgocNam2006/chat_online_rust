use crate::{security, smtp, tienlen, wallet};
use serde::Deserialize;
use serde_json::json;
use std::io::Read;
use std::sync::OnceLock;
use std::thread;
use tiny_http::{Header, Method, Response, Server, StatusCode};

static SERVER_PORT: OnceLock<u16> = OnceLock::new();

const INDEX_HTML: &str = include_str!("../assets/index.html");
const MANIFEST_JSON: &str = include_str!("../assets/manifest.json");
const STYLE_CSS: &str = include_str!("../assets/css/style.css");
const APP_JS: &str = include_str!("../assets/js/app.js");
const FIREBASE_JS: &str = include_str!("../assets/js/firebase-service.js");
const ADMIN_JS: &str = include_str!("../assets/js/admin-views.js");
const PAGE_JS: &str = include_str!("../assets/js/page-views.js");
const GAME_JS: &str = include_str!("../assets/js/game-views.js");
const TIENLEN_JS: &str = include_str!("../assets/js/tienlen-engine.js");
const IC_VCB_PNG: &[u8] = include_bytes!("../assets/assets/ic_vcb.png");

fn dynamic_config_js() -> String {
    let api_key = option_env!("FIREBASE_API_KEY").unwrap_or("").trim();
    format!(
        r#"window.CHAT_ONLINE_CONFIG = {{
  engine: "rust",
  version: "v1.0-rust",
  packageName: "com.chatonline.io",
  firebase: {{
    apiKey: "{api_key}",
    authDomain: "chat-online-rust-747.firebaseapp.com",
    projectId: "chat-online-rust-747",
    storageBucket: "chat-online-rust-747.firebasestorage.app",
    messagingSenderId: "573246024457",
    appId: "1:573246024457:web:ac67a5a62b40206956c1d8"
  }}
}};"#,
        api_key = api_key
    )
}

#[derive(Deserialize)]
struct OtpReq {
    email: String,
    #[serde(alias = "otp")]
    code: String,
    #[serde(default)]
    purpose: String,
    #[serde(rename = "recipientName", default)]
    recipient_name: String,
}

#[derive(Deserialize)]
struct BotMoveReq {
    hand: Vec<i32>,
    #[serde(default)]
    table_cards: Vec<i32>,
}

#[derive(Deserialize)]
struct CanBeatReq {
    play_cards: Vec<i32>,
    #[serde(default)]
    table_cards: Vec<i32>,
}

#[derive(Deserialize)]
struct TotpReq {
    secret: String,
    code: String,
}

#[derive(Deserialize)]
struct InstallmentReq {
    principal_coin: i64,
    months: i32,
}

fn header(k: &str, v: &str) -> Header {
    Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap()
}

fn respond_bytes(data: Vec<u8>, content_type: &str, status: u16) -> Response<std::io::Cursor<Vec<u8>>> {
    Response::from_data(data)
        .with_status_code(StatusCode(status))
        .with_header(header("Content-Type", content_type))
        .with_header(header("Cache-Control", "no-cache, no-store, must-revalidate"))
        .with_header(header("Access-Control-Allow-Origin", "*"))
}

fn respond_json(val: serde_json::Value, status: u16) -> Response<std::io::Cursor<Vec<u8>>> {
    respond_bytes(val.to_string().into_bytes(), "application/json; charset=utf-8", status)
}

pub fn start_embedded_server() -> u16 {
    *SERVER_PORT.get_or_init(|| {
        let server = Server::http("127.0.0.1:0").expect("Failed to bind Rust local HTTP server");
        let port = server.server_addr().to_ip().map(|a| a.port()).unwrap_or(46281);

        thread::spawn(move || {
            for mut req in server.incoming_requests() {
                let raw_url = req.url().to_string();
                let path = raw_url.split('?').next().unwrap_or("/");
                let method = req.method().clone();

                if method == Method::Options {
                    let _ = req.respond(
                        Response::from_data(Vec::<u8>::new())
                            .with_status_code(StatusCode(204))
                            .with_header(header("Access-Control-Allow-Origin", "*"))
                            .with_header(header("Access-Control-Allow-Methods", "GET, POST, OPTIONS"))
                            .with_header(header("Access-Control-Allow-Headers", "Content-Type")),
                    );
                    continue;
                }

                let response = match (method, path) {
                    (Method::Get, "/") | (Method::Get, "/index.html") => {
                        respond_bytes(INDEX_HTML.as_bytes().to_vec(), "text/html; charset=utf-8", 200)
                    }
                    (Method::Get, "/manifest.json") => {
                        respond_bytes(MANIFEST_JSON.as_bytes().to_vec(), "application/manifest+json", 200)
                    }
                    (Method::Get, "/config.js") => {
                        respond_bytes(dynamic_config_js().into_bytes(), "application/javascript; charset=utf-8", 200)
                    }
                    (Method::Get, "/css/style.css") => {
                        respond_bytes(STYLE_CSS.as_bytes().to_vec(), "text/css; charset=utf-8", 200)
                    }
                    (Method::Get, "/js/app.js") => {
                        respond_bytes(APP_JS.as_bytes().to_vec(), "application/javascript; charset=utf-8", 200)
                    }
                    (Method::Get, "/js/firebase-service.js") => {
                        respond_bytes(FIREBASE_JS.as_bytes().to_vec(), "application/javascript; charset=utf-8", 200)
                    }
                    (Method::Get, "/js/admin-views.js") => {
                        respond_bytes(ADMIN_JS.as_bytes().to_vec(), "application/javascript; charset=utf-8", 200)
                    }
                    (Method::Get, "/js/page-views.js") => {
                        respond_bytes(PAGE_JS.as_bytes().to_vec(), "application/javascript; charset=utf-8", 200)
                    }
                    (Method::Get, "/js/game-views.js") => {
                        respond_bytes(GAME_JS.as_bytes().to_vec(), "application/javascript; charset=utf-8", 200)
                    }
                    (Method::Get, "/js/tienlen-engine.js") => {
                        respond_bytes(TIENLEN_JS.as_bytes().to_vec(), "application/javascript; charset=utf-8", 200)
                    }
                    (Method::Get, "/assets/ic_vcb.png") => {
                        respond_bytes(IC_VCB_PNG.to_vec(), "image/png", 200)
                    }
                    (Method::Get, "/api/health") => respond_json(
                        json!({
                            "ok": true,
                            "engine": "rust",
                            "version": "v1.0-rust",
                            "package": "com.chatonline.io",
                            "firebaseProject": "chat-online-rust-747"
                        }),
                        200,
                    ),
                    (Method::Post, "/api/send-otp.php") | (Method::Post, "/api/send-otp") => {
                        let mut body = String::new();
                        let _ = req.as_reader().read_to_string(&mut body);
                        match serde_json::from_str::<OtpReq>(&body) {
                            Ok(payload) => match smtp::send_otp_email(&payload.email, &payload.code, &payload.purpose, &payload.recipient_name) {
                                Ok(()) => respond_json(json!({"ok": true}), 200),
                                Err(e) => respond_json(json!({"ok": false, "error": e}), 500),
                            },
                            Err(e) => respond_json(json!({"ok": false, "error": format!("Invalid JSON: {}", e)}), 400),
                        }
                    }
                    (Method::Post, "/api/tienlen/bot-move") => {
                        let mut body = String::new();
                        let _ = req.as_reader().read_to_string(&mut body);
                        match serde_json::from_str::<BotMoveReq>(&body) {
                            Ok(p) => {
                                let mv = tienlen::choose_bot_move(&p.hand, &p.table_cards);
                                respond_json(json!({"ok": true, "move": mv}), 200)
                            }
                            Err(e) => respond_json(json!({"ok": false, "error": e.to_string()}), 400),
                        }
                    }
                    (Method::Post, "/api/tienlen/can-beat") => {
                        let mut body = String::new();
                        let _ = req.as_reader().read_to_string(&mut body);
                        match serde_json::from_str::<CanBeatReq>(&body) {
                            Ok(p) => {
                                let ok = tienlen::can_beat(&p.play_cards, &p.table_cards);
                                respond_json(json!({"ok": true, "can_beat": ok}), 200)
                            }
                            Err(e) => respond_json(json!({"ok": false, "error": e.to_string()}), 400),
                        }
                    }
                    (Method::Post, "/api/totp/verify") => {
                        let mut body = String::new();
                        let _ = req.as_reader().read_to_string(&mut body);
                        match serde_json::from_str::<TotpReq>(&body) {
                            Ok(p) => respond_json(json!({"ok": true, "valid": security::verify_totp(&p.secret, &p.code)}), 200),
                            Err(e) => respond_json(json!({"ok": false, "error": e.to_string()}), 400),
                        }
                    }
                    (Method::Post, "/api/wallet/installment") => {
                        let mut body = String::new();
                        let _ = req.as_reader().read_to_string(&mut body);
                        match serde_json::from_str::<InstallmentReq>(&body) {
                            Ok(p) => respond_json(json!({"ok": true, "quote": wallet::calculate_installment(p.principal_coin, p.months)}), 200),
                            Err(e) => respond_json(json!({"ok": false, "error": e.to_string()}), 400),
                        }
                    }
                    _ => respond_json(json!({"ok": false, "error": "Not found"}), 404),
                };

                let _ = req.respond(response);
            }
        });

        port
    })
}
